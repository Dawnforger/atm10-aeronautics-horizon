#!/usr/bin/env python3
"""Fix missing client assets across all 173 ATM10A -> Horizon 26.4.1 ports:
  1a. Wire [[jar]] in horizon-mod.toml for ARR_USE_JAR ports missing it (and stage jar locally).
  1b. Extract assets/<own_ns>/ for PERMISSIVE_EXTRACT ports missing textures (e.g. epitaphs).
  1c. Generate clean-room MC 26.4.1 assets/<ns>/items/<name>.json model pointers.
  1d. Replace raw missing itemGroup.*/creativetab.* creative tab titles with clean mod names.
  (Optionally --rebuild to rebuild all modified .hmod files in parallel and sync to dist/ & atm10a-live.)
"""
import argparse
import concurrent.futures
import hashlib
import json
import os
import re
import shutil
import subprocess
import zipfile
from pathlib import Path

BASE = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
PORTS = BASE / "ports"
DIST = BASE / "dist"
INV_PATH = BASE / "manifest" / "atm10a_inventory.json"
JARS_DIR = Path.home() / ".local" / "share" / "horizon" / "jars"
LIVE_DIR = Path.home() / ".local" / "share" / "horizon" / "instances" / "atm10a-live"
CHM = Path("/home/dawn/Documents/Claude/occultism-port/.work/horizon-tool-target/release/cargo-horizon-mod")
RUST_BIN = Path("/home/dawn/.local/share/horizon-launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin")
CARGO_HOME = Path("/home/dawn/Documents/Claude/occultism-port/.work/cargo-home")

COMPAT_SKIP_NS = {
    "minecraft", "c", "forge", "neoforge",
    "curios", "trinkets", "accessories", "baubles",
    "jei", "emi", "rei", "jade", "waila", "theoneprobe",
    "patchouli", "kubejs", "modonomicon", "ftblibrary", "guideme",
}

VALID_ASSET_SUBDIRS = ("blockstates", "models", "textures", "lang", "sounds", "atlases")


def sha512_file(p: Path) -> str:
    h = hashlib.sha512()
    with p.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def clean_human_name(raw: str) -> str:
    # Strip trailing MC versions like "1.21.1"
    s = re.sub(r'\s+1\.\d+(\.\d+)?$', '', raw.strip())
    return s.strip() or raw.strip()


def stage_jar(jar_path: Path, sha: str) -> bool:
    JARS_DIR.mkdir(parents=True, exist_ok=True)
    dest = JARS_DIR / f"{sha}.jar"
    if dest.exists():
        return False
    shutil.copy2(jar_path, dest)
    return True


def fix_one(m: dict) -> dict:
    pid = m["port_id"]
    policy = m.get("asset_policy", "ARR_USE_JAR")
    jar_path = Path(m.get("jar_path", ""))
    mod_dir = PORTS / pid / "mod"
    toml_path = mod_dir / "horizon-mod.toml"
    res = {
        "port_id": pid,
        "pkg_id": pid,
        "modified": False,
        "is_native": True,
        "wired_jar": False,
        "fixed_sha": False,
        "staged_jar": False,
        "extracted_files": 0,
        "items_json_added": 0,
        "tabs_fixed": 0,
        "notes": [],
    }
    if not toml_path.exists():
        res["notes"].append("missing horizon-mod.toml")
        return res

    txt = toml_path.read_text(encoding="utf-8", errors="replace")
    m_id = re.search(r'^id\s*=\s*"([^"]+)"', txt, re.M)
    pkg_id = m_id.group(1) if m_id else pid
    res["pkg_id"] = pkg_id
    res["is_native"] = bool(re.search(r'^\[native\]\s*$', txt, re.M))

    m_name = re.search(r'^name\s*=\s*"([^"]+)"', txt, re.M)
    human_name = clean_human_name(m_name.group(1)) if m_name else clean_human_name(m.get("name", pid))

    m_ns = re.search(r'^namespaces\s*=\s*\[([^\]]*)\]', txt, re.M)
    extra_ns = re.findall(r'"([^"]+)"', m_ns.group(1)) if m_ns else []
    own_ns = []
    for ns in [pkg_id] + extra_ns:
        if ns not in own_ns and ns not in COMPAT_SKIP_NS:
            own_ns.append(ns)
    # Also include the inventory mod_id if distinct and not compat/foreign
    inv_mid = m.get("mod_id", "")
    if inv_mid and inv_mid not in own_ns and inv_mid not in COMPAT_SKIP_NS:
        # Only if it's actually used inside mod/data/ or mod/assets/
        if (mod_dir / "data" / inv_mid).exists() or (mod_dir / "assets" / inv_mid).exists():
            own_ns.append(inv_mid)

    jar_names: list[str] = []
    jar_has_ns_assets: set[str] = set()
    jar_has_atlases = False
    jar_has_assets_any = False
    jar_sha = ""
    if jar_path.exists():
        try:
            with zipfile.ZipFile(jar_path) as jz:
                jar_names = jz.namelist()
            for n in jar_names:
                if n.startswith("assets/"):
                    parts = n.split("/")
                    if len(parts) >= 3:
                        ns = parts[1]
                        if ns == "minecraft" and parts[2] == "atlases":
                            jar_has_atlases = True
                        elif ns in own_ns:
                            jar_has_ns_assets.add(ns)
                            if "/textures/" in n or "/models/" in n or "/lang/" in n or "/blockstates/" in n:
                                jar_has_assets_any = True
        except Exception as exc:
            res["notes"].append(f"jar read err: {exc}")

    # Step 1a: Wire/fix [[jar]] for ARR_USE_JAR ports
    has_jar_block = "[[jar]]" in txt
    takes_assets = False
    if has_jar_block:
        takes = re.findall(r'take\s*=\s*\[([^\]]*)\]', txt)
        takes_assets = any("assets/" in t for t in takes)
        if jar_path.exists():
            jar_sha = sha512_file(jar_path)
            m_sha = re.search(r'sha512\s*=\s*"([0-9a-f]{128})"', txt)
            if m_sha:
                cur_sha = m_sha.group(1)
                if not (JARS_DIR / f"{cur_sha}.jar").exists() and cur_sha != jar_sha:
                    txt = txt.replace(cur_sha, jar_sha, 1)
                    toml_path.write_text(txt, encoding="utf-8")
                    res["fixed_sha"] = True
                    res["modified"] = True
                    cur_sha = jar_sha
                if cur_sha == jar_sha and stage_jar(jar_path, jar_sha):
                    res["staged_jar"] = True
            # Ensure take covers all owned assets/<ns> present in jar (only if there is a take = [...])
            if jar_has_ns_assets:
                m_take = re.search(r'^take\s*=\s*\[([^\]]*)\]', txt, re.M)
                if m_take:
                    cur_takes = re.findall(r'"([^"]+)"', m_take.group(1))
                    added = False
                    for ns in sorted(jar_has_ns_assets):
                        pref = f"assets/{ns}"
                        if not any(t == pref or t.startswith(pref + "/") for t in cur_takes):
                            cur_takes.append(pref)
                            added = True
                    if jar_has_atlases and "assets/minecraft/atlases" not in cur_takes:
                        cur_takes.append("assets/minecraft/atlases")
                        added = True
                    if added:
                        new_take = "take = [" + ", ".join(f'"{t}"' for t in cur_takes) + "]"
                        txt = txt[:m_take.start()] + new_take + txt[m_take.end():]
                        toml_path.write_text(txt, encoding="utf-8")
                        res["modified"] = True
                        takes_assets = True
    elif policy == "ARR_USE_JAR" and jar_path.exists() and jar_has_ns_assets and jar_has_assets_any:
        jar_sha = sha512_file(jar_path)
        if stage_jar(jar_path, jar_sha):
            res["staged_jar"] = True
        take_list = [f"assets/{ns}" for ns in sorted(jar_has_ns_assets)]
        if jar_has_atlases:
            take_list.append("assets/minecraft/atlases")
        ver = str(m.get("version", "0.0.0")).strip() or "0.0.0"
        block = (
            f'\n[[jar]]\n'
            f'id = "{pkg_id}"\n'
            f'version = "{ver}"\n'
            f'sha512 = "{jar_sha}"\n'
            f'take = [{", ".join(repr(t).replace(chr(39), chr(34)) for t in take_list)}]\n'
        )
        txt = txt.rstrip() + "\n" + block
        toml_path.write_text(txt, encoding="utf-8")
        res["wired_jar"] = True
        res["modified"] = True
        has_jar_block = True
        takes_assets = True

    # Step 1b: PERMISSIVE_EXTRACT ports missing extracted textures
    local_tex_count = sum(1 for _ in (mod_dir / "assets").glob("*/textures/**/*") if _.is_file()) if (mod_dir / "assets").exists() else 0
    if policy == "PERMISSIVE_EXTRACT" and local_tex_count == 0 and jar_path.exists() and jar_has_ns_assets:
        with zipfile.ZipFile(jar_path) as jz:
            for n in jar_names:
                if n.endswith("/") or not n.startswith("assets/"):
                    continue
                parts = n.split("/")
                if len(parts) < 4:
                    continue
                ns, sub = parts[1], parts[2]
                if ns in jar_has_ns_assets and sub in VALID_ASSET_SUBDIRS:
                    dest = mod_dir / n
                    if not dest.exists():
                        dest.parent.mkdir(parents=True, exist_ok=True)
                        dest.write_bytes(jz.read(n))
                        res["extracted_files"] += 1
        if res["extracted_files"] > 0:
            res["modified"] = True

    # Refresh effective asset sources
    has_local_assets = (mod_dir / "assets").exists() and any((mod_dir / "assets").glob("*/textures/**/*"))
    jar_covers_assets = has_jar_block and (takes_assets or "take =" not in txt)

    # Step 1c: Clean-room MC 26.4.1 assets/<ns>/items/<name>.json generation
    # Only generate pointers for owned namespaces where models/textures are available via local assets or [[jar]].
    if jar_covers_assets or has_local_assets:
        item_models: dict[str, set[str]] = {}
        block_models: dict[str, set[str]] = {}
        # From outer jar (only if [[jar]] covers assets/<ns> or permissive extract)
        if jar_path.exists() and (jar_covers_assets or policy == "PERMISSIVE_EXTRACT"):
            for n in jar_names:
                if not n.startswith("assets/") or not n.endswith(".json"):
                    continue
                parts = n.split("/")
                if len(parts) == 5 and parts[1] in own_ns and parts[2] == "models":
                    ns, kind, fname = parts[1], parts[3], parts[4][:-5]
                    if kind == "item":
                        item_models.setdefault(ns, set()).add(fname)
                    elif kind == "block":
                        block_models.setdefault(ns, set()).add(fname)
        # From mod/assets/
        for ns in own_ns:
            for kind, bucket in (("item", item_models), ("block", block_models)):
                mdir = mod_dir / "assets" / ns / "models" / kind
                if mdir.exists():
                    for mp in mdir.glob("*.json"):
                        bucket.setdefault(ns, set()).add(mp.stem)

        # Write missing assets/<ns>/items/<name>.json for every item model
        for ns in own_ns:
            # Skip if this namespace isn't covered by local assets or jar
            if ns not in jar_has_ns_assets and not (mod_dir / "assets" / ns / "models").exists():
                continue
            items_dir = mod_dir / "assets" / ns / "items"
            for name in sorted(item_models.get(ns, ())):
                out = items_dir / f"{name}.json"
                if out.exists():
                    continue
                items_dir.mkdir(parents=True, exist_ok=True)
                target_model = f"{ns}:item/{name}"
                # Horizon 26.4.1 does not implement neoforge:fluid_container / bucket_drip loaders.
                jkey = f"assets/{ns}/models/item/{name}.json"
                if jar_path.exists() and jkey in jar_names:
                    with zipfile.ZipFile(jar_path) as jz:
                        raw = jz.read(jkey).decode("utf-8", errors="ignore")
                    if "neoforge:fluid_container" in raw or "forge:fluid_container" in raw or "neoforge:item/bucket" in raw:
                        hot = any(w in name.lower() for w in ("molten", "lava", "magma", "blazing", "fiery", "blaze", "hell", "pyro", "slag", "plasma"))
                        target_model = "minecraft:item/lava_bucket" if hot else "minecraft:item/water_bucket"
                payload = {"model": {"type": "minecraft:model", "model": target_model}}
                out.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
                res["items_json_added"] += 1

            # Also cover declared horizon/block/*.json (with item != false) lacking item model
            hb_dir = mod_dir / "data" / ns / "horizon" / "block"
            if hb_dir.exists():
                for bp in sorted(hb_dir.glob("*.json")):
                    name = bp.stem
                    out = items_dir / f"{name}.json"
                    if out.exists():
                        continue
                    try:
                        bobj = json.loads(bp.read_text(encoding="utf-8", errors="replace"))
                    except Exception:
                        continue
                    if bobj.get("item") is False:
                        continue
                    if name in block_models.get(ns, ()):
                        items_dir.mkdir(parents=True, exist_ok=True)
                        payload = {"model": {"type": "minecraft:model", "model": f"{ns}:block/{name}"}}
                        out.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
                        res["items_json_added"] += 1

        if res["items_json_added"] > 0:
            res["modified"] = True

    # Step 1d: Creative tab title cleanup
    lang_keys: set[str] = set()
    for ns in own_ns:
        lp = mod_dir / "assets" / ns / "lang" / "en_us.json"
        if lp.exists():
            try:
                lang_keys.update(json.loads(lp.read_text(encoding="utf-8", errors="replace")).keys())
            except Exception:
                pass
    if jar_path.exists() and jar_covers_assets:
        with zipfile.ZipFile(jar_path) as jz:
            for ns in own_ns:
                key = f"assets/{ns}/lang/en_us.json"
                if key in jar_names:
                    try:
                        lang_keys.update(json.loads(jz.read(key).decode("utf-8", errors="replace")).keys())
                    except Exception:
                        pass

    for tp in sorted((mod_dir / "data").glob("*/horizon/creative_tab/*.json")) if (mod_dir / "data").exists() else []:
        try:
            obj = json.loads(tp.read_text(encoding="utf-8", errors="replace"))
        except Exception:
            continue
        title = obj.get("title")
        if isinstance(title, str) and (title.startswith("itemGroup.") or title.startswith("creativetab.")):
            if title not in lang_keys:
                obj["title"] = human_name
                tp.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")
                res["tabs_fixed"] += 1
                res["modified"] = True

    return res


def rebuild_one(info: dict) -> dict:
    pid = info["port_id"]
    pkg_id = info["pkg_id"]
    mod_dir = PORTS / pid / "mod"
    target_dir = PORTS / pid / ".work" / "target"
    env = os.environ.copy()
    env["PATH"] = f"{RUST_BIN}:{env.get('PATH', '')}"
    env["CARGO_HOME"] = str(CARGO_HOME)
    env["CARGO_TARGET_DIR"] = str(target_dir)
    env["RUSTC_WRAPPER"] = "/usr/bin/sccache"
    env["CARGO_BUILD_JOBS"] = "4"
    p = subprocess.run([str(CHM), "horizon-mod", "build"], cwd=str(mod_dir), env=env, text=True, capture_output=True)
    if p.returncode != 0:
        return {"port_id": pid, "ok": False, "error": (p.stderr or p.stdout)[-500:]}
    hmods = sorted((mod_dir / "target" / "horizon-mod").glob("*.hmod"))
    if not hmods:
        return {"port_id": pid, "ok": False, "error": "no .hmod produced"}
    hmod = hmods[0]
    shutil.copy2(hmod, DIST / f"{pkg_id}.hmod")
    sub = "horizon-native-mods" if info["is_native"] else "horizon-mods"
    live_dest = LIVE_DIR / sub / f"{pkg_id}.hmod"
    if live_dest.parent.exists():
        shutil.copy2(hmod, live_dest)
    # Clean per-mod target dir to keep disk lean
    if target_dir.exists():
        shutil.rmtree(target_dir, ignore_errors=True)
    return {"port_id": pid, "pkg_id": pkg_id, "ok": True}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--rebuild", action="store_true", help="Rebuild all modified .hmod files and sync to dist/ & atm10a-live")
    ap.add_argument("--workers", type=int, default=6)
    ap.add_argument("--only", nargs="*", help="Limit to specific port_ids")
    args = ap.parse_args()

    inv = json.loads(INV_PATH.read_text(encoding="utf-8"))
    mods = [m for m in inv["mods"] if m.get("category") == "to_port"]
    if args.only:
        wanted = set(args.only)
        mods = [m for m in mods if m["port_id"] in wanted]

    results = [fix_one(m) for m in mods]
    modified = [r for r in results if r["modified"]]
    summary = {
        "scanned": len(results),
        "modified_ports": len(modified),
        "jars_wired": sum(1 for r in results if r["wired_jar"]),
        "shas_fixed": sum(1 for r in results if r["fixed_sha"]),
        "jars_staged": sum(1 for r in results if r["staged_jar"]),
        "permissive_extracted_files": sum(r["extracted_files"] for r in results),
        "items_json_added": sum(r["items_json_added"] for r in results),
        "tabs_fixed": sum(r["tabs_fixed"] for r in results),
        "top_items_added": sorted(
            [(r["port_id"], r["items_json_added"]) for r in results if r["items_json_added"] > 0],
            key=lambda x: -x[1],
        )[:25],
        "wired_list": [r["port_id"] for r in results if r["wired_jar"]],
        "tabs_fixed_list": [r["port_id"] for r in results if r["tabs_fixed"] > 0],
        "modified_list": [r["port_id"] for r in modified],
    }
    print(json.dumps(summary, indent=2))

    if args.rebuild and modified:
        print(f"\n=== Rebuilding {len(modified)} modified .hmod(s) with {args.workers} workers ===")
        with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as ex:
            b_res = list(ex.map(rebuild_one, modified))
        b_ok = [r for r in b_res if r["ok"]]
        b_fail = [r for r in b_res if not r["ok"]]
        print(f"Rebuild complete: {len(b_ok)}/{len(modified)} ok, {len(b_fail)} failed")
        for f in b_fail:
            print(f"  FAIL {f['port_id']}: {f['error']}")


if __name__ == "__main__":
    main()
