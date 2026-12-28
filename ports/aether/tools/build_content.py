#!/usr/bin/env python3
"""Build Horizon 26.4.1 data for The Aether (`aether`) without copying ARR assets.

Asset policy: ARR_USE_JAR
- Upstream Assets (textures, models, sounds, lang, blockstates, fonts, particles, shaders)
  are All Rights Reserved and are NEVER copied into `mod/assets/` or `.hmod`.
  They are wired strictly via the client-only `[[jar]]` layer in `mod/horizon-mod.toml`.
- Upstream Code/Data are clean-room ported in Rust (`mod/src/`) with Horizon 26.4.1
  recipe/tag/loot-table JSON normalized below (no `neoforge:conditions`, flat 26.4.1
  ingredient strings, `block_state_property` -> `match_block`).
"""
from __future__ import annotations

import json
import os
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/aether-1.21.1-1.5.10-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
HORIZON_HOME = PORT_DIR / ".work" / "horizon-home"

VANILLA_RECIPE_TYPES = {
    "minecraft:crafting_shaped",
    "minecraft:crafting_shapeless",
    "minecraft:smelting",
    "minecraft:blasting",
    "minecraft:stonecutting",
    "minecraft:smithing_transform",
}

# Map common NeoForge #c: item tags to vanilla items/tags so we don't emit a shared `c` namespace.
COMMON_TAG_MAP = {
    "#c:chests/wooden": "minecraft:chest",
    "#c:dusts/glowstone": "minecraft:glowstone_dust",
    "#c:dusts/redstone": "minecraft:redstone",
    "#c:feathers": "minecraft:feather",
    "#c:gems/diamond": "minecraft:diamond_block",
    "#c:ingots/gold": "minecraft:gold_ingot",
    "#c:ingots/iron": "minecraft:iron_ingot",
    "#c:leathers": "minecraft:leather",
    "#c:rods/wooden": "minecraft:stick",
    "#c:strings": "minecraft:string",
    "#c:tools/shear": "minecraft:shears",
}

REQUIRED_AETHER_ITEM_TAGS = {
    "book_of_lore_materials",
    "crafts_skyroot_planks",
    "gems/ambrosium",
    "gems/zanite",
    "moa_eggs",
    "planks_crafting",
    "processed/gravitite",
    "skyroot_stick",
    "skyroot_stick_crafting",
    "skyroot_tool_crafting",
    "swet_balls",
}


def convert_ingredient_26(obj: object) -> object:
    """Convert 1.21.1 recipe ingredient dicts to Horizon 26.4.1 flat strings."""
    if isinstance(obj, list):
        return [convert_ingredient_26(x) for x in obj]
    if isinstance(obj, dict):
        if "item" in obj and isinstance(obj["item"], str):
            return obj["item"]
        if "tag" in obj and isinstance(obj["tag"], str):
            tag = "#" + obj["tag"].lstrip("#")
            return COMMON_TAG_MAP.get(tag, tag)
    if isinstance(obj, str):
        return COMMON_TAG_MAP.get(obj, obj)
    return obj


def convert_recipe_26(data: dict) -> dict:
    """Normalize a standard vanilla recipe dict to Horizon 26.4.1 shape."""
    out = cc.strip_neoforge_conditions(data)
    if "key" in out and isinstance(out["key"], dict):
        out["key"] = {k: convert_ingredient_26(v) for k, v in out["key"].items()}
    if "ingredients" in out and isinstance(out["ingredients"], list):
        out["ingredients"] = [convert_ingredient_26(v) for v in out["ingredients"]]
    if "ingredient" in out:
        out["ingredient"] = convert_ingredient_26(out["ingredient"])
    for k in ("template", "base", "addition"):
        if k in out:
            out[k] = convert_ingredient_26(out[k])
    return out


def ensure_assets_absent() -> None:
    """Safety guard: never allow ARR assets to be placed into mod/assets/."""
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        files = [p for p in assets_dir.rglob("*") if p.is_file()]
        if files:
            raise RuntimeError(f"ARR_USE_JAR violation: unexpected files in {assets_dir}: {files[:5]}")


def ensure_jar_layer() -> None:
    """Ensure horizon-mod.toml carries the client-only [[jar]] entry."""
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" not in manifest:
        env = os.environ.copy()
        env["HORIZON_HOME"] = str(HORIZON_HOME)
        HORIZON_HOME.mkdir(parents=True, exist_ok=True)
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/aether", "assets/minecraft/atlases"])


def convert_loot_table_deep(obj: object) -> object:
    """Recursively normalize loot tables (nested conditions, `#c:` refs, strip custom `aether:*` functions)."""
    if isinstance(obj, str):
        return COMMON_TAG_MAP.get(obj, obj)
    if isinstance(obj, list):
        return [convert_loot_table_deep(x) for x in obj]
    if isinstance(obj, dict):
        out = cc.convert_loot_condition(obj)
        assert isinstance(out, dict)
        for k, v in list(out.items()):
            if k == "condition" and isinstance(v, str):
                out[k] = cc.LOOT_CONDITION_RENAMES.get(v, v)
            elif k == "functions" and isinstance(v, list):
                kept = [
                    convert_loot_table_deep(fn)
                    for fn in v
                    if not (
                        isinstance(fn, dict)
                        and isinstance(fn.get("function"), str)
                        and fn["function"].startswith("aether:")
                    )
                ]
                if kept:
                    out[k] = kept
                else:
                    out.pop(k, None)
            else:
                out[k] = convert_loot_table_deep(v)
        return out
    return obj


def build_data() -> dict[str, int]:
    """Generate Horizon 26.4.1 recipes, required aether item tags, and block loot tables."""
    data_root = MOD_DIR / "data"
    if data_root.exists():
        shutil.rmtree(data_root)
    counts = {"recipes": 0, "skipped_recipes": 0, "tags": 0, "loot_tables": 0}

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if name.endswith("/") or not name.endswith(".json"):
                continue

            # Standard crafting/smelting/blasting/stonecutting/smithing recipes.
            if name.startswith("data/aether/recipe/"):
                raw = json.loads(z.read(name).decode("utf-8"))
                if not isinstance(raw, dict):
                    continue
                if raw.get("type") not in VANILLA_RECIPE_TYPES:
                    counts["skipped_recipes"] += 1
                    continue
                if not cc.should_keep_neoforge_conditions(raw, {"minecraft", "aether"}):
                    counts["skipped_recipes"] += 1
                    continue
                cc.write_json(MOD_DIR / name, convert_recipe_26(raw))
                counts["recipes"] += 1

            # Only the aether item tags referenced by converted recipes.
            elif name.startswith("data/aether/tags/item/"):
                rel = name[len("data/aether/tags/item/") : -5]
                if rel in REQUIRED_AETHER_ITEM_TAGS:
                    raw = json.loads(z.read(name).decode("utf-8"))
                    if isinstance(raw, dict) and "values" in raw:
                        vals = []
                        for v in raw["values"]:
                            if isinstance(v, str):
                                vals.append(COMMON_TAG_MAP.get(v, v))
                            elif isinstance(v, dict) and "id" in v:
                                vid = COMMON_TAG_MAP.get(v["id"], v["id"])
                                vals.append({**v, "id": vid})
                        raw = {"values": vals}
                    cc.write_json(MOD_DIR / name, raw)
                    counts["tags"] += 1

            # Block loot tables converted for 26.4.1 (`block_state_property` -> `match_block`, including nested functions).
            elif name.startswith("data/aether/loot_table/blocks/"):
                raw = json.loads(z.read(name).decode("utf-8"))
                if isinstance(raw, dict):
                    cc.write_json(MOD_DIR / name, convert_loot_table_deep(cc.convert_loot_table(raw)))
                    counts["loot_tables"] += 1

    return counts


def main() -> None:
    ensure_assets_absent()
    ensure_jar_layer()
    counts = build_data()
    print(f"[ARR_USE_JAR] data built: {counts} (assets wired strictly via [[jar]] layer)")


if __name__ == "__main__":
    main()
