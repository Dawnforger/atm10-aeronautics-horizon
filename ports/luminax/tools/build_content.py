#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Luminax from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPLv3, upstream author: Satherov).

Produces:
- assets/luminax/{blockstates,models,textures,lang} extracted from source jar
  (preserves `no_shade_*` models with `neoforge_data` fullbright lighting, which
  Horizon 0342a42 supports natively).
- assets/luminax/items/<id>.json (192 Horizon/MC 26.4.1 item model definitions).
- data/luminax/horizon/block/<id>.json (192 block declarations matching
  BlockSet.java: bright variants light=15, dim variants light=0, exact vanilla
  stone templates).
- data/luminax/horizon/creative_tab/creative_tab.json (all 192 items in BlockSet order,
  matching upstream LuminaxRegistry.CREATIVE_TAB id `luminax:creative_tab`).
- data/luminax/loot_table/blocks/*.json (192 loot tables, Horizon 26.4.1 format).
- data/luminax/recipe/*.json (192 crafting recipes + 32 tint recipes moved from
  data/minecraft/recipe/ so we do not pollute the minecraft: recipe namespace),
  with ingredients normalized to bare-string 26.4.1 format.
- data/luminax/advancement/recipes/misc/*.json (192 + 32 tint recipe advancements
  rewritten to reference luminax:tint_*).
- data/luminax/tags/{block,item}/*.json (24 tags).
- data/minecraft/tags/{block,item}/*.json (9 merged vanilla tags, including
  mineable/pickaxe, buttons, slabs, stairs, walls).
- data/c/tags/item/{dyes/<color>,dusts/glowstone}.json (17 common tag fallbacks
  so #c:dyes/* and #c:dusts/glowstone resolve standalone and merge cleanly).
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/luminax-1.3.1_neoforge_1.21.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["luminax"]

# Exact order from com.satherov.luminax.content.LuminaxRegistry
COLORS = [
    "white",
    "light_gray",
    "gray",
    "black",
    "brown",
    "red",
    "orange",
    "yellow",
    "lime",
    "green",
    "cyan",
    "light_blue",
    "blue",
    "purple",
    "magenta",
    "pink",
]

# Exact templates from com.satherov.luminax.content.BlockSet
VARIANTS = [
    ("block", "minecraft:stone"),
    ("stairs", "minecraft:stone_stairs"),
    ("slab", "minecraft:stone_slab"),
    ("wall", "minecraft:stone_brick_wall"),
    ("pressure_plate", "minecraft:stone_pressure_plate"),
    ("button", "minecraft:stone_button"),
]


def normalize_ingredient(ing: object) -> object:
    """Convert 1.21.1 recipe ingredient object to Horizon 26.4.1 bare-string format."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing and len(ing) == 1:
            return ing["item"]
        if "tag" in ing and len(ing) == 1:
            return f"#{ing['tag']}"
    if isinstance(ing, list):
        return [normalize_ingredient(x) for x in ing]
    return ing


def normalize_recipe(obj: dict) -> dict:
    """Normalize a 1.21.1 crafting recipe JSON dict to Horizon 26.4.1 format."""
    out = cc.strip_neoforge_conditions(obj)
    if "key" in out and isinstance(out["key"], dict):
        out["key"] = {k: normalize_ingredient(v) for k, v in out["key"].items()}
    if "ingredients" in out and isinstance(out["ingredients"], list):
        out["ingredients"] = [normalize_ingredient(v) for v in out["ingredients"]]
    if "ingredient" in out:
        out["ingredient"] = normalize_ingredient(out["ingredient"])
    return out


def rewrite_tint_advancement(obj: dict) -> dict:
    """Rewrite minecraft:tint_* recipe references in tint recipe advancements to luminax:tint_*."""
    text = json.dumps(obj)
    text = text.replace('"minecraft:tint_', '"luminax:tint_')
    return json.loads(text)


def normalize_loot_tables_26_4_1() -> int:
    """Convert MC 1.21.1 block loot tables to Horizon 26.4.1 schema.

    Horizon 0342a42 expects:
    - pool `"condition": {"type": "minecraft:survives_explosion"}` (singular, with `"type"`)
      instead of 1.21.1 `"conditions": [{"condition": "minecraft:survives_explosion"}]`
    - integer `"rolls": 1` (and omits `"bonus_rolls": 0.0`)
    Matches Horizon 26.4.1 vanilla `stone_stairs.json`, `stone_button.json`, `amethyst_block.json`.
    """
    converted = 0
    loot_dir = MOD_DIR / "data" / "luminax" / "loot_table" / "blocks"
    for path in sorted(loot_dir.glob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        out_pools = []
        for pool in obj.get("pools", []):
            new_pool: dict[str, object] = {}
            conds = pool.get("conditions")
            if isinstance(conds, list) and len(conds) == 1 and isinstance(conds[0], dict):
                c = conds[0]
                if isinstance(c.get("condition"), str):
                    new_pool["condition"] = {"type": c["condition"]}
                else:
                    new_pool["condition"] = c
            elif "condition" in pool:
                new_pool["condition"] = pool["condition"]
            new_pool["entries"] = pool["entries"]
            rolls = pool.get("rolls", 1)
            new_pool["rolls"] = int(rolls) if isinstance(rolls, float) and rolls.is_integer() else rolls
            out_pools.append(new_pool)
        obj["pools"] = out_pools
        cc.write_json(path, obj)
        converted += 1
    return converted


def normalize_advancements_26_4_1() -> int:
    """Convert `minecraft:recipe_unlocked` condition key `"recipe"` -> `"recipes"` for 26.4.1."""
    converted = 0
    adv_dir = MOD_DIR / "data" / "luminax" / "advancement" / "recipes" / "misc"
    for path in sorted(adv_dir.glob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        changed = False
        for crit in (obj.get("criteria") or {}).values():
            if isinstance(crit, dict) and crit.get("trigger") == "minecraft:recipe_unlocked":
                cond = crit.get("conditions")
                if isinstance(cond, dict) and "recipe" in cond and "recipes" not in cond:
                    cond["recipes"] = cond.pop("recipe")
                    changed = True
        if changed:
            cc.write_json(path, obj)
            converted += 1
    return converted


def clean_output_dirs() -> None:
    for rel in (
        MOD_DIR / "assets" / "luminax",
        MOD_DIR / "data" / "luminax",
        MOD_DIR / "data" / "minecraft",
        MOD_DIR / "data" / "c",
    ):
        if rel.exists():
            shutil.rmtree(rel)


def generate_block_declarations() -> list[str]:
    """Write data/luminax/horizon/block/<id>.json and assets/luminax/items/<id>.json.

    Returns all 192 item IDs in exact LuminaxRegistry / BlockSet registration order.
    """
    ordered_items: list[str] = []
    for color in COLORS:
        for dim in (False, True):
            prefix = "dim_" if dim else ""
            light = 0 if dim else 15
            for suffix, template in VARIANTS:
                block_path = f"{prefix}{color}_luminax_{suffix}"
                full_id = f"luminax:{block_path}"
                decl: dict[str, object] = {
                    "template": template,
                    "item": True,
                }
                if light > 0:
                    decl["properties"] = {"light": light}
                cc.write_json(MOD_DIR / "data" / "luminax" / "horizon" / "block" / f"{block_path}.json", decl)
                cc.write_item_definition(MOD_DIR, "luminax", block_path, f"luminax:item/{block_path}")
                ordered_items.append(full_id)
    return ordered_items


def qualify_vanilla_model_parents() -> int:
    """Prefix unqualified vanilla parent paths (e.g. `block/cube`) with `minecraft:`.

    Upstream Luminax 1.3.1 datagen emits unqualified `block/block`, `block/cube`,
    and `block/thin_block` parents in 7 `no_shade_*.json` models. Qualifying them
    with `minecraft:` keeps every model chain unambiguous in MC 26.4.1 / Horizon
    while leaving `shade: false`, `ambientocclusion: false`, and `neoforge_data`
    untouched.
    """
    fixed = 0
    models_dir = MOD_DIR / "assets" / "luminax" / "models"
    for path in sorted(models_dir.rglob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        parent = obj.get("parent")
        if isinstance(parent, str) and parent and ":" not in parent:
            obj["parent"] = f"minecraft:{parent}"
            cc.write_json(path, obj)
            fixed += 1
    return fixed


def generate_creative_tab(ordered_items: list[str]) -> None:
    cc.write_json(
        MOD_DIR / "data" / "luminax" / "horizon" / "creative_tab" / "creative_tab.json",
        {
            "title": "itemGroup.luminax",
            "icon": "luminax:white_luminax_block",
            "items": ordered_items,
        },
    )


def generate_common_tags() -> int:
    """Emit minimal #c:dyes/<color> and #c:dusts/glowstone tags so recipes resolve standalone."""
    count = 0
    for color in COLORS:
        cc.write_json(
            MOD_DIR / "data" / "c" / "tags" / "item" / "dyes" / f"{color}.json",
            {"values": [f"minecraft:{color}_dye"]},
        )
        count += 1
    cc.write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "dusts" / "glowstone.json",
        {"values": ["minecraft:glowstone_dust"]},
    )
    count += 1
    return count


def extract_recipes_and_minecraft_tags() -> dict[str, int]:
    """Normalize luminax recipes, relocate minecraft:tint_* recipes to luminax:, copy vanilla tags."""
    counts = {
        "luminax_recipes": 0,
        "tint_recipes": 0,
        "tint_advancements": 0,
        "minecraft_tags": 0,
    }
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if name.endswith("/"):
                continue
            if name.startswith("data/luminax/recipe/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, normalize_recipe(obj))
                counts["luminax_recipes"] += 1
            elif name.startswith("data/minecraft/recipe/tint_") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                rel = name.replace("data/minecraft/recipe/", "data/luminax/recipe/", 1)
                cc.write_json(MOD_DIR / rel, normalize_recipe(obj))
                counts["tint_recipes"] += 1
            elif name.startswith("data/minecraft/advancement/recipes/misc/tint_") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                rel = name.replace("data/minecraft/advancement/", "data/luminax/advancement/", 1)
                cc.write_json(MOD_DIR / rel, rewrite_tint_advancement(obj))
                counts["tint_advancements"] += 1
            elif name.startswith("data/minecraft/tags/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, obj)
                counts["minecraft_tags"] += 1
    return counts


def main() -> None:
    clean_output_dirs()
    # Extract assets (blockstates, models incl. no_shade_*, textures, lang)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    qualified_parents = qualify_vanilla_model_parents()
    # Extract luminax loot tables, advancements, and tags (recipes handled separately for normalization)
    data_counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        NAMESPACES,
        convert_loot=True,
        allowed_folders={"loot_table", "advancement", "tags"},
    )
    recipe_counts = extract_recipes_and_minecraft_tags()
    loot_converted = normalize_loot_tables_26_4_1()
    adv_converted = normalize_advancements_26_4_1()
    ordered_items = generate_block_declarations()
    generate_creative_tab(ordered_items)
    common_tags = generate_common_tags()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    print(
        f"[PERMISSIVE_EXTRACT] assets={assets} qualified_parents={qualified_parents} "
        f"items={len(ordered_items)} loot_26_4_1={loot_converted} adv_26_4_1={adv_converted} "
        f"data={data_counts} recipes={recipe_counts} "
        f"common_tags={common_tags} upstream_licenses={licenses}"
    )


if __name__ == "__main__":
    main()
