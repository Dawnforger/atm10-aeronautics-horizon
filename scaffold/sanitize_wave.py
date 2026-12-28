#!/usr/bin/env python3
"""Pre-flight sanitizer for a wave/batch of Horizon 26.4.1 mod ports before wave_verify.py.

1. Strips shared compat namespaces (`curios`, `trinkets`, `accessories`, `jei`, `emi`, `rei`,
   `patchouli`, `kubejs`, `modonomicon`, `ftbquests`, `ftblibrary`, `guideme`) from
   `horizon-mod.toml` and deletes stray `mod/data/<compat_ns>/` directories.
2. Replaces invalid sound-group strings in `mod/data/*/horizon/block/*.json` with vanilla block IDs.
3. Reports any cross-mod namespace collisions across the given port_ids.
4. Re-packs any modified mod with `cargo-horizon-mod horizon-mod build` into `dist/<pkg_id>.hmod`.
"""
import argparse
import json
import os
import re
import shutil
import subprocess
from collections import defaultdict
from pathlib import Path

ROOT = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
PORTS_DIR = ROOT / "ports"
DIST_DIR = ROOT / "dist"
CHM = Path("/home/dawn/Documents/Claude/occultism-port/.work/horizon-tool-target/release/cargo-horizon-mod")
RUST_BIN = Path("/home/dawn/.local/share/horizon-launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin")
CARGO_HOME = Path("/home/dawn/Documents/Claude/occultism-port/.work/cargo-home")

COMPAT_NS = {
    "curios", "trinkets", "accessories", "baubles",
    "jei", "emi", "rei", "jade", "waila", "theoneprobe",
    "patchouli", "kubejs", "modonomicon", "ftbquests", "ftblibrary", "guideme",
}

FOREIGN_PARENT_NS = {
    "ae2", "create", "mekanism", "refinedstorage", "ars_nouveau", "botanypots",
    "mysticalagriculture", "occultism", "sophisticatedstorage", "productivebees",
    "oritech", "sable",
}

SOUND_MAP = {
    '"minecraft:metal"': '"minecraft:iron_block"',
    '"minecraft:copper"': '"minecraft:copper_block"',
    '"minecraft:wood"': '"minecraft:oak_planks"',
    '"minecraft:wool"': '"minecraft:white_wool"',
    '"minecraft:grass"': '"minecraft:grass_block"',
    '"minecraft:iron"': '"minecraft:iron_block"',
    '"minecraft:gold"': '"minecraft:gold_block"',
    '"minecraft:diamond"': '"minecraft:diamond_block"',
    '"minecraft:emerald"': '"minecraft:emerald_block"',
    '"minecraft:netherite"': '"minecraft:netherite_block"',
    '"minecraft:chain"': '"minecraft:iron_chain"',
}


def sanitize_port(pid: str) -> tuple[bool, list[str]]:
    port_dir = PORTS_DIR / pid
    mod_dir = port_dir / "mod"
    toml = mod_dir / "horizon-mod.toml"
    if not toml.exists():
        return False, []

    modified = False
    txt = toml.read_text(encoding="utf-8", errors="replace")
    id_m = re.search(r'^id\s*=\s*"([^"]+)"', txt, re.M)
    pkg_id = id_m.group(1) if id_m else pid
    m_ns = re.search(r'^namespaces\s*=\s*\[([^\]]*)\]', txt, re.M)
    declared_ns = []
    if m_ns:
        raw_ns = re.findall(r'"([^"]+)"', m_ns.group(1))
        kept = [ns for ns in raw_ns if ns == pkg_id or ns not in COMPAT_NS]
        if len(kept) != len(raw_ns):
            modified = True
            if kept:
                repl = "namespaces = [" + ", ".join(f'"{ns}"' for ns in kept) + "]"
            else:
                repl = ""
            txt = re.sub(r'\n?namespaces\s*=\s*\[[^\]]*\]', ("\n" + repl) if repl else "", txt, count=1)
            toml.write_text(txt, encoding="utf-8")
        declared_ns = kept

    # Delete stray mod/data/<compat_ns>/ dirs (never delete the mod's own namespace!)
    for cns in COMPAT_NS:
        if cns == pkg_id:
            continue
        d = mod_dir / "data" / cns
        if d.exists():
            shutil.rmtree(d)
            modified = True

    # Fix invalid sound-group strings in horizon/block/*.json
    for bp in (mod_dir / "data").glob("*/horizon/block/*.json"):
        btxt = bp.read_text(encoding="utf-8", errors="replace")
        orig = btxt
        for k, v in SOUND_MAP.items():
            btxt = btxt.replace(k, v)
        if btxt != orig:
            bp.write_text(btxt, encoding="utf-8")
            modified = True

    # Also patch tools/build_content.py if it contains those exact quoted sound-group keys
    for tp in list((port_dir / "tools").glob("*.py")) + list((mod_dir / "src").rglob("*.rs")):
        ttxt = tp.read_text(encoding="utf-8", errors="replace")
        orig = ttxt
        for k, v in SOUND_MAP.items():
            ttxt = ttxt.replace(k, v)
        if ttxt != orig:
            tp.write_text(ttxt, encoding="utf-8")
            if tp.suffix == ".rs":
                modified = True

    # Include pkg_id as owned namespace
    id_m = re.search(r'^id\s*=\s*"([^"]+)"', txt, re.M)
    pkg_id = id_m.group(1) if id_m else pid

    # Auto-stage any [[jar]] sha512 referenced in horizon-mod.toml if missing from ~/.local/share/horizon/jars/
    jars_dir = Path.home() / ".local" / "share" / "horizon" / "jars"
    dossier_path = port_dir / "dossier.json"
    if dossier_path.exists():
        try:
            dj = json.loads(dossier_path.read_text(encoding="utf-8", errors="replace"))
            src_jar = Path(dj.get("jar_path", ""))
            for m_sha in re.finditer(r'sha512\s*=\s*"([0-9a-f]{128})"', txt):
                sha = m_sha.group(1)
                dest = jars_dir / f"{sha}.jar"
                if not dest.exists() and src_jar.exists() and dj.get("sha512") == sha:
                    jars_dir.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(src_jar, dest)
                    print(f"[stage-jar] {pid}: staged {src_jar.name} -> {dest.name[:16]}...")
        except Exception:
            pass

    # Build set of declared own-mod block names (JSON + Rust source mentions) for undeclared tag checks
    own_blocks_json = {p.stem for p in (mod_dir / "data" / pkg_id / "horizon" / "block").glob("*.json")}
    rust_src = "\n".join(rp.read_text(encoding="utf-8", errors="replace") for rp in (mod_dir / "src").rglob("*.rs")) if (mod_dir / "src").exists() else ""

    # Wrap bare foreign, #c:/c:, and undeclared own-mod tag entries as {"id": ..., "required": false}
    # so unresolved tags (including nested mineable/*.json) never roll back Horizon resource packs.
    safe_prefixes = ("minecraft:", "#minecraft:")
    for tp in (mod_dir / "data").rglob("tags/**/*.json"):
        try:
            obj = json.loads(tp.read_text(encoding="utf-8", errors="replace"))
        except Exception:
            continue
        if not isinstance(obj, dict) or not isinstance(obj.get("values"), list):
            continue
        is_block_tag = "tags/block/" in str(tp).replace("\\", "/")
        changed = False
        if isinstance(obj.get("remove"), list):
            new_rm = [
                r for r in obj["remove"]
                if not (isinstance(r, str) and ":" in r and not r.startswith(safe_prefixes) and not r.startswith(f"{pkg_id}:"))
            ]
            if len(new_rm) != len(obj["remove"]):
                if new_rm:
                    obj["remove"] = new_rm
                else:
                    obj.pop("remove", None)
                changed = True
        new_vals = []
        for v in obj["values"]:
            if isinstance(v, str) and ":" in v:
                if v.startswith(safe_prefixes):
                    new_vals.append(v)
                elif v.startswith(f"{pkg_id}:") or v.startswith(f"#{pkg_id}:"):
                    raw_name = v.split(":", 1)[1]
                    if is_block_tag and not v.startswith("#") and raw_name not in own_blocks_json and raw_name not in rust_src:
                        new_vals.append({"id": v, "required": False})
                        changed = True
                    else:
                        new_vals.append(v)
                else:
                    # Foreign namespace or #c:/c:
                    new_vals.append({"id": v, "required": False})
                    changed = True
            elif isinstance(v, dict) and isinstance(v.get("id"), str) and not v.get("required", True) is False:
                vid = v["id"]
                if ":" in vid and not vid.startswith(safe_prefixes):
                    if not (vid.startswith(f"{pkg_id}:") or vid.startswith(f"#{pkg_id}:")):
                        nv = dict(v)
                        nv["required"] = False
                        new_vals.append(nv)
                        changed = True
                    else:
                        raw_name = vid.split(":", 1)[1]
                        if is_block_tag and not vid.startswith("#") and raw_name not in own_blocks_json and raw_name not in rust_src:
                            nv = dict(v)
                            nv["required"] = False
                            new_vals.append(nv)
                            changed = True
                        else:
                            new_vals.append(v)
                else:
                    new_vals.append(v)
            else:
                new_vals.append(v)
        if changed:
            obj["values"] = new_vals
            tp.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")
            modified = True

    if m_ns:
        raw_ns = re.findall(r'"([^"]+)"', m_ns.group(1))
        kept = [ns for ns in raw_ns if ns == pkg_id or (ns not in COMPAT_NS and ns not in FOREIGN_PARENT_NS)]
        if len(kept) != len(raw_ns):
            modified = True
            if kept:
                repl = "namespaces = [" + ", ".join(f'"{ns}"' for ns in kept) + "]"
            else:
                repl = ""
            txt = re.sub(r'\n?namespaces\s*=\s*\[[^\]]*\]', ("\n" + repl) if repl else "", txt, count=1)
            toml.write_text(txt, encoding="utf-8")
        declared_ns = kept

    # Delete stray mod/data/<compat_ns>/ dirs and foreign parent dirs
    for cns in COMPAT_NS:
        if cns == pkg_id:
            continue
        d = mod_dir / "data" / cns
        if d.exists():
            shutil.rmtree(d)
            modified = True
    for fns in FOREIGN_PARENT_NS:
        if fns == pkg_id:
            continue
        for sub in ("data", "assets"):
            d = mod_dir / sub / fns
            if d.exists():
                shutil.rmtree(d)
                modified = True
    if pkg_id not in declared_ns:
        declared_ns.append(pkg_id)

    return modified, declared_ns


def repack(pid: str) -> tuple[bool, str]:
    port_dir = PORTS_DIR / pid
    mod_dir = port_dir / "mod"
    status_p = port_dir / "STATUS.json"
    pkg_id = pid
    if status_p.exists():
        try:
            pkg_id = json.loads(status_p.read_text()).get("pkg_id", pid)
        except Exception:
            pass
    env = os.environ.copy()
    env["PATH"] = f"{RUST_BIN}:{env.get('PATH', '')}"
    env["CARGO_HOME"] = str(CARGO_HOME)
    env["CARGO_TARGET_DIR"] = str(port_dir / ".work" / "target")
    env["RUSTC_WRAPPER"] = "/usr/bin/sccache"
    res = subprocess.run([str(CHM), "horizon-mod", "build"], cwd=str(mod_dir), env=env, text=True, capture_output=True)
    if res.returncode != 0:
        return False, (res.stderr or res.stdout)[-400:]
    hmods = sorted((mod_dir / "target" / "horizon-mod").glob("*.hmod"))
    if not hmods:
        return False, "no .hmod produced"
    shutil.copy2(hmods[0], DIST_DIR / f"{pkg_id}.hmod")
    return True, str(DIST_DIR / f"{pkg_id}.hmod")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("port_ids", nargs="+")
    ap.add_argument("--no-repack", action="store_true")
    args = ap.parse_args()

    owners: dict[str, list[str]] = defaultdict(list)
    repacked = []
    failed = []
    for pid in args.port_ids:
        modified, ns_list = sanitize_port(pid)
        for ns in ns_list:
            owners[ns].append(pid)
        if modified and not args.no_repack:
            ok, msg = repack(pid)
            if ok:
                repacked.append(pid)
            else:
                failed.append((pid, msg))

    collisions = {ns: pids for ns, pids in owners.items() if len(pids) > 1}
    print(json.dumps({"repacked": repacked, "failed": failed, "collisions": collisions}, indent=2))
    raise SystemExit(1 if failed else 0)


if __name__ == "__main__":
    main()
