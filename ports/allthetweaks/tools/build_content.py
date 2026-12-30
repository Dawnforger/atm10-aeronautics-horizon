#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and wire ARR assets via `use-jar`.

Asset policy: ARR_USE_JAR
  - NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
  - Emits clean-room Horizon 26.4.1 declarations (blocks, items, creative tab, recipes,
    loot tables, tags, recipe advancements, and minimal item model definition JSONs).
  - Wires the player's local jar as a client-only external `[[jar]]` layer via
    `content_converter.stage_use_jar()` for assets/allthetweaks/{blockstates,models,textures,lang}.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/allthetweaks-1.21.1-2.12.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "ARR_USE_JAR"
MOD_ID = "allthetweaks"

# Client-only prefixes from the player's local jar (no data/ prefixes, so servers and
# headless runs never need to fetch the jar).
USE_JAR_TAKE_PREFIXES = [
    "assets/allthetweaks/blockstates",
    "assets/allthetweaks/models",
    "assets/allthetweaks/textures/block",
    "assets/allthetweaks/textures/item",
    "assets/allthetweaks/lang",
]

# Exact block definitions verified against TweakBlocks.class in allthetweaks-1.21.1-2.12.1.jar.
# `sounds` uses real Minecraft block IDs (never sound-group names like "minecraft:iron_block").
# `facing` state property is declared on `mini_nether` because upstream's blockstate file
# defines facing=north|east|south|west variants (whereas mini_end/mini_exit only define "").
BLOCKS: dict[str, dict] = {
    "ender_pearl_block": {
        "template": "minecraft:glass",
        "hardness": 0.85,
        "explosion_resistance": 1.0,
        "sounds": "minecraft:glass",
        "occludes": True,
        "facing": False,
    },
    "nether_star_block": {
        "template": "minecraft:glass",
        "hardness": 0.85,
        "explosion_resistance": 1.0,
        "sounds": "minecraft:glass",
        "occludes": True,
        "facing": False,
    },
    "atm_star_block": {
        "template": "minecraft:iron_block",
        "hardness": 0.85,
        "explosion_resistance": 1.0,
        "sounds": "minecraft:iron_block",
        "occludes": True,
        "facing": False,
    },
    "greg_star_block": {
        "template": "minecraft:iron_block",
        "hardness": 0.85,
        "explosion_resistance": 1.0,
        "sounds": "minecraft:iron_block",
        "occludes": True,
        "facing": False,
    },
    "mini_end": {
        "template": "minecraft:stone",
        "hardness": 0.75,
        "explosion_resistance": 0.75,
        "sounds": "minecraft:stone",
        "occludes": False,
        "facing": False,
    },
    "mini_exit": {
        "template": "minecraft:stone",
        "hardness": 0.75,
        "explosion_resistance": 0.75,
        "sounds": "minecraft:stone",
        "occludes": False,
        "facing": False,
    },
    "mini_nether": {
        "template": "minecraft:netherrack",
        "hardness": 0.75,
        "explosion_resistance": 0.75,
        "sounds": "minecraft:netherrack",
        "occludes": False,
        "facing": True,
    },
    "trophy_atm": {
        "template": "minecraft:netherrack",
        "hardness": 0.75,
        "explosion_resistance": 0.75,
        "sounds": "minecraft:netherrack",
        "occludes": False,
        "facing": False,
    },
}

# Exact standalone item definitions verified against TweakBlocks.class:
# Shiny items return isFoil() == true -> minecraft:enchantment_glint_override: true.
ITEMS: dict[str, dict] = {
    "atm_star": {"shiny": True},
    "greg_star": {"shiny": True},
    "atm_star_shard": {"shiny": True},
    "allthecatalystium": {"shiny": True},
    "dimensional_seed": {"shiny": False},
    "dragon_soul": {"shiny": False},
    "improbable_probability_device": {"shiny": False},
    "nexium_emitter": {"shiny": False},
    "oblivion_shard": {"shiny": False},
    "patrick_star": {"shiny": False},
    "philosophers_fuel": {"shiny": False},
    "pulsating_black_hole": {"shiny": False},
    "withers_compass": {"shiny": False},
}

# Creative tab ordering: block items followed by standalone items.
CREATIVE_ITEMS: list[str] = [f"{MOD_ID}:{b}" for b in BLOCKS] + [f"{MOD_ID}:{i}" for i in ITEMS]

# Storage block compression/decompression recipe definitions.
STORAGE_RECIPES = [
    ("atm_star_block", "#allthetweaks:atm_star", "a", f"{MOD_ID}:atm_star_block", "atm_star_from_atmstar_block", "#c:storage_blocks/atm_star", f"{MOD_ID}:atm_star"),
    ("ender_pearl_block", "minecraft:ender_pearl", "p", f"{MOD_ID}:ender_pearl_block", "ender_pearl_from_ender_pearl_block", "#c:storage_blocks/ender_pearl", "minecraft:ender_pearl"),
    ("greg_star_block", "#allthetweaks:greg_star", "a", f"{MOD_ID}:greg_star_block", "greg_star_from_gregstar_block", "#c:storage_blocks/greg_star", f"{MOD_ID}:greg_star"),
    ("nether_star_block", "minecraft:nether_star", "s", f"{MOD_ID}:nether_star_block", "nether_star_from_nether_star_block", "#c:storage_blocks/nether_star", "minecraft:nether_star"),
]


def clean_generated_dirs() -> None:
    for rel in ("data", "assets"):
        target = MOD_DIR / rel
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def write_blocks() -> int:
    for block_id, spec in BLOCKS.items():
        data: dict = {
            "template": spec["template"],
            "item": True,
            "properties": {
                "hardness": spec["hardness"],
                "explosion_resistance": spec["explosion_resistance"],
                "sounds": spec["sounds"],
                "requires_tool": False,
                "occludes": spec["occludes"],
            },
        }
        if spec["facing"]:
            data["state_properties"] = {
                "facing": {
                    "type": "enum",
                    "values": ["north", "south", "east", "west"],
                }
            }
            data["default_state"] = {"facing": "north"}
        cc.write_json(MOD_DIR / "data" / MOD_ID / "horizon" / "block" / f"{block_id}.json", data)
    return len(BLOCKS)


def write_items() -> int:
    for item_id, spec in ITEMS.items():
        data: dict = {"template": "minecraft:nether_star" if spec["shiny"] else "minecraft:paper"}
        if spec["shiny"]:
            data["components"] = {"minecraft:enchantment_glint_override": True}
        cc.write_json(MOD_DIR / "data" / MOD_ID / "horizon" / "item" / f"{item_id}.json", data)
    return len(ITEMS)


def write_item_definitions() -> int:
    # Minimal Horizon 26.4.1 item model definition JSONs pointing to model ids provided
    # externally by the player's local jar via [[jar]] (contains no upstream asset bytes).
    all_ids = list(BLOCKS.keys()) + list(ITEMS.keys())
    for item_id in all_ids:
        cc.write_item_definition(MOD_DIR, MOD_ID, item_id, f"{MOD_ID}:item/{item_id}")
    return len(all_ids)


def write_creative_tab() -> None:
    cc.write_json(
        MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / "creative_tab.json",
        {
            "title": "AllTheTweaks",
            "icon": f"{MOD_ID}:atm_star",
            "items": CREATIVE_ITEMS,
        },
    )


def write_loot_tables() -> int:
    for block_id in BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "loot_table" / "blocks" / f"{block_id}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": f"{MOD_ID}:{block_id}"}],
                    }
                ],
                "random_sequence": f"{MOD_ID}:blocks/{block_id}",
            },
        )
    return len(BLOCKS)


def write_recipes_and_advancements() -> int:
    count = 0
    for pack_id, item_tag, sym, block_full, unpack_id, block_tag, item_full in STORAGE_RECIPES:
        # 3x3 compression recipe (Horizon 26.4.1 string ingredient syntax)
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "recipe" / f"{pack_id}.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "group": MOD_ID,
                "key": {sym: item_tag},
                "pattern": [sym * 3, sym * 3, sym * 3],
                "result": {"count": 1, "id": block_full},
            },
        )
        # 1 -> 9 decompression recipe
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "recipe" / f"{unpack_id}.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [block_tag],
                "result": {"count": 9, "id": item_full},
            },
        )
        # Recipe unlock advancements
        for adv_id, trigger_tag in ((pack_id, item_tag), (unpack_id, block_tag)):
            cc.write_json(
                MOD_DIR / "data" / MOD_ID / "advancement" / "recipes" / "misc" / f"{adv_id}.json",
                {
                    "parent": "minecraft:recipes/root",
                    "criteria": {
                        "has_ingredient": {
                            "conditions": {"items": [{"items": trigger_tag}]},
                            "trigger": "minecraft:inventory_changed",
                        },
                        "has_the_recipe": {
                            "conditions": {"recipes": [f"{MOD_ID}:{adv_id}"]},
                            "trigger": "minecraft:recipe_unlocked",
                        },
                    },
                    "requirements": [["has_the_recipe", "has_ingredient"]],
                    "rewards": {"recipes": [f"{MOD_ID}:{adv_id}"]},
                },
            )
        count += 2
    return count


def write_tags() -> int:
    tags = {
        f"data/{MOD_ID}/tags/item/atm_star.json": [f"{MOD_ID}:atm_star"],
        f"data/{MOD_ID}/tags/item/greg_star.json": [f"{MOD_ID}:greg_star"],
        "data/c/tags/block/storage_blocks/atm_star.json": [f"{MOD_ID}:atm_star_block"],
        "data/c/tags/block/storage_blocks/ender_pearl.json": [f"{MOD_ID}:ender_pearl_block"],
        "data/c/tags/block/storage_blocks/greg_star.json": [f"{MOD_ID}:greg_star_block"],
        "data/c/tags/block/storage_blocks/nether_star.json": [f"{MOD_ID}:nether_star_block"],
        "data/c/tags/item/storage_blocks/atm_star.json": [f"{MOD_ID}:atm_star_block"],
        "data/c/tags/item/storage_blocks/ender_pearl.json": [f"{MOD_ID}:ender_pearl_block"],
        "data/c/tags/item/storage_blocks/greg_star.json": [f"{MOD_ID}:greg_star_block"],
        "data/c/tags/item/storage_blocks/nether_star.json": [f"{MOD_ID}:nether_star_block"],
        "data/c/tags/item/storage_blocks.json": [
            f"{MOD_ID}:ender_pearl_block",
            f"{MOD_ID}:nether_star_block",
            f"{MOD_ID}:atm_star_block",
            f"{MOD_ID}:greg_star_block",
        ],
    }
    for rel, values in tags.items():
        cc.write_json(MOD_DIR / rel, {"values": values})
    return len(tags)


# Block-atlas sources: the jar's custom block textures (atlas entries are clean-room;
# the PNGs themselves stay in the player's jar layer).
ATLAS_BLOCK_TEXTURES = [
    "atm_star_block",
    "ender_pearl_block",
    "greg_star_block",
    "nether_star_block",
    "trophy_atm",
]


def write_block_atlas() -> int:
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "single", "resource": f"{MOD_ID}:block/{t}"}
                for t in ATLAS_BLOCK_TEXTURES
            ]
        },
    )
    return len(ATLAS_BLOCK_TEXTURES)


def main() -> None:
    clean_generated_dirs()
    write_block_atlas()
    n_blocks = write_blocks()
    n_items = write_items()
    n_item_defs = write_item_definitions()
    write_creative_tab()
    n_loot = write_loot_tables()
    n_recipes = write_recipes_and_advancements()
    n_tags = write_tags()

    # Wire client-only assets from player's local jar via [[jar]] (idempotent).
    if JAR_PATH.is_file():
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=USE_JAR_TAKE_PREFIXES)
        jar_status = f"staged use-jar ({len(USE_JAR_TAKE_PREFIXES)} client asset prefixes)"
    else:
        jar_status = f"skipped use-jar (missing {JAR_PATH})"

    print(
        f"[{ASSET_POLICY}] blocks={n_blocks} items={n_items} item_defs={n_item_defs} "
        f"loot={n_loot} recipes={n_recipes} tags={n_tags} | {jar_status}"
    )


if __name__ == "__main__":
    main()
