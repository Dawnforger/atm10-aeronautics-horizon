#!/usr/bin/env python3
"""Generate mod/assets and mod/data for AE2NetworkAnalyzer from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL-3.0)
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/AE2NetworkAnalyzer-1.21-2.1.5-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
OPTIONAL_DATA_DIR = MOD_DIR / "optional_data"
NAMESPACES = ["ae2netanalyser"]
ITEMS = ["network_analyser", "tick_analyser"]


def convert_recipe_26_4_1(recipe: dict) -> dict:
    """Convert a 1.21.1 crafting_shaped/shapeless recipe to Horizon 26.4.1 flat ingredient strings."""
    out = cc.strip_neoforge_conditions(recipe)

    def flat_ing(ing: object) -> object:
        if isinstance(ing, dict):
            if "item" in ing and isinstance(ing["item"], str):
                return ing["item"]
            if "tag" in ing and isinstance(ing["tag"], str):
                return f"#{ing['tag']}"
        if isinstance(ing, list):
            return [flat_ing(x) for x in ing]
        return ing

    if isinstance(out.get("key"), dict):
        out["key"] = {k: flat_ing(v) for k, v in out["key"].items()}
    if isinstance(out.get("ingredients"), list):
        out["ingredients"] = [flat_ing(v) for v in out["ingredients"]]
    return out


def convert_recipes() -> int:
    recipe_dir = MOD_DIR / "data" / "ae2netanalyser" / "recipe"
    converted = 0
    if not recipe_dir.is_dir():
        return 0
    for path in sorted(recipe_dir.rglob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        if isinstance(obj, dict) and obj.get("type", "").startswith("minecraft:crafting_"):
            cc.write_json(path, convert_recipe_26_4_1(obj))
            converted += 1
    return converted


def emit_horizon_declarations() -> None:
    # Horizon 26.4.1 item declarations (both tools are non-stackable single items).
    for item_id in ITEMS:
        cc.write_json(
            MOD_DIR / "data" / "ae2netanalyser" / "horizon" / "item" / f"{item_id}.json",
            {
                "template": "minecraft:paper",
                "max_stack_size": 1,
            },
        )
        # Horizon 26.4.1 item model definition referencing extracted 1.21.1 model.
        cc.write_item_definition(MOD_DIR, "ae2netanalyser", item_id)

    # Creative tab mirroring itemGroup.ae2netanalyser.
    cc.write_json(
        MOD_DIR / "data" / "ae2netanalyser" / "horizon" / "creative_tab" / "ae2netanalyser.json",
        {
            "title": "itemGroup.ae2netanalyser",
            "icon": "ae2netanalyser:network_analyser",
            "items": [f"ae2netanalyser:{item_id}" for item_id in ITEMS],
        },
    )


def stage_ae2_gated_data() -> int:
    """Move AE2-dependent recipe & advancement out of mod/data/ and emit mod/src/optional_data.rs.

    `cargo-horizon-mod` packs `src/` (not `optional_data/`) into `.hmod`, and standalone
    Horizon loads 0 invalid `ae2:*` references; `Hooks::data_pack_files` injects these files
    only when `ae2` is loaded.
    """
    entries: list[tuple[str, str, str]] = []
    mapping = (
        ("AE2_GATED_RECIPE", "recipe/analyser.json", "recipe/ae2netanalyser:analyser"),
        (
            "AE2_GATED_ADVANCEMENT",
            "advancement/recipes/misc/analyser.json",
            "advancement/ae2netanalyser:recipes/misc/analyser",
        ),
    )
    for const_name, rel, key in mapping:
        src = MOD_DIR / "data" / "ae2netanalyser" / rel
        dst = OPTIONAL_DATA_DIR / "ae2netanalyser" / rel
        if src.is_file():
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.move(str(src), str(dst))
        if dst.is_file():
            text = dst.read_text(encoding="utf-8")
            entries.append((const_name, key, text))

    # Remove empty parent folders left under mod/data/ae2netanalyser/.
    for empty_dir in (
        MOD_DIR / "data" / "ae2netanalyser" / "recipe",
        MOD_DIR / "data" / "ae2netanalyser" / "advancement" / "recipes" / "misc",
        MOD_DIR / "data" / "ae2netanalyser" / "advancement" / "recipes",
        MOD_DIR / "data" / "ae2netanalyser" / "advancement",
    ):
        if empty_dir.is_dir() and not any(empty_dir.iterdir()):
            empty_dir.rmdir()

    rs_lines = [
        "//! AE2-gated data pack entries emitted by `tools/build_content.py`.",
        "//!",
        "//! Injected via `Hooks::data_pack_files` only when `ae2` is present.",
        "",
    ]
    for const_name, key, text in entries:
        rs_lines.append(f'pub const {const_name}_KEY: &str = "{key}";')
        rs_lines.append(f'pub const {const_name}: &[u8] = r##"{text}"##.as_bytes();')
        rs_lines.append("")
    (MOD_DIR / "src" / "optional_data.rs").write_text("\n".join(rs_lines), encoding="utf-8")
    return len(entries)


def main() -> None:
    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    recipes_converted = convert_recipes()
    staged_ae2 = stage_ae2_gated_data()
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    emit_horizon_declarations()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Keep NOTICE inside mod/ so cargo-horizon-mod packs it into the .hmod bundle.
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.is_file():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")
    print(
        f"[PERMISSIVE] data={counts} recipes_converted={recipes_converted} "
        f"staged_ae2={staged_ae2} assets={assets} items={len(ITEMS)} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
