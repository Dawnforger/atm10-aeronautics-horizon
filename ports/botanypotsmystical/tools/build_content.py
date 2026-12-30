#!/usr/bin/env python3
"""Generate mod/data and mod/src/data_catalog.rs for BotanyPots-Mystical from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL v2.1; upstream license retained in port dir).

Horizon 26.4.1 notes:
- Horizon forbids two mods from owning the same namespace (`content::clash`).
  To coexist cleanly with `botanypots`, this mod owns only `botanypotsmystical`
  (`namespaces = []` in `horizon-mod.toml`):
  - The 7 `data/botanypotsmystical/tags/item/soil/*.json` tag files stay in
    `mod/data/botanypotsmystical/tags/item/soil/`.
  - The 154 `botanypotsmystical:mystical_crop` recipes are normalized into
    `mod/data/botanypotsmystical/recipe/{mysticalagriculture/crop,mysticalcustomization}/*.json`
    with `bookshelf:load_conditions` stripped (Horizon does not evaluate Bookshelf's
    load condition schema).
  - The 12 `botanypots:block_derived_soil` recipes and `data/botanypots/tags/item/soil/dirt.json`
    are emitted as Rust constants in `mod/src/data_catalog.rs` and contributed at runtime
    via `Hooks::data_pack_files` so they merge cleanly without a namespace clash.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/botanypotsmystical-neoforge-1.21.1-21.1.12.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
CATALOG_RS = MOD_DIR / "src" / "data_catalog.rs"


def rust_str(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)


def extract_crop_and_tag_data() -> tuple[list[dict], list[dict], list[dict]]:
    # Remove any previous extracted namespaces (including stale foreign `botanypots/`).
    clean_dir(DATA_DIR / "botanypots")
    clean_dir(DATA_DIR / "botanypotsmystical")
    (DATA_DIR / "botanypotsmystical").mkdir(parents=True, exist_ok=True)

    crops: list[dict] = []
    soils: list[dict] = []
    dirt_tag_entries: list[dict] = []
    tier_tags: list[tuple[str, list[dict]]] = []

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if name.endswith("/") or not name.startswith("data/") or not name.endswith(".json"):
                continue
            obj = json.loads(z.read(name).decode("utf-8"))

            if name.startswith("data/botanypotsmystical/tags/"):
                rel = name[len("data/"):]
                cc.write_json(DATA_DIR / rel, obj)
                tag_id = name[len("data/botanypotsmystical/tags/item/") : -len(".json")]
                tier_tags.append((f"botanypotsmystical:{tag_id}", obj.get("values", [])))
                continue

            if name == "data/botanypots/tags/item/soil/dirt.json":
                for v in obj.get("values", []):
                    if isinstance(v, str):
                        dirt_tag_entries.append({"id": v, "required": True})
                    elif isinstance(v, dict):
                        dirt_tag_entries.append(
                            {"id": v["id"], "required": bool(v.get("required", True))}
                        )
                continue

            if name.startswith("data/botanypots/recipe/"):
                rel_after_recipe = name[len("data/botanypots/recipe/") :]
                rtype = obj.get("type", "")
                if rtype == "botanypotsmystical:mystical_crop":
                    # Strip Bookshelf load conditions (not supported natively by Horizon)
                    # and keep exact crop_id + type under our owned namespace.
                    clean_recipe = {
                        "type": rtype,
                        "crop_id": obj["crop_id"],
                    }
                    cc.write_json(
                        DATA_DIR / "botanypotsmystical" / "recipe" / rel_after_recipe,
                        clean_recipe,
                    )
                    block_req = ""
                    item_req = ""
                    for cond in obj.get("bookshelf:load_conditions", []):
                        ctype = cond.get("type")
                        vals = cond.get("values", [])
                        if ctype == "bookshelf:block_exists" and vals:
                            block_req = vals[0]
                        elif ctype == "bookshelf:item_exists" and vals:
                            item_req = vals[0]
                    crops.append(
                        {
                            "recipe_path": rel_after_recipe[: -len(".json")],
                            "crop_id": obj["crop_id"],
                            "block_id": block_req,
                            "seed_id": item_req,
                        }
                    )
                elif rtype == "botanypots:block_derived_soil":
                    soils.append(
                        {
                            "recipe_path": rel_after_recipe[: -len(".json")],
                            "block_id": obj["block"],
                            "growth_modifier": float(obj["growth_modifier"]),
                        }
                    )
                else:
                    raise RuntimeError(f"Unexpected recipe type {rtype!r} in {name}")

    return crops, soils, dirt_tag_entries


def write_catalog_rs(crops: list[dict], soils: list[dict], dirt_tag_entries: list[dict]) -> None:
    lines = [
        "// @generated by tools/build_content.py from botanypotsmystical-neoforge-1.21.1-21.1.12.jar.",
        "// Do not edit by hand; re-run `python3 tools/build_content.py`.",
        "",
        "/// A `botanypotsmystical:mystical_crop` recipe entry shipped in the upstream jar.",
        "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
        "pub struct JarCropEntry {",
        "    /// Path relative to `recipe/` (without `.json`).",
        "    pub recipe_path: &'static str,",
        "    /// Mystical Agriculture crop identifier (`crop_id`).",
        "    pub crop_id: &'static str,",
        "    /// Required crop block id from `bookshelf:load_conditions`.",
        "    pub block_id: &'static str,",
        "    /// Required seed item id from `bookshelf:load_conditions`.",
        "    pub seed_id: &'static str,",
        "}",
        "",
        "/// A `botanypots:block_derived_soil` recipe entry shipped in the upstream jar.",
        "#[derive(Clone, Copy, Debug, PartialEq)]",
        "pub struct JarSoilEntry {",
        "    /// Path relative to `data/botanypots/recipe/` (without `.json`).",
        "    pub recipe_path: &'static str,",
        "    /// Soil or crux block id.",
        "    pub block_id: &'static str,",
        "    /// BotanyPots growth speed modifier.",
        "    pub growth_modifier: f32,",
        "}",
        "",
        "/// An entry contributed to `data/botanypots/tags/item/soil/dirt.json`.",
        "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
        "pub struct JarTagEntry {",
        "    /// Item identifier.",
        "    pub id: &'static str,",
        "    /// Whether the entry is required (`false` for optional cross-mod entries).",
        "    pub required: bool,",
        "}",
        "",
        f"pub const JAR_CROPS: &[JarCropEntry] = &[",
    ]
    for c in crops:
        lines.append(
            f"    JarCropEntry {{ recipe_path: {rust_str(c['recipe_path'])}, "
            f"crop_id: {rust_str(c['crop_id'])}, "
            f"block_id: {rust_str(c['block_id'])}, "
            f"seed_id: {rust_str(c['seed_id'])} }},"
        )
    lines.append("];")
    lines.append("")
    lines.append("pub const JAR_SOILS: &[JarSoilEntry] = &[")
    for s in soils:
        lines.append(
            f"    JarSoilEntry {{ recipe_path: {rust_str(s['recipe_path'])}, "
            f"block_id: {rust_str(s['block_id'])}, "
            f"growth_modifier: {s['growth_modifier']!r}_f32 }},"
        )
    lines.append("];")
    lines.append("")
    lines.append("pub const DIRT_SOIL_TAG_ENTRIES: &[JarTagEntry] = &[")
    for e in dirt_tag_entries:
        lines.append(
            f"    JarTagEntry {{ id: {rust_str(e['id'])}, required: {'true' if e['required'] else 'false'} }},"
        )
    lines.append("];")
    lines.append("")

    CATALOG_RS.parent.mkdir(parents=True, exist_ok=True)
    CATALOG_RS.write_text("\n".join(lines), encoding="utf-8")


def copy_attribution_and_icon() -> list[str]:
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Preserve upstream LGPL-2.1 license and attribution inside the packaged .hmod.
    lic_dir = DATA_DIR / "botanypotsmystical" / "license"
    lic_dir.mkdir(parents=True, exist_ok=True)
    upstream_lic = PORT_DIR / "UPSTREAM-license_botanypotsmystical.txt"
    notice_file = PORT_DIR / "NOTICE"
    if upstream_lic.exists():
        shutil.copy2(upstream_lic, lic_dir / "license.txt")
        shutil.copy2(upstream_lic, MOD_DIR / "LICENSE")
    if notice_file.exists():
        shutil.copy2(notice_file, lic_dir / "notice.txt")
        shutil.copy2(notice_file, MOD_DIR / "NOTICE")
    with zipfile.ZipFile(JAR_PATH) as z:
        if "logo_botanypotsmystical.png" in z.namelist():
            (MOD_DIR / "icon.png").write_bytes(z.read("logo_botanypotsmystical.png"))
    return licenses


def main() -> None:
    crops, soils, dirt_tag_entries = extract_crop_and_tag_data()
    write_catalog_rs(crops, soils, dirt_tag_entries)
    licenses = copy_attribution_and_icon()
    print(
        f"[PERMISSIVE] crops={len(crops)} soils={len(soils)} "
        f"dirt_tag_entries={len(dirt_tag_entries)} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
