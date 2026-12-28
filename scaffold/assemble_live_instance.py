#!/usr/bin/env python3
"""Download, SHA-256-verify, stage jars, resolve collisions, and assemble `atm10a-live`.

Combines:
  1. All 173 ATM10A ports from /home/dawn/Documents/Claude/atm10a-horizon-ports/dist/*.hmod
  2. Dawn's local Occultism port (read-only copy from occultism-test)
  3. All non-revoked already-ported ATM10A mods from ~/.local/share/horizon/mod-browser/horizon-index.json
"""
import argparse
import concurrent.futures
import hashlib
import json
import os
import re
import shutil
import urllib.request
import zipfile
from collections import defaultdict
from pathlib import Path

BASE = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
DIST = BASE / "dist"
INV_PATH = BASE / "manifest" / "atm10a_inventory.json"
INDEX_PATH = Path.home() / ".local" / "share" / "horizon" / "mod-browser" / "horizon-index.json"
CACHE_DIR = BASE / "registry-cache"
JARS_DIR = Path.home() / ".local" / "share" / "horizon" / "jars"
OCCULTISM_HMOD = Path.home() / ".local" / "share" / "horizon" / "instances" / "occultism-test" / "horizon-native-mods" / "occultism_horizon.hmod"
LIVE_DIR = Path.home() / ".local" / "share" / "horizon" / "instances" / "atm10a-live"
INSTANCES_JSON = Path.home() / ".local" / "share" / "horizon-launcher" / "instances.json"
ATM10A_JAR_DIRS = [
    Path("/home/dawn/Desktop/atm10A server files/mods"),
    Path("/home/dawn/Desktop/atm10A client-only mods"),
]
PIN_VERSION = "nightly-2026-12-25-0342a42"
REPORT_PATH = BASE / "manifest" / "live_assembly_report.json"


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def sha512_file(p: Path) -> str:
    h = hashlib.sha512()
    with p.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def parse_hmod_manifest(hmod: Path) -> dict:
    with zipfile.ZipFile(hmod) as z:
        names = z.namelist()
        txt = z.read("horizon-mod.toml").decode("utf-8", errors="replace")
    m_id = re.search(r'^id\s*=\s*"([^"]+)"', txt, re.M)
    pkg_id = m_id.group(1) if m_id else hmod.stem
    m_ns = re.search(r'^namespaces\s*=\s*\[([^\]]*)\]', txt, re.M)
    extra_ns = re.findall(r'"([^"]+)"', m_ns.group(1)) if m_ns else []
    has_cargo_or_so = any(n == "Cargo.toml" or n.endswith("/Cargo.toml") or n.endswith(".so") for n in names)
    is_native = bool(re.search(r'^\[native\]\s*$', txt, re.M)) and has_cargo_or_so
    has_internals = "[internals]" in txt
    m_hor = re.search(r'^horizon\s*=\s*"([^"]+)"', txt, re.M)
    horizon_rev = m_hor.group(1) if m_hor else ""
    m_game = re.search(r'^game\s*=\s*"([^"]+)"', txt, re.M)
    game_ver = m_game.group(1) if m_game else ""
    jar_shas = re.findall(r'sha512\s*=\s*"([0-9a-f]{128})"', txt)
    return {
        "path": str(hmod),
        "pkg_id": pkg_id,
        "namespaces": sorted(set([pkg_id] + extra_ns)),
        "is_native": is_native,
        "has_internals": has_internals,
        "horizon_rev": horizon_rev,
        "game_ver": game_ver,
        "jar_shas": jar_shas,
    }


def download_one(item: dict) -> dict:
    pid = item["id"]
    kind = item["kind"]
    ver = item["ver"]
    url = ver["file"]["url"]
    expected = ver["file"].get("sha256", "").lower()
    dest = CACHE_DIR / kind / f"{pid}.hmod"
    dest.parent.mkdir(parents=True, exist_ok=True)
    if dest.exists() and expected and sha256_file(dest) == expected:
        return {"id": pid, "kind": kind, "game": ver.get("game"), "api": ver.get("api"), "path": str(dest), "status": "cached"}
    try:
        req = urllib.request.Request(url, headers={"User-Agent": "horizon-atm10a-live-assembler/1.0"})
        tmp = dest.with_suffix(".hmod.tmp")
        with urllib.request.urlopen(req, timeout=60) as resp, tmp.open("wb") as out:
            shutil.copyfileobj(resp, out)
        if expected:
            actual = sha256_file(tmp)
            if actual != expected:
                tmp.unlink(missing_ok=True)
                return {"id": pid, "kind": kind, "status": "sha256_mismatch", "expected": expected, "actual": actual}
        tmp.replace(dest)
        return {"id": pid, "kind": kind, "game": ver.get("game"), "api": ver.get("api"), "path": str(dest), "status": "downloaded"}
    except Exception as exc:
        return {"id": pid, "kind": kind, "status": "download_error", "error": str(exc), "url": url}


def build_local_jar_index() -> dict[str, Path]:
    idx: dict[str, Path] = {}
    for d in ATM10A_JAR_DIRS:
        if not d.exists():
            continue
        for jp in d.glob("*.jar"):
            idx[sha512_file(jp)] = jp
    return idx


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--exclude-registry", nargs="*", default=[], help="Registry mod ids to exclude/quarantine")
    ap.add_argument("--skip-26-3-native", action="store_true", help="Exclude 26.3 native registry mods")
    ap.add_argument("--no-download", action="store_true", help="Use only cached registry downloads")
    args = ap.parse_args()

    exclude_set = set(args.exclude_registry)
    inv = json.loads(INV_PATH.read_text(encoding="utf-8"))
    idx = json.loads(INDEX_PATH.read_text(encoding="utf-8"))
    proj_by_id = {p["id"]: p for p in idx["projects"]}
    revoked_ids = {r["id"]: r.get("reason", "") for r in idx.get("revoked", [])}

    already = [m for m in inv["mods"] if m.get("category") == "already_ported"]
    to_fetch = []
    skipped_revoked = []
    for m in already:
        rm = m.get("registry_match") or ""
        rid = rm.split(" ")[0].strip() if rm else m["port_id"]
        p = proj_by_id[rid]
        if p["id"] in revoked_ids:
            skipped_revoked.append({"id": p["id"], "reason": revoked_ids[p["id"]]})
            continue
        if p["id"] == "occultism":
            continue  # replaced by Dawn's local occultism_horizon.hmod
        vers = p.get("versions") or []
        if not vers:
            continue
        # Prefer 26.4.1 version
        chosen = vers[0]
        for cand in vers:
            if cand.get("game") == "26.4.1":
                chosen = cand
                break
        to_fetch.append({"id": p["id"], "kind": p["kind"], "ver": chosen})

    print(f"Registry candidates: {len(to_fetch)} (revoked skipped: {len(skipped_revoked)}, occultism replaced locally)")

    dl_results = []
    if not args.no_download:
        with concurrent.futures.ThreadPoolExecutor(max_workers=12) as ex:
            dl_results = list(ex.map(download_one, to_fetch))
    else:
        for item in to_fetch:
            dest = CACHE_DIR / item["kind"] / f"{item['id']}.hmod"
            if dest.exists():
                dl_results.append({"id": item["id"], "kind": item["kind"], "game": item["ver"].get("game"), "api": item["ver"].get("api"), "path": str(dest), "status": "cached"})
            else:
                dl_results.append({"id": item["id"], "kind": item["kind"], "status": "missing_cache"})

    dl_ok = [r for r in dl_results if r["status"] in ("downloaded", "cached")]
    dl_fail = [r for r in dl_results if r["status"] not in ("downloaded", "cached")]
    print(f"Registry cache ready: {len(dl_ok)}/{len(to_fetch)} (failed: {len(dl_fail)})")
    for f in dl_fail:
        print("  FAIL:", f)

    # Index owned namespaces with priority: Occultism > our 173 > 26.4.1 registry > 26.3 registry
    ns_owner: dict[str, str] = {}
    selected_native: list[dict] = []
    selected_content: list[dict] = []
    excluded: list[dict] = [{"source": "registry", "id": r["id"], "reason": f"revoked: {r['reason']}"} for r in skipped_revoked]

    # 1. Occultism
    occ_meta = parse_hmod_manifest(OCCULTISM_HMOD)
    occ_meta["source"] = "occultism_local"
    for ns in occ_meta["namespaces"]:
        ns_owner[ns] = occ_meta["pkg_id"]
    selected_native.append(occ_meta)

    # 2. Our 173 ports
    our_hmods = sorted(DIST.glob("*.hmod"))
    our_clashes = []
    for hp in our_hmods:
        meta = parse_hmod_manifest(hp)
        meta["source"] = "atm10a_ours"
        clash = [(ns, ns_owner[ns]) for ns in meta["namespaces"] if ns in ns_owner]
        if clash:
            our_clashes.append({"pkg_id": meta["pkg_id"], "clash": clash})
        for ns in meta["namespaces"]:
            ns_owner.setdefault(ns, meta["pkg_id"])
        if meta["is_native"]:
            selected_native.append(meta)
        else:
            selected_content.append(meta)
    print(f"Our ports: {len(our_hmods)} (native={len(selected_native)-1}, content={len(selected_content)}, clashes={our_clashes})")

    # 3. Registry mods (26.4.1 before 26.3)
    dl_ok_sorted = sorted(dl_ok, key=lambda r: (0 if r.get("game") == "26.4.1" else 1, r["id"]))
    all_needed_shas = set()
    for m in selected_native + selected_content:
        all_needed_shas.update(m["jar_shas"])

    for r in dl_ok_sorted:
        rid = r["id"]
        if rid in exclude_set:
            excluded.append({"source": "registry", "id": rid, "game": r.get("game"), "reason": "excluded by flag/build failure"})
            continue
        meta = parse_hmod_manifest(Path(r["path"]))
        meta["source"] = "registry"
        meta["registry_id"] = rid
        meta["registry_game"] = r.get("game")
        if meta["is_native"] and args.skip_26_3_native and r.get("game") != "26.4.1":
            excluded.append({"source": "registry", "id": rid, "game": r.get("game"), "reason": "26.3 native mod skipped"})
            continue
        clash = [(ns, ns_owner[ns]) for ns in meta["namespaces"] if ns in ns_owner]
        if clash:
            excluded.append({"source": "registry", "id": rid, "game": r.get("game"), "reason": f"namespace clash: {clash}"})
            continue
        for ns in meta["namespaces"]:
            ns_owner[ns] = meta["pkg_id"]
        all_needed_shas.update(meta["jar_shas"])
        if meta["is_native"]:
            selected_native.append(meta)
        else:
            selected_content.append(meta)

    # Auto-stage any missing [[jar]] files from local ATM10A jars
    JARS_DIR.mkdir(parents=True, exist_ok=True)
    missing_shas = [s for s in all_needed_shas if not (JARS_DIR / f"{s}.jar").exists()]
    staged_jars = []
    if missing_shas:
        print(f"Checking local ATM10A jars for {len(missing_shas)} missing [[jar]] SHA-512(s)...")
        local_jars = build_local_jar_index()
        for sha in missing_shas:
            if sha in local_jars:
                shutil.copy2(local_jars[sha], JARS_DIR / f"{sha}.jar")
                staged_jars.append(local_jars[sha].name)
        print(f"Staged {len(staged_jars)} jar(s): {staged_jars}")

    # Populate isolated atm10a-live instance (preserve saves/options if they already exist)
    native_dir = LIVE_DIR / "horizon-native-mods"
    content_dir = LIVE_DIR / "horizon-mods"
    if native_dir.exists():
        shutil.rmtree(native_dir)
    if content_dir.exists():
        shutil.rmtree(content_dir)
    native_dir.mkdir(parents=True, exist_ok=True)
    content_dir.mkdir(parents=True, exist_ok=True)
    (LIVE_DIR / "saves").mkdir(parents=True, exist_ok=True)

    enabled_lines = []
    for m in selected_native:
        shutil.copy2(m["path"], native_dir / f"{m['pkg_id']}.hmod")
        enabled_lines.append(f"mod.{m['pkg_id']}:true")
    for m in selected_content:
        shutil.copy2(m["path"], content_dir / f"{m['pkg_id']}.hmod")
        enabled_lines.append(f"mod.{m['pkg_id']}:true")

    (LIVE_DIR / "horizon-mods.txt").write_text("\n".join(sorted(enabled_lines)) + "\n", encoding="utf-8")

    # Register atm10a-live in instances.json (preserve all other instances untouched)
    inst_data = json.loads(INSTANCES_JSON.read_text(encoding="utf-8"))
    if "atm10a-live" not in inst_data["instances"]:
        inst_data["instances"]["atm10a-live"] = {"name": "ATM10A Live", "version": PIN_VERSION}
        INSTANCES_JSON.write_text(json.dumps(inst_data, indent=2), encoding="utf-8")

    reg_native = [m for m in selected_native if m["source"] == "registry"]
    reg_content = [m for m in selected_content if m["source"] == "registry"]
    report = {
        "total_installed": len(selected_native) + len(selected_content),
        "native_total": len(selected_native),
        "content_total": len(selected_content),
        "occultism": 1,
        "atm10a_ours": len(our_hmods),
        "registry_native": len(reg_native),
        "registry_native_26_4_1": sum(1 for m in reg_native if m.get("registry_game") == "26.4.1"),
        "registry_native_26_3": sum(1 for m in reg_native if m.get("registry_game") != "26.4.1"),
        "registry_content": len(reg_content),
        "excluded_count": len(excluded),
        "excluded": excluded,
        "download_failed": dl_fail,
        "our_clashes": our_clashes,
        "staged_jars": staged_jars,
    }
    REPORT_PATH.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print("\n=== LIVE ASSEMBLY SUMMARY ===")
    for k in ("total_installed", "native_total", "content_total", "occultism", "atm10a_ours",
              "registry_native", "registry_native_26_4_1", "registry_native_26_3",
              "registry_content", "excluded_count"):
        print(f"  {k}: {report[k]}")
    print(f"Wrote {REPORT_PATH}")


if __name__ == "__main__":
    main()
