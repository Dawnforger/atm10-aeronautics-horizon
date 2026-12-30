#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations for Pipez (`pipez`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar --take assets/pipez`
  (client-only external layer; headless servers never require the jar).
- Writes clean-room Horizon block/item/creative_tab JSON declarations, clean-room 26.4.1
  shaped recipes (vanilla item IDs, no missing #c: tags), loot tables, tags, and 26.4.1
  item model definition pointers.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/pipez-neoforge-1.21.1-1.2.31.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "pipez"

PIPE_BLOCKS = [
    "item_pipe",
    "fluid_pipe",
    "energy_pipe",
    "gas_pipe",
    "universal_pipe",
]

UPGRADE_ITEMS = [
    "basic_upgrade",
    "improved_upgrade",
    "advanced_upgrade",
    "ultimate_upgrade",
    "infinity_upgrade",
]

TOOL_ITEMS = [
    "wrench",
    "filter_destination_tool",
]

STANDALONE_ITEMS = UPGRADE_ITEMS + TOOL_ITEMS
ALL_ITEMS = PIPE_BLOCKS + STANDALONE_ITEMS

BOOL_PROPS = {
    name: {"type": "boolean"}
    for name in ("down", "up", "north", "south", "east", "west", "has_data", "waterlogged")
}


def write_blocks() -> None:
    for block in PIPE_BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{block}.json",
            {
                "template": "minecraft:stone",
                "item": True,
                "state_properties": BOOL_PROPS,
                "properties": {
                    "hardness": 0.5,
                    "explosion_resistance": 0.5,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": False,
                    "occludes": False,
                },
                # 5/16..11/16 core box matching PipeBlock geometry
                "shapes": {
                    "default": [[0.3125, 0.3125, 0.3125, 0.6875, 0.6875, 0.6875]]
                },
            },
        )


def write_items() -> None:
    for item in UPGRADE_ITEMS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{item}.json",
            {"template": "minecraft:paper", "max_stack_size": 64},
        )
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "item" / "wrench.json",
        {"template": "minecraft:paper", "max_stack_size": 1},
    )
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "item" / "filter_destination_tool.json",
        {"template": "minecraft:paper", "max_stack_size": 1},
    )


def write_model_overrides() -> None:
    """Clean-room model JSONs fixing un-namespaced parents in the upstream jar.

    The upstream pipez jar uses bare `"parent": "block/block"` and `"parent": "item/generated"`
    instead of `"minecraft:block/block"` and `"minecraft:item/generated"`. Providing clean-room
    formatted equivalents with explicit `minecraft:` namespaces ensures Horizon 26.4.1 and
    strict asset validators resolve the entire model chain cleanly while keeping ARR_USE_JAR
    byte-identical leak count at 0.
    """
    common_display = {
        "thirdperson_righthand": {"translation": [0, 1.5, 0], "scale": [0.5, 0.5, 0.5]},
        "thirdperson_lefthand": {"translation": [0, 1.5, 0], "scale": [0.5, 0.5, 0.5]},
        "firstperson_righthand": {"scale": [0.75, 0.75, 0.75]},
        "firstperson_lefthand": {"scale": [0.75, 0.75, 0.75]},
        "ground": {"translation": [0, 3, 0], "scale": [0.5, 0.5, 0.5]},
        "gui": {"rotation": [30, -135, 0], "scale": [1.4, 1.4, 1.4]},
        "head": {"scale": [2.5, 2.5, 2.5]},
        "fixed": {"scale": [1.4, 1.4, 1.4]},
    }
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "pipe_core.json",
        {
            "parent": "minecraft:block/block",
            "elements": [
                {
                    "from": [5, 5, 5],
                    "to": [11, 11, 11],
                    "shade": False,
                    "faces": {
                        face: {"uv": [10, 0, 16, 6], "texture": "#0"}
                        for face in ("north", "east", "south", "west", "up", "down")
                    },
                }
            ],
            "display": common_display,
        },
    )
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "pipe_part.json",
        {
            "parent": "minecraft:block/block",
            "elements": [
                {
                    "from": [5, 5, 0],
                    "to": [11, 11, 5],
                    "shade": False,
                    "faces": {
                        "north": {"uv": [10, 0, 16, 6], "texture": "#0"},
                        "east": {"uv": [0, 0, 5, 6], "texture": "#0"},
                        "south": {"uv": [10, 0, 16, 6], "texture": "#0"},
                        "west": {"uv": [0, 0, 5, 6], "texture": "#0"},
                        "up": {"uv": [0, 0, 5, 6], "rotation": 90, "texture": "#0"},
                        "down": {"uv": [0, 0, 5, 6], "rotation": 90, "texture": "#0"},
                    },
                }
            ],
        },
    )
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "pipe_extract.json",
        {
            "parent": "minecraft:block/block",
            "elements": [
                {
                    "from": [4, 4, 0],
                    "to": [12, 12, 1],
                    "shade": False,
                    "faces": {
                        "north": {"uv": [8, 6, 16, 14], "texture": "#0"},
                        "east": {"uv": [0, 6, 1, 14], "texture": "#0"},
                        "south": {"uv": [8, 6, 16, 14], "texture": "#0"},
                        "west": {"uv": [0, 6, 1, 14], "texture": "#0"},
                        "up": {"uv": [0, 6, 1, 14], "rotation": 90, "texture": "#0"},
                        "down": {"uv": [0, 6, 1, 14], "rotation": 90, "texture": "#0"},
                    },
                }
            ],
        },
    )
    for item in UPGRADE_ITEMS + ["filter_destination_tool"]:
        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{item}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{item}"},
            },
        )


def write_item_definitions() -> None:
    # Clean-room Horizon 26.4.1 item model definition wrappers pointing at the [[jar]] asset layer.
    for item in ALL_ITEMS:
        cc.write_item_definition(MOD_DIR, NS, item, f"{NS}:item/{item}")


def write_creative_tab() -> None:
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "icon": f"{NS}:item_pipe",
            "title": "Pipez",
            "items": [f"{NS}:{item}" for item in ALL_ITEMS],
        },
    )


def write_loot_tables() -> None:
    # MC 26.4.1 loot table schema uses singular `"condition": {"type": "..."}` on the pool.
    for block in PIPE_BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{block}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{block}"}],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{block}",
            },
        )


def write_recipes() -> None:
    # Clean-room 26.4.1 shaped crafting recipes using vanilla minecraft: item IDs.
    # Note: gas_pipe recipe requires mekanism:alloy_infused (omitted to avoid broken refs).
    # Note: pipez:copy_components & pipez:clear_components require custom serializers (gap).
    recipes = {
        "item_pipe": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["III", "DRD", "III"],
            "key": {
                "I": "minecraft:iron_ingot",
                "D": "minecraft:dropper",
                "R": "minecraft:redstone",
            },
            "result": {"id": f"{NS}:item_pipe", "count": 16},
        },
        "fluid_pipe": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["III", "BRB", "III"],
            "key": {
                "I": "minecraft:iron_ingot",
                "B": "minecraft:bucket",
                "R": "minecraft:redstone",
            },
            "result": {"id": f"{NS}:fluid_pipe", "count": 16},
        },
        "energy_pipe": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["III", "BRB", "III"],
            "key": {
                "I": "minecraft:iron_ingot",
                "B": "minecraft:redstone_block",
                "R": "minecraft:redstone",
            },
            "result": {"id": f"{NS}:energy_pipe", "count": 16},
        },
        "universal_pipe": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["IEF", "MRM", "IEF"],
            "key": {
                "I": f"{NS}:item_pipe",
                "E": f"{NS}:energy_pipe",
                "F": f"{NS}:fluid_pipe",
                "R": "minecraft:redstone_block",
                "M": "minecraft:iron_ingot",
            },
            "result": {"id": f"{NS}:universal_pipe", "count": 6},
        },
        "basic_upgrade": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["INI", "NRN", "INI"],
            "key": {
                "I": "minecraft:iron_ingot",
                "N": "minecraft:iron_nugget",
                "R": "minecraft:redstone",
            },
            "result": {"id": f"{NS}:basic_upgrade", "count": 1},
        },
        "improved_upgrade": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["GRG", "RUR", "GRG"],
            "key": {
                "G": "minecraft:gold_ingot",
                "R": "minecraft:redstone",
                "U": f"{NS}:basic_upgrade",
            },
            "result": {"id": f"{NS}:improved_upgrade", "count": 1},
        },
        "advanced_upgrade": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["DRD", "RUR", "DRD"],
            "key": {
                "D": "minecraft:diamond",
                "R": "minecraft:redstone_block",
                "U": f"{NS}:improved_upgrade",
            },
            "result": {"id": f"{NS}:advanced_upgrade", "count": 1},
        },
        "ultimate_upgrade": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["NRN", "RUR", "NRN"],
            "key": {
                "N": "minecraft:netherite_ingot",
                "R": "minecraft:redstone_block",
                "U": f"{NS}:advanced_upgrade",
            },
            "result": {"id": f"{NS}:ultimate_upgrade", "count": 1},
        },
        "wrench": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" F ", " SF", "S  "],
            "key": {
                "F": "minecraft:flint",
                "S": "minecraft:stick",
            },
            "result": {"id": f"{NS}:wrench", "count": 1},
        },
        "filter_destination_tool": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["III", "RGR", "IBI"],
            "key": {
                "I": "minecraft:iron_ingot",
                "R": "minecraft:redstone",
                "G": "minecraft:glass_pane",
                "B": "#minecraft:buttons",
            },
            "result": {"id": f"{NS}:filter_destination_tool", "count": 1},
        },
    }
    for name, body in recipes.items():
        cc.write_json(MOD_DIR / "data" / NS / "recipe" / f"{name}.json", body)


def write_tags() -> None:
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "upgrades.json",
        {"replace": False, "values": [f"{NS}:{u}" for u in UPGRADE_ITEMS]},
    )
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": [f"{NS}:{b}" for b in PIPE_BLOCKS]},
    )
    cc.write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "tools" / "wrench.json",
        {"replace": False, "values": [f"{NS}:wrench"]},
    )
    cc.write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "wrenches.json",
        {"replace": False, "values": ["#c:tools/wrench"]},
    )
    cc.write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "tools.json",
        {"replace": False, "values": ["#c:tools/wrench"]},
    )


def ensure_use_jar() -> None:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text and 'take = ["assets/pipez"]' in text:
        print("[ARR_USE_JAR] [[jar]] layer already wired in horizon-mod.toml")
        return
    if not JAR_PATH.exists():
        print(f"[ARR_USE_JAR] Warning: jar not found at {JAR_PATH}")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/pipez"])
    print("[ARR_USE_JAR] Wired [[jar]] client-only asset layer: take=['assets/pipez']")


def main() -> None:
    for d in (MOD_DIR / "data", MOD_DIR / "assets"):
        if d.exists():
            shutil.rmtree(d)
    write_blocks()
    write_items()
    write_model_overrides()
    write_item_definitions()
    write_creative_tab()
    write_loot_tables()
    write_recipes()
    write_tags()
    ensure_use_jar()
    print(
        f"[ARR_USE_JAR] Generated clean-room data: "
        f"{len(PIPE_BLOCKS)} blocks, {len(STANDALONE_ITEMS)} items, "
        f"10 shaped recipes, 5 loot tables, 5 tags, {len(ALL_ITEMS)} item defs, "
        f"{3 + len(UPGRADE_ITEMS) + 1} clean-room model parent overrides."
    )


if __name__ == "__main__":
    main()
