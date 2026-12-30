#!/usr/bin/env python3
"""Stage external jar layer and emit clean-room Horizon 26.4.1 glue for `mcwstairs`.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/assets/.
- Wires the player's local jar as a passive [[jar]] layer via `cargo-horizon-mod use-jar`.
- Removes `data/mcwstairs/recipe` and `data/mcwstairs/advancement` from [[jar]] take because
  MC 1.21.1 object ingredients (`{"item": "..."}`) are rejected by Horizon 0342a42 (MC 26.4.1)
  and upstream `deepslate.json` contains a typo (`cobbled_deepslate_brick_*`).
- Emits clean-room Horizon 26.4.1 content:
  * assets/mcwstairs/items/<id>.json (224 MC 26.4.1 item model definitions)
  * data/mcwstairs/horizon/creative_tab/mcwstairs.json (224 items in exact TabInit order)
  * data/mcwstairs/recipe/<id>.json (224 flat-string MC 26.4.1 recipes: 80 shaped, 144 stonecutting)
  * data/mcwstairs/advancement/recipes/<mat>.json (23 flat-string advancements unlocking 224/224 recipes)
"""
from __future__ import annotations

import json
import re
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path(
    "/home/dawn/Desktop/atm10A server files/mods/mcw-mcwstairs-1.0.2-mc1.21.1neoforge.jar"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "mcwstairs"

# 10 wooden materials (crafting_shaped, fuel burn time 300 ticks, wood sounds).
# Maps material -> (log/stem item, stripped item, slab item, fence item).
WOOD_MATERIALS: dict[str, tuple[str, str, str, str]] = {
    "oak": ("minecraft:oak_log", "minecraft:stripped_oak_log", "minecraft:oak_slab", "minecraft:oak_fence"),
    "spruce": ("minecraft:spruce_log", "minecraft:stripped_spruce_log", "minecraft:spruce_slab", "minecraft:spruce_fence"),
    "birch": ("minecraft:birch_log", "minecraft:stripped_birch_log", "minecraft:birch_slab", "minecraft:birch_fence"),
    "jungle": ("minecraft:jungle_log", "minecraft:stripped_jungle_log", "minecraft:jungle_slab", "minecraft:jungle_fence"),
    "acacia": ("minecraft:acacia_log", "minecraft:stripped_acacia_log", "minecraft:acacia_slab", "minecraft:acacia_fence"),
    "dark_oak": ("minecraft:dark_oak_log", "minecraft:stripped_dark_oak_log", "minecraft:dark_oak_slab", "minecraft:dark_oak_fence"),
    "crimson": ("minecraft:crimson_stem", "minecraft:stripped_crimson_stem", "minecraft:crimson_slab", "minecraft:crimson_fence"),
    "warped": ("minecraft:warped_stem", "minecraft:stripped_warped_stem", "minecraft:warped_slab", "minecraft:warped_fence"),
    "mangrove": ("minecraft:mangrove_log", "minecraft:stripped_mangrove_log", "minecraft:mangrove_slab", "minecraft:mangrove_fence"),
    "cherry": ("minecraft:cherry_log", "minecraft:stripped_cherry_log", "minecraft:cherry_slab", "minecraft:cherry_fence"),
}

# 18 stone materials (stonecutting, pickaxe required, stone sounds).
STONE_MATERIALS: dict[str, str] = {
    "cobblestone": "minecraft:cobblestone",
    "stone_brick": "minecraft:stone_bricks",
    "mossy_cobblestone": "minecraft:mossy_cobblestone",
    "mossy_stone_brick": "minecraft:mossy_stone_bricks",
    "granite": "minecraft:granite",
    "diorite": "minecraft:diorite",
    "andesite": "minecraft:andesite",
    "cobbled_deepslate": "minecraft:cobbled_deepslate",
    "deepslate_brick": "minecraft:deepslate_bricks",
    "brick": "minecraft:bricks",
    "mud_brick": "minecraft:mud_bricks",
    "sandstone": "minecraft:sandstone",
    "red_sandstone": "minecraft:red_sandstone",
    "prismarine": "minecraft:prismarine",
    "nether_brick": "minecraft:nether_bricks",
    "red_nether_brick": "minecraft:red_nether_bricks",
    "blackstone": "minecraft:blackstone",
    "quartz": "minecraft:quartz_block",
}

# All 28 materials in exact upstream registration order (10 wood, 18 stone).
MATERIALS = list(WOOD_MATERIALS.keys()) + list(STONE_MATERIALS.keys())

# All 8 block families in exact upstream TabInit order.
FAMILIES = [
    "terrace_stairs",
    "skyline_stairs",
    "compact_stairs",
    "bulk_stairs",
    "loft_stairs",
    "balcony",
    "railing",
    "platform",
]

# Stonecutting output counts per family.
STONECUT_COUNTS: dict[str, int] = {
    "terrace_stairs": 1,
    "skyline_stairs": 1,
    "compact_stairs": 1,
    "bulk_stairs": 1,
    "loft_stairs": 1,
    "balcony": 2,
    "railing": 2,
    "platform": 3,
}

# Clean-room advancement groups matching upstream trigger items (fixed cobbled_deepslate IDs).
ADVANCEMENTS: list[tuple[str, str, list[str]]] = [
    ("acacia", "minecraft:acacia_log", ["acacia"]),
    ("andesite", "minecraft:andesite", ["andesite"]),
    ("birch", "minecraft:birch_log", ["birch"]),
    ("blackstone", "minecraft:blackstone", ["blackstone"]),
    ("brick", "minecraft:bricks", ["brick"]),
    ("cherry", "minecraft:cherry_log", ["cherry"]),
    ("crimson", "minecraft:crimson_stem", ["crimson"]),
    ("dark_oak", "minecraft:dark_oak_log", ["dark_oak"]),
    ("deepslate", "minecraft:cobbled_deepslate", ["deepslate_brick", "cobbled_deepslate"]),
    ("diorite", "minecraft:diorite", ["diorite"]),
    ("granite", "minecraft:granite", ["granite"]),
    ("jungle", "minecraft:jungle_log", ["jungle"]),
    ("mangrove", "minecraft:mangrove_log", ["mangrove"]),
    ("mud", "minecraft:mud_bricks", ["mud_brick"]),
    ("nether", "minecraft:nether_bricks", ["nether_brick", "red_nether_brick"]),
    ("oak", "minecraft:oak_log", ["oak"]),
    ("prismarine", "minecraft:prismarine", ["prismarine"]),
    ("quartz", "minecraft:quartz_block", ["quartz"]),
    ("red_sandstone", "minecraft:red_sandstone", ["red_sandstone"]),
    ("sandstone", "minecraft:sandstone", ["sandstone"]),
    ("spruce", "minecraft:spruce_log", ["spruce"]),
    ("stone", "minecraft:cobblestone", ["cobblestone", "stone_brick", "mossy_cobblestone", "mossy_stone_brick"]),
    ("warped", "minecraft:warped_stem", ["warped"]),
]

# Take only passive mcwstairs assets, valid 26.4.1 loot tables, and tags from the local jar.
# Recipes and advancements are emitted clean-room in MC 26.4.1 flat-string schema below.
TAKE_PREFIXES = [
    "assets/mcwstairs",
    "data/mcwstairs/loot_table",
    "data/mcwstairs/tags",
    "data/minecraft/tags",
]


def all_block_ids() -> list[str]:
    return [f"{mat}_{fam}" for fam in FAMILIES for mat in MATERIALS]


def build_wood_recipe(mat: str, fam: str) -> dict:
    log, stripped, slab, fence = WOOD_MATERIALS[mat]
    out_id = f"{NS}:{mat}_{fam}"
    if fam == "balcony":
        return {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "group": "mcwstairs_balcony",
            "pattern": ["WWW", "Z Z", "WWW"],
            "key": {"W": "minecraft:stick", "Z": fence},
            "result": {"count": 6, "id": out_id},
        }
    if fam == "railing":
        return {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "group": "mcwstairs_railing",
            "pattern": ["W  ", "WW ", "WWW"],
            "key": {"W": f"{NS}:{mat}_balcony"},
            "result": {"count": 6, "id": out_id},
        }
    if fam == "platform":
        return {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "group": "mcwstairs_platform",
            "pattern": [" ZZ", " WW", "   "],
            "key": {"W": log, "Z": slab},
            "result": {"count": 12, "id": out_id},
        }
    if fam == "bulk_stairs":
        return {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "group": "mcwstairs_bulk_stairs",
            "pattern": ["W  ", "ZW ", "ZZW"],
            "key": {"W": stripped, "Z": log},
            "result": {"count": 6, "id": out_id},
        }
    if fam == "compact_stairs":
        return {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "group": "mcwstairs_compact_stairs",
            "pattern": ["W  ", "WW ", "WWW"],
            "key": {"W": stripped},
            "result": {"count": 6, "id": out_id},
        }
    if fam == "loft_stairs":
        return {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "group": "mcwstairs_loft_stairs",
            "pattern": ["W  ", " W ", "  W"],
            "key": {"W": stripped},
            "result": {"count": 3, "id": out_id},
        }
    if fam == "skyline_stairs":
        return {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "group": "mcwstairs_skyline_stairs",
            "pattern": ["W  ", "ZW "],
            "key": {"W": stripped, "Z": log},
            "result": {"count": 4, "id": out_id},
        }
    if fam == "terrace_stairs":
        return {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "group": "mcwstairs_terrace_stairs",
            "pattern": ["W  ", "ZW ", " ZW"],
            "key": {"W": stripped, "Z": log},
            "result": {"count": 5, "id": out_id},
        }
    raise ValueError(f"Unknown family: {fam}")


def build_stone_recipe(mat: str, fam: str) -> dict:
    return {
        "type": "minecraft:stonecutting",
        "group": "stonecutting",
        "ingredient": STONE_MATERIALS[mat],
        "result": {"count": STONECUT_COUNTS[fam], "id": f"{NS}:{mat}_{fam}"},
    }


def _flatten_upstream_ing(val: object) -> str:
    if isinstance(val, dict) and list(val.keys()) == ["item"]:
        return str(val["item"])
    if isinstance(val, str):
        return val
    raise ValueError(f"Unexpected upstream ingredient format: {val!r}")


def verify_recipe_matches_upstream(zf: zipfile.ZipFile, name: str, recipe: dict) -> None:
    raw = json.loads(zf.read(f"data/{NS}/recipe/{name}.json"))
    assert recipe["type"] == raw["type"], f"{name}: type mismatch"
    assert recipe["result"] == raw["result"], f"{name}: result mismatch {recipe['result']} != {raw['result']}"
    if recipe["type"] == "minecraft:stonecutting":
        assert isinstance(recipe["ingredient"], str) and not recipe["ingredient"].startswith("#")
        assert recipe["ingredient"] == _flatten_upstream_ing(raw["ingredient"]), f"{name}: ingredient mismatch"
    else:
        assert recipe["pattern"] == raw["pattern"], f"{name}: pattern mismatch"
        exp_key = {k: _flatten_upstream_ing(v) for k, v in raw["key"].items()}
        assert recipe["key"] == exp_key, f"{name}: key mismatch {recipe['key']} != {exp_key}"


def update_manifest_take_prefixes() -> None:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    take_line = "take = [" + ", ".join(f'"{p}"' for p in TAKE_PREFIXES) + "]"
    new_text, count = re.subn(r"^take = \[.*\]$", take_line, text, flags=re.MULTILINE)
    if count != 1:
        raise RuntimeError(f"Expected 1 `take = [...]` line in {manifest}, found {count}")
    manifest.write_text(new_text, encoding="utf-8")


def clean_generated_dirs() -> None:
    for sub in (
        MOD_DIR / "assets" / NS / "items",
        MOD_DIR / "data" / NS / "horizon" / "creative_tab",
        MOD_DIR / "data" / NS / "recipe",
        MOD_DIR / "data" / NS / "advancement",
    ):
        if sub.exists():
            shutil.rmtree(sub)


def main() -> None:
    if not JAR_PATH.exists():
        raise FileNotFoundError(f"Source jar not found: {JAR_PATH}")

    # 1. Pin exact take prefixes first, then verify [[jar]] via use-jar (idempotent).
    update_manifest_take_prefixes()
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)

    # 2. Emit clean-room Horizon 26.4.1 item model definitions (not present in the 1.21.1 jar).
    clean_generated_dirs()
    ids = all_block_ids()
    for item_id in ids:
        cc.write_item_definition(MOD_DIR, NS, item_id, f"{NS}:item/{item_id}")

    # 3. Emit clean-room creative tab matching TabInit order.
    tab_path = MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json"
    cc.write_json(
        tab_path,
        {
            "title": f"itemGroup.{NS}",
            "icon": f"{NS}:oak_terrace_stairs",
            "items": [f"{NS}:{item_id}" for item_id in ids],
        },
    )

    # 4. Emit clean-room MC 26.4.1 flat-string recipes & verify 1:1 parity against upstream jar.
    shaped_count = 0
    stonecut_count = 0
    with zipfile.ZipFile(JAR_PATH) as zf:
        for fam in FAMILIES:
            for mat in MATERIALS:
                rec_name = f"{mat}_{fam}"
                if mat in WOOD_MATERIALS:
                    recipe = build_wood_recipe(mat, fam)
                    shaped_count += 1
                else:
                    recipe = build_stone_recipe(mat, fam)
                    stonecut_count += 1
                verify_recipe_matches_upstream(zf, rec_name, recipe)
                cc.write_json(MOD_DIR / "data" / NS / "recipe" / f"{rec_name}.json", recipe)

    # 5. Emit clean-room MC 26.4.1 recipe-unlock advancements (fixing cobbled_deepslate typo).
    unlocked: list[str] = []
    for adv_name, trigger_item, mats in ADVANCEMENTS:
        recipes = [f"{NS}:{mat}_{fam}" for mat in mats for fam in FAMILIES]
        unlocked.extend(recipes)
        adv = {
            "parent": "minecraft:recipes/root",
            "rewards": {"recipes": recipes},
            "criteria": {
                "has_planks": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": trigger_item}]},
                }
            },
            "requirements": [["has_planks"]],
        }
        cc.write_json(MOD_DIR / "data" / NS / "advancement" / "recipes" / f"{adv_name}.json", adv)

    expected_recipes = {f"{NS}:{item_id}" for item_id in ids}
    assert len(unlocked) == len(set(unlocked)), "Duplicate recipe unlock in advancements"
    assert set(unlocked) == expected_recipes, (
        f"Advancement coverage mismatch: missing={expected_recipes - set(unlocked)} "
        f"extra={set(unlocked) - expected_recipes}"
    )

    print(
        f"[ARR_USE_JAR] wired [[jar]] take={len(TAKE_PREFIXES)} prefixes; "
        f"wrote {len(ids)} item defs + 1 creative tab + "
        f"{shaped_count + stonecut_count} MC 26.4.1 recipes ({shaped_count} shaped, {stonecut_count} stonecut) + "
        f"{len(ADVANCEMENTS)} advancements (224/224 unlocked)"
    )


if __name__ == "__main__":
    main()
