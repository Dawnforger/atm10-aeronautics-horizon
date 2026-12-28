#!/usr/bin/env python3
"""Inspect an ATM10A Java mod jar (including nested META-INF/jarjar jars) without running Java.

Writes:
  <out>/DOSSIER.md
  <out>/dossier.json
"""
import argparse
import hashlib
import io
import json
import re
import zipfile
from collections import Counter, defaultdict
from pathlib import Path

PERMISSIVE_KEYWORDS = [
    "mit", "apache", "lgpl", "gpl", "mpl", "bsd", "cc0",
    "unlicense", "wtfpl", "public domain", "cc-by", "cc by", "academic free",
]
ARR_KEYWORDS = [
    "all rights reserved", "arr", "dsmsl", "proprietary", "custom",
    "polyform", "tr7zw", "terrarium", "supplementaries team",
    "stardust labs", "no derivatives", "nc-nd", "blu's license",
]


def classify_license(lic: str) -> str:
    low = (lic or "").lower()
    if any(k in low for k in ("all rights reserved", "arr", "dsmsl", "nc-nd", "polyform", "tr7zw", "terrarium", "stardust labs")):
        return "ARR_USE_JAR"
    if any(k in low for k in PERMISSIVE_KEYWORDS):
        if "assets" in low and ("all rights" in low or "arr" in low):
            return "ARR_USE_JAR"
        return "PERMISSIVE_EXTRACT"
    if any(k in low for k in ARR_KEYWORDS):
        return "ARR_USE_JAR"
    return "ARR_USE_JAR"


def sha512_file(path: Path) -> str:
    h = hashlib.sha512()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def parse_mods_toml(txt: str) -> dict:
    info = {}
    for key in ("modId", "displayName", "version", "license", "authors", "displayURL", "issueTrackerURL"):
        m = re.search(rf'^\s*{key}\s*=\s*"([^"]+)"', txt, re.M)
        if m:
            info[key] = m.group(1)
    desc_m = re.search(r"^\s*description\s*=\s*'''(.*?)'''", txt, re.M | re.S)
    if not desc_m:
        desc_m = re.search(r'^\s*description\s*=\s*"""(.*?)"""', txt, re.M | re.S)
    if not desc_m:
        desc_m = re.search(r'^\s*description\s*=\s*"([^"]+)"', txt, re.M)
    if desc_m:
        info["description"] = desc_m.group(1).strip()[:1000]
    deps = re.findall(r'^\s*modId\s*=\s*"([^"]+)"', txt, re.M)
    # Remove self modId occurrences from dependency list
    self_id = info.get("modId")
    info["dependencies"] = sorted({d for d in deps if d != self_id and d not in ("neoforge", "minecraft", "forge")})
    return info


def scan_zip(z: zipfile.ZipFile, prefix: str = "") -> dict:
    names = z.namelist()
    meta = {}
    loader = "unknown"
    toml_name = next((n for n in ("META-INF/neoforge.mods.toml", "META-INF/mods.toml") if n in names), None)
    if toml_name:
        loader = "neoforge" if "neoforge" in toml_name else "forge"
        meta = parse_mods_toml(z.read(toml_name).decode("utf-8", errors="replace"))
    elif "fabric.mod.json" in names:
        loader = "fabric"
        fj = json.loads(z.read("fabric.mod.json").decode("utf-8", errors="replace"))
        lic_v = fj.get("license", "")
        meta = {
            "modId": fj.get("id", ""),
            "displayName": fj.get("name", ""),
            "version": str(fj.get("version", "")),
            "license": ", ".join(lic_v) if isinstance(lic_v, list) else str(lic_v),
            "description": str(fj.get("description", ""))[:1000],
            "authors": ", ".join(a if isinstance(a, str) else a.get("name", "") for a in fj.get("authors", [])),
            "dependencies": sorted(k for k in (fj.get("depends") or {}) if k not in ("minecraft", "fabricloader", "fabric-api", "java")),
        }

    assets_by_ns: dict[str, Counter] = defaultdict(Counter)
    data_by_ns: dict[str, Counter] = defaultdict(Counter)
    recipe_types: Counter = Counter()
    lang_keys = 0
    classes_by_pkg: Counter = Counter()
    interesting_classes = defaultdict(list)
    icon_candidates = []
    block_ids = []
    item_ids = []
    nested = []

    for n in names:
        if n.endswith("/"):
            continue
        if n.endswith(".class"):
            pkg = n.rsplit("/", 1)[0].replace("/", ".") if "/" in n else "(default)"
            classes_by_pkg[pkg] += 1
            cls_name = n.rsplit("/", 1)[-1][:-6]
            low = n.lower()
            for tag, pats in [
                ("blocks", ("/block/", "blocks.class")),
                ("items", ("/item/", "items.class")),
                ("block_entities", ("blockentity", "tileentity")),
                ("entities", ("/entity/",)),
                ("menus_screens", ("/menu/", "/screen/", "/gui/", "/container/")),
                ("recipes", ("/recipe/",)),
                ("commands", ("command",)),
                ("network", ("/network/", "packet", "payload")),
                ("events", ("event", "handler", "mixin")),
                ("config", ("config",)),
            ]:
                if any(p in low for p in pats) and len(interesting_classes[tag]) < 40 and "$" not in cls_name:
                    interesting_classes[tag].append(n[:-6])
        elif n.startswith("assets/"):
            parts = n.split("/")
            if len(parts) >= 3:
                ns, cat = parts[1], parts[2]
                assets_by_ns[ns][cat] += 1
                if cat == "lang" and n.endswith("en_us.json"):
                    try:
                        lang_data = json.loads(z.read(n).decode("utf-8", errors="replace"))
                        lang_keys += len(lang_data)
                    except Exception:
                        pass
                if cat == "blockstates" and n.endswith(".json"):
                    block_ids.append(f"{ns}:{Path(n).stem}")
                if cat == "items" and n.endswith(".json"):
                    item_ids.append(f"{ns}:{Path(n).stem}")
                elif cat == "models" and len(parts) >= 4 and parts[3] == "item" and n.endswith(".json"):
                    item_ids.append(f"{ns}:{Path(n).stem}")
        elif n.startswith("data/"):
            parts = n.split("/")
            if len(parts) >= 3:
                ns, cat = parts[1], parts[2]
                data_by_ns[ns][cat] += 1
                if cat in ("recipe", "recipes") and n.endswith(".json"):
                    try:
                        rj = json.loads(z.read(n).decode("utf-8", errors="replace"))
                        rtype = rj.get("type", "unknown") if isinstance(rj, dict) else "unknown"
                        recipe_types[str(rtype)] += 1
                    except Exception:
                        recipe_types["<invalid_json>"] += 1
        elif n.lower().endswith("logo.png") or n.lower().endswith("icon.png"):
            icon_candidates.append(n)
        elif n.startswith("META-INF/jarjar/") and n.endswith(".jar"):
            raw = z.read(n)
            try:
                with zipfile.ZipFile(io.BytesIO(raw)) as nz:
                    nested.append({"jar_entry": n, **scan_zip(nz, prefix=f"{prefix}{n}!")})
            except Exception as exc:
                nested.append({"jar_entry": n, "error": str(exc)})

    return {
        "loader": loader,
        "meta": meta,
        "total_classes": sum(classes_by_pkg.values()),
        "top_packages": dict(classes_by_pkg.most_common(20)),
        "interesting_classes": dict(interesting_classes),
        "assets_by_ns": {k: dict(v.most_common()) for k, v in sorted(assets_by_ns.items())},
        "data_by_ns": {k: dict(v.most_common()) for k, v in sorted(data_by_ns.items())},
        "recipe_types": dict(recipe_types.most_common(25)),
        "lang_en_us_keys": lang_keys,
        "blockstate_ids_sample": sorted(set(block_ids))[:100],
        "blockstate_count": len(set(block_ids)),
        "item_ids_sample": sorted(set(item_ids))[:100],
        "item_count": len(set(item_ids)),
        "icon_candidates": icon_candidates,
        "nested_jars": nested,
    }


def render_markdown(dossier: dict) -> str:
    m = dossier.get("meta") or {}
    lines = [
        f"# Dossier: {m.get('displayName') or dossier['jar_file']} (`{m.get('modId', '?')}`)",
        "",
        f"- **Jar:** `{dossier['jar_path']}`",
        f"- **SHA-512:** `{dossier['sha512']}`",
        f"- **Size:** {dossier['size_bytes']:,} bytes",
        f"- **Loader:** {dossier['loader']} | **Version:** {m.get('version', '?')}",
        f"- **License:** {m.get('license', 'Unknown')} → **Policy:** `{dossier['asset_policy']}`",
        f"- **Authors:** {m.get('authors', '?')}",
        f"- **URL:** {m.get('displayURL') or m.get('issueTrackerURL') or '-'}",
        f"- **Dependencies:** {', '.join(m.get('dependencies') or []) or 'none'}",
        f"- **Totals:** {dossier['total_classes']} classes, {dossier['blockstate_count']} blockstates, {dossier['item_count']} item models, {dossier['lang_en_us_keys']} en_us lang keys",
        "",
    ]
    if m.get("description"):
        lines.extend(["## Description", "", m["description"], ""])

    if dossier["asset_policy"] == "ARR_USE_JAR":
        lines.extend([
            "## License Rule (MANDATORY)",
            "",
            "This mod is **ARR / restricted**. Do **NOT** copy textures, models, sounds, or lang files into `mod/assets/` or the `.hmod`.",
            "Write 100% clean-room Rust behavior. Wire the player's local jar using `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` passive layer) or clean-room procedural assets.",
            "",
        ])
    else:
        lines.extend([
            "## License Rule",
            "",
            "Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.",
            "",
        ])

    if dossier["data_by_ns"]:
        lines.extend(["## Data Inventory (`data/`)", ""])
        for ns, cats in dossier["data_by_ns"].items():
            summary = ", ".join(f"`{k}`: {v}" for k, v in cats.items())
            lines.append(f"- **`data/{ns}/`**: {summary}")
        lines.append("")

    if dossier["assets_by_ns"]:
        lines.extend(["## Asset Inventory (`assets/`)", ""])
        for ns, cats in dossier["assets_by_ns"].items():
            summary = ", ".join(f"`{k}`: {v}" for k, v in cats.items())
            lines.append(f"- **`assets/{ns}/`**: {summary}")
        lines.append("")

    if dossier["recipe_types"]:
        lines.extend(["## Recipe Types", ""])
        for rt, cnt in dossier["recipe_types"].items():
            lines.append(f"- `{rt}`: {cnt}")
        lines.append("")

    if dossier["top_packages"]:
        lines.extend(["## Top Java Packages", ""])
        for pkg, cnt in dossier["top_packages"].items():
            lines.append(f"- `{pkg}` ({cnt} classes)")
        lines.append("")

    if dossier["interesting_classes"]:
        lines.extend(["## Key Java Classes (Sample)", ""])
        for cat, clss in dossier["interesting_classes"].items():
            lines.append(f"### {cat}")
            for c in clss[:25]:
                lines.append(f"- `{c}`")
            lines.append("")

    if dossier["nested_jars"]:
        lines.extend(["## Nested JarJar Modules", ""])
        for nj in dossier["nested_jars"]:
            nm = nj.get("meta") or {}
            lines.append(f"- `{nj['jar_entry']}` — `{nm.get('modId', '?')}` ({nj.get('total_classes', 0)} classes, license: {nm.get('license', '?')})")
        lines.append("")

    return "\n".join(lines) + "\n"


def inspect_jar(jar_path: Path) -> dict:
    with zipfile.ZipFile(jar_path) as z:
        data = scan_zip(z)
    lic = (data.get("meta") or {}).get("license", "")
    data.update({
        "jar_file": jar_path.name,
        "jar_path": str(jar_path),
        "size_bytes": jar_path.stat().st_size,
        "sha512": sha512_file(jar_path),
        "asset_policy": classify_license(lic),
    })
    return data


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("jar_path", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()

    args.out.mkdir(parents=True, exist_ok=True)
    dossier = inspect_jar(args.jar_path)
    (args.out / "dossier.json").write_text(json.dumps(dossier, indent=2) + "\n", encoding="utf-8")
    (args.out / "DOSSIER.md").write_text(render_markdown(dossier), encoding="utf-8")
    print(f"Wrote dossier for {args.jar_path.name} -> {args.out}")


if __name__ == "__main__":
    main()
