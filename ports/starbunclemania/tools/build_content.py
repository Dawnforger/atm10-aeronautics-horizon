#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data/ declarations for Starbunclemania.

Asset policy: ARR_USE_JAR
- NEVER extracts upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar --take assets/starbunclemania`
  so upstream bytes stay outside the repo and .hmod.
- Emits clean-room Horizon 26.4.1 block/item declarations, loot tables, pickaxe tag,
  and fluid sourcelink / standalone crafting recipes under `starbunclemania` (+ `minecraft` tag).
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/starbunclemania-1.21.1-1.5.9.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "starbunclemania"

# All 9 blocks with real vanilla block IDs for "sounds" (never sound-group names).
BLOCKS = [
    ("fluid_jar", "minecraft:glass", 0.6, 1.0, "minecraft:glass", False, True),
    ("fluid_sourcelink", "minecraft:gold_block", 2.0, 6.0, "minecraft:gold_block", False, True),
    ("source_condenser", "minecraft:amethyst_block", 2.0, 6.0, "minecraft:amethyst_block", False, True),
    ("mixer_wixie_cauldron", "minecraft:cauldron", 2.0, 6.0, "minecraft:iron_block", False, True),
    ("smelting_wixie_cauldron", "minecraft:furnace", 3.5, 3.5, "minecraft:stone", False, True),
    ("stonecutting_wixie_cauldron", "minecraft:stonecutter", 3.5, 3.5, "minecraft:stone", False, True),
    ("cooking_pot_wixie_cauldron", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", False, True),
    ("cutting_wixie_cauldron", "minecraft:oak_planks", 2.0, 2.0, "minecraft:oak_planks", False, True),
    ("crucible_wixie_cauldron", "minecraft:cauldron", 2.0, 6.0, "minecraft:iron_block", False, True),
]

# Standalone loot drop target (avoid dangling refs to absent optional mods like FD/Eidolon)
BLOCK_DROPS = {
    "fluid_jar": "starbunclemania:fluid_jar",
    "fluid_sourcelink": "starbunclemania:fluid_sourcelink",
    "source_condenser": "starbunclemania:source_condenser",
    "mixer_wixie_cauldron": "starbunclemania:fluid_jar",
    "smelting_wixie_cauldron": "minecraft:furnace",
    "stonecutting_wixie_cauldron": "minecraft:stonecutter",
    "cooking_pot_wixie_cauldron": "starbunclemania:cooking_pot_wixie_cauldron",
    "cutting_wixie_cauldron": "starbunclemania:cutting_wixie_cauldron",
    "crucible_wixie_cauldron": "starbunclemania:crucible_wixie_cauldron",
}

# All 23 standalone items (blocks already generate block items via "item": true)
ITEMS = [
    ("direction_scroll", "minecraft:paper", 1),
    ("fluid_scroll_allow", "minecraft:paper", 1),
    ("fluid_scroll_deny", "minecraft:paper", 1),
    ("star_bucket", "minecraft:bucket", 16),
    ("star_battery", "minecraft:copper_ingot", 16),
    ("star_balloon", "minecraft:white_wool", 16),
    ("star_bin", "minecraft:iron_ingot", 16),
    ("star_miner", "minecraft:iron_helmet", 16),
    ("star_build", "minecraft:dispenser", 16),
    ("robin_mask", "minecraft:green_wool", 16),
    ("wyrm_degree", "minecraft:black_wool", 16),
    ("star_saddle", "minecraft:saddle", 1),
    ("star_sword", "minecraft:iron_sword", 1),
    ("star_wand", "minecraft:stick", 1),
    ("glyph_pickup_fluid", "minecraft:paper", 64),
    ("glyph_place_fluid", "minecraft:paper", 64),
    ("star_hat", "minecraft:leather_helmet", 1),
    ("chef_hat", "minecraft:white_wool", 1),
    ("alak_hat", "minecraft:sandstone", 1),
    ("drygmy_horns", "minecraft:brown_wool", 1),
    ("sea_bunny", "minecraft:white_wool", 1),
    ("starby_ears", "minecraft:light_blue_wool", 1),
    ("whirli_prop", "minecraft:green_wool", 1),
]

# Standalone crafting recipes using vanilla + starbunclemania items (no dangling parent-mod refs)
CRAFTING_RECIPES = {
    "fluid_jar": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" I ", "GWG", "CCC"],
        "key": {
            "I": "minecraft:gold_ingot",
            "G": "minecraft:glass",
            "W": "minecraft:water_bucket",
            "C": "minecraft:oak_log",
        },
        "result": {"id": "starbunclemania:fluid_jar", "count": 1},
    },
    "fluid_sourcelink": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" S ", "GBG", " S "],
        "key": {
            "S": "minecraft:amethyst_shard",
            "G": "minecraft:gold_ingot",
            "B": "minecraft:bucket",
        },
        "result": {"id": "starbunclemania:fluid_sourcelink", "count": 1},
    },
    "source_condenser": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["starbunclemania:fluid_jar", "minecraft:amethyst_block"],
        "result": {"id": "starbunclemania:source_condenser", "count": 1},
    },
    "direction_scroll": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:compass"],
        "result": {"id": "starbunclemania:direction_scroll", "count": 1},
    },
    "fluid_scroll_allow": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:water_bucket"],
        "result": {"id": "starbunclemania:fluid_scroll_allow", "count": 1},
    },
    "fluid_scroll_deny": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:water_bucket", "minecraft:cobblestone"],
        "result": {"id": "starbunclemania:fluid_scroll_deny", "count": 1},
    },
    "clear_fluid_allow": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["starbunclemania:fluid_scroll_allow"],
        "result": {"id": "starbunclemania:fluid_scroll_allow", "count": 1},
    },
    "clear_fluid_deny": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["starbunclemania:fluid_scroll_deny"],
        "result": {"id": "starbunclemania:fluid_scroll_deny", "count": 1},
    },
    "star_battery": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" N ", "CRC", "CRC"],
        "key": {
            "N": "minecraft:gold_nugget",
            "C": "minecraft:copper_ingot",
            "R": "minecraft:redstone",
        },
        "result": {"id": "starbunclemania:star_battery", "count": 1},
    },
    "star_bin": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" N ", "I I", "NIN"],
        "key": {"I": "minecraft:iron_ingot", "N": "minecraft:iron_nugget"},
        "result": {"id": "starbunclemania:star_bin", "count": 1},
    },
    "star_build": {
        "type": "minecraft:crafting_shaped",
        "pattern": ["GGG", "GDG"],
        "key": {"G": "minecraft:gold_nugget", "D": "minecraft:dispenser"},
        "result": {"id": "starbunclemania:star_build", "count": 1},
    },
    "star_miner": {
        "type": "minecraft:crafting_shaped",
        "pattern": ["III", "ILI", "GGG"],
        "key": {
            "I": "minecraft:iron_ingot",
            "L": "minecraft:leather_helmet",
            "G": "minecraft:gold_nugget",
        },
        "result": {"id": "starbunclemania:star_miner", "count": 1},
    },
    "star_bucket": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" G ", "GJG", " G "],
        "key": {"G": "minecraft:gold_nugget", "J": "starbunclemania:fluid_jar"},
        "result": {"id": "starbunclemania:star_bucket", "count": 1},
    },
    "wyrm_degree": {
        "type": "minecraft:crafting_shaped",
        "pattern": ["CCC", " W "],
        "key": {"C": "minecraft:black_carpet", "W": "minecraft:black_wool"},
        "result": {"id": "starbunclemania:wyrm_degree", "count": 1},
    },
    "chef_hat": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" W ", "WHW", " W "],
        "key": {"W": "minecraft:white_wool", "H": "starbunclemania:star_hat"},
        "result": {"id": "starbunclemania:chef_hat", "count": 1},
    },
    "star_hat": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" S ", "SWS", " S "],
        "key": {"S": "minecraft:string", "W": "minecraft:black_wool"},
        "result": {"id": "starbunclemania:star_hat", "count": 1},
    },
}

# Fluid sourcelink recipes matching upstream data/starbunclemania/recipe/fluid/*.json
FLUID_RECIPES = {
    "lava_to_source": ("minecraft:lava", 1.6),
    "milk_to_source": ("minecraft:milk", 0.05),
    "source_reverse": ("starbunclemania:source_fluid", 0.9),
}


def ensure_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" in manifest:
        print("[ARR] [[jar]] already declared in horizon-mod.toml")
        return
    if not JAR_PATH.exists():
        print(f"[ARR] WARN: source jar missing at {JAR_PATH}; skipping use-jar")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[f"assets/{NS}"])
    print(f"[ARR] Wired [[jar]] via use-jar --take assets/{NS}")


def build_data() -> None:
    data_root = MOD_DIR / "data"
    if data_root.exists():
        shutil.rmtree(data_root)
    # Never create mod/assets/ for ARR_USE_JAR
    assets_root = MOD_DIR / "assets"
    if assets_root.exists():
        shutil.rmtree(assets_root)

    # Blocks
    for bid, template, hardness, resistance, sounds, occludes, item in BLOCKS:
        cc.write_json(
            data_root / NS / "horizon" / "block" / f"{bid}.json",
            {
                "template": template,
                "item": item,
                "properties": {
                    "hardness": hardness,
                    "explosion_resistance": resistance,
                    "sounds": sounds,
                    "requires_tool": False,
                    "occludes": occludes,
                },
            },
        )
        drop_id = BLOCK_DROPS[bid]
        cc.write_json(
            data_root / NS / "loot_table" / "blocks" / f"{bid}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "bonus_rolls": 0.0,
                        "entries": [{"type": "minecraft:item", "name": drop_id}],
                        "conditions": [{"condition": "minecraft:survives_explosion"}],
                    }
                ],
            },
        )

    # Standalone items
    for iid, template, max_stack in ITEMS:
        cc.write_json(
            data_root / NS / "horizon" / "item" / f"{iid}.json",
            {
                "template": template,
                "max_stack_size": max_stack,
            },
        )

    # Recipes (vanilla crafting + fluid_sourcelink)
    for rname, recipe in CRAFTING_RECIPES.items():
        cc.write_json(data_root / NS / "recipe" / f"{rname}.json", recipe)
    for rname, (fluid, ratio) in FLUID_RECIPES.items():
        cc.write_json(
            data_root / NS / "recipe" / "fluid" / f"{rname}.json",
            {
                "type": "starbunclemania:fluid_sourcelink",
                "fluid": fluid,
                "mb_to_source_ratio": ratio,
            },
        )

    # Pickaxe mineable tag (matching upstream data/minecraft/tags/block/mineable/pickaxe.json)
    cc.write_json(
        data_root / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {
            "replace": False,
            "values": [
                "starbunclemania:source_condenser",
                "starbunclemania:fluid_sourcelink",
                "starbunclemania:fluid_jar",
            ],
        },
    )

    print(
        f"[ARR] Built clean-room data: {len(BLOCKS)} blocks, {len(ITEMS)} items, "
        f"{len(CRAFTING_RECIPES)} crafting + {len(FLUID_RECIPES)} fluid_sourcelink recipes"
    )


def main() -> None:
    ensure_use_jar()
    build_data()


if __name__ == "__main__":
    main()
