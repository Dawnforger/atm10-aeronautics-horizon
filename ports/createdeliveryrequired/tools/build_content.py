#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations, data, and [[jar]] layer for
Create Aeronautics: Delivery Required (`createdeliveryrequired`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Declares blocks, items, self-drop loot tables, and vanilla-adapted recipes cleanly in mod/data/.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar --take assets/createdeliveryrequired`
  as a passive client-only external layer.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/createdeliveryrequired-1.0.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MANIFEST = MOD_DIR / "horizon-mod.toml"
NS = "createdeliveryrequired"

HORIZON_FACING_PROPS = {
    "facing": {
        "type": "enum",
        "values": ["north", "east", "south", "west"],
    }
}

BLOCKS = {
    "contractor": {
        "template": "minecraft:crafting_table",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
        },
        "state_properties": HORIZON_FACING_PROPS,
        "default_state": {"facing": "north"},
    },
    "market": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 4.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        },
        "state_properties": HORIZON_FACING_PROPS,
        "default_state": {"facing": "north"},
    },
    "p2p_terminal": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 4.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        },
        "state_properties": HORIZON_FACING_PROPS,
        "default_state": {"facing": "north"},
    },
    "p2p_link": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 4.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        },
        "state_properties": HORIZON_FACING_PROPS,
        "default_state": {"facing": "north"},
    },
    "admin_market": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 4.0,
            "explosion_resistance": 1200.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
        },
        "state_properties": HORIZON_FACING_PROPS,
        "default_state": {"facing": "north"},
    },
}

ITEMS = {
    "delivery_marker": {
        "template": "minecraft:paper",
        "max_stack_size": 16,
    },
    "numismatics_monocle": {
        "template": "minecraft:golden_helmet",
        "max_stack_size": 1,
    },
}

# Clean-room vanilla-adapted recipes replacing absent create:* / c:plates/brass ingredients.
# Upstream creative-only `admin_market` intentionally has no crafting recipe.
RECIPES = {
    "delivery_marker": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": [" P ", "FBI", " S "],
        "key": {
            "B": "minecraft:gold_ingot",
            "F": "minecraft:feather",
            "I": "minecraft:ink_sac",
            "P": "minecraft:paper",
            "S": "minecraft:stick",
        },
        "result": {"id": f"{NS}:delivery_marker", "count": 1},
    },
    "contractor": {
        "type": "minecraft:crafting_shaped",
        "category": "redstone",
        "pattern": ["ECE", "BPB", "VDV"],
        "key": {
            "B": "minecraft:gold_block",
            "C": "minecraft:writable_book",
            "D": "minecraft:oak_sign",
            "E": "minecraft:redstone",
            "P": "minecraft:comparator",
            "V": "minecraft:barrel",
        },
        "result": {"id": f"{NS}:contractor", "count": 1},
    },
    "market": {
        "type": "minecraft:crafting_shaped",
        "category": "redstone",
        "pattern": ["ECE", "IPI", "VDV"],
        "key": {
            "C": "minecraft:writable_book",
            "D": "minecraft:oak_sign",
            "E": "minecraft:redstone",
            "I": "minecraft:iron_block",
            "P": "minecraft:comparator",
            "V": "minecraft:barrel",
        },
        "result": {"id": f"{NS}:market", "count": 1},
    },
    "p2p_link": {
        "type": "minecraft:crafting_shaped",
        "category": "redstone",
        "pattern": ["IPI", "AVA", "ICI"],
        "key": {
            "A": "minecraft:iron_ingot",
            "C": "minecraft:hopper",
            "I": "minecraft:iron_block",
            "P": "minecraft:ender_pearl",
            "V": "minecraft:barrel",
        },
        "result": {"id": f"{NS}:p2p_link", "count": 1},
    },
    "p2p_terminal": {
        "type": "minecraft:crafting_shaped",
        "category": "redstone",
        "pattern": ["ECE", "IPI", "VDV"],
        "key": {
            "C": "minecraft:writable_book",
            "D": "minecraft:oak_sign",
            "E": "minecraft:redstone",
            "I": "minecraft:iron_block",
            "P": "minecraft:ender_pearl",
            "V": "minecraft:barrel",
        },
        "result": {"id": f"{NS}:p2p_terminal", "count": 1},
    },
    "numismatics_monocle": {
        "type": "minecraft:crafting_shaped",
        "category": "equipment",
        "pattern": [" E ", "GCG", " B "],
        "key": {
            "B": "minecraft:gold_nugget",
            "C": "minecraft:glass_pane",
            "E": "minecraft:amethyst_shard",
            "G": "minecraft:gold_ingot",
        },
        "result": {"id": f"{NS}:numismatics_monocle", "count": 1},
    },
}


def clean_generated() -> None:
    for sub in ("data", "assets"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)


def write_declarations() -> None:
    for name, spec in BLOCKS.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{name}.json", spec)
        # Clean-room 26.4.1 self-drop block loot table
        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{name}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "bonus_rolls": 0.0,
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"{NS}:{name}",
                            }
                        ],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{name}",
            },
        )
        # Clean-room 26.4.1 item definition pointer (zero upstream art copied)
        cc.write_item_definition(MOD_DIR, NS, name, f"{NS}:item/{name}")

    for name, spec in ITEMS.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{name}.json", spec)
        cc.write_item_definition(MOD_DIR, NS, name, f"{NS}:item/{name}")

    for name, recipe in RECIPES.items():
        cc.write_json(MOD_DIR / "data" / NS / "recipe" / f"{name}.json", recipe)


def wire_jar_layer() -> str:
    if not JAR_PATH.exists():
        return "skipped (jar missing)"
    # Idempotently record [[jar]] taking ONLY client assets (no data/ collision, zero copied bytes).
    txt = MANIFEST.read_text(encoding="utf-8") if MANIFEST.exists() else ""
    if "[[jar]]" in txt and f'id = "{NS}"' in txt:
        return "already wired"
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[f"assets/{NS}"])
    return "wired via use-jar"


def main() -> None:
    clean_generated()
    write_declarations()
    jar_status = wire_jar_layer()
    print(
        f"[ARR_USE_JAR] blocks={len(BLOCKS)} items={len(ITEMS)} "
        f"loot={len(BLOCKS)} recipes={len(RECIPES)} jar={jar_status}"
    )


if __name__ == "__main__":
    main()
