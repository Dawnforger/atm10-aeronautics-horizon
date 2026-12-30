#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content declarations and original procedural
assets for LogisticsNetworks.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Synthesizes 100% original clean-room 16x16 procedural PNG textures, blockstates,
  models, 26.4.1 item definitions, and clean-room lang entries so `logisticsnetworks.hmod`
  passes `cargo-horizon-mod check` cleanly (the upstream jar is CurseForge-only and not
  indexed on Modrinth by SHA-512).
- Does NOT emit any foreign namespace (no `data/sable/`, no `tags/mekanism/`).
"""
from __future__ import annotations

import shutil
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "logisticsnetworks"

BLOCKS = {
    "computer": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 0.5,
            "explosion_resistance": 0.5,
            "sounds": "minecraft:iron_block",
            "push_reaction": "IMMOVEABLE",
        },
        "state_properties": {
            "facing": {
                "type": "enum",
                "values": ["north", "south", "east", "west"],
            },
            "main": {
                "type": "boolean",
            },
        },
        "default_state": {
            "facing": "north",
            "main": "true",
        },
    },
    "server_rack": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 0.5,
            "explosion_resistance": 0.5,
            "sounds": "minecraft:iron_block",
            "push_reaction": "IMMOVEABLE",
        },
        "state_properties": {
            "facing": {
                "type": "enum",
                "values": ["north", "south", "east", "west"],
            },
            "main": {
                "type": "boolean",
            },
        },
        "default_state": {
            "facing": "north",
            "main": "true",
        },
    },
}

# Standalone items (21 items; computer & server_rack get auto block-items = 23 total)
ITEMS = {
    "logistics_node": "minecraft:ender_eye",
    "wrench": "minecraft:iron_ingot",
    "pattern_setter": "minecraft:paper",
    # Filters (10)
    "small_filter": "minecraft:paper",
    "medium_filter": "minecraft:paper",
    "big_filter": "minecraft:paper",
    "tag_filter": "minecraft:paper",
    "amount_filter": "minecraft:paper",
    "durability_filter": "minecraft:paper",
    "nbt_filter": "minecraft:paper",
    "mod_filter": "minecraft:paper",
    "slot_filter": "minecraft:paper",
    "name_filter": "minecraft:paper",
    # Upgrades (8)
    "iron_upgrade": "minecraft:iron_ingot",
    "gold_upgrade": "minecraft:gold_ingot",
    "diamond_upgrade": "minecraft:diamond",
    "netherite_upgrade": "minecraft:netherite_ingot",
    "dimensional_upgrade": "minecraft:nether_star",
    "mekanism_chemical_upgrade": "minecraft:emerald_block",
    "ars_source_upgrade": "minecraft:amethyst_shard",
    "network_upgrade": "minecraft:redstone",
}

# Per-item property overrides matching upstream Item.Properties
ITEM_PROPS = {
    "wrench": {"max_stack_size": 1},
}

# Clean-room English display names
LANG_EN_US = {
    "itemGroup.logisticsnetworks": "Logistics Networks",
    "advancement.logisticsnetworks.root.title": "Logistics Networks",
    "advancement.logisticsnetworks.root.description": "Build a logistics computer, wrench, or node to begin.",
    "block.logisticsnetworks.computer": "Logistics Computer",
    "block.logisticsnetworks.server_rack": "Logistics Server",
    "item.logisticsnetworks.logistics_node": "Logistics Node",
    "item.logisticsnetworks.wrench": "Logistics Wrench",
    "item.logisticsnetworks.pattern_setter": "Pattern Setter",
    "item.logisticsnetworks.small_filter": "Small Filter",
    "item.logisticsnetworks.medium_filter": "Medium Filter",
    "item.logisticsnetworks.big_filter": "Big Filter",
    "item.logisticsnetworks.tag_filter": "Tag Filter",
    "item.logisticsnetworks.amount_filter": "Amount Filter",
    "item.logisticsnetworks.durability_filter": "Durability Filter",
    "item.logisticsnetworks.nbt_filter": "NBT Filter",
    "item.logisticsnetworks.mod_filter": "Mod Filter",
    "item.logisticsnetworks.slot_filter": "Slot Filter",
    "item.logisticsnetworks.name_filter": "Regex Filter",
    "item.logisticsnetworks.iron_upgrade": "Iron Upgrade",
    "item.logisticsnetworks.gold_upgrade": "Gold Upgrade",
    "item.logisticsnetworks.diamond_upgrade": "Diamond Upgrade",
    "item.logisticsnetworks.netherite_upgrade": "Netherite Upgrade",
    "item.logisticsnetworks.dimensional_upgrade": "Dimensional Upgrade",
    "item.logisticsnetworks.mekanism_chemical_upgrade": "Mekanism Chemical Upgrade",
    "item.logisticsnetworks.ars_source_upgrade": "Ars Source Upgrade",
    "item.logisticsnetworks.network_upgrade": "Network Upgrade",
}

# Clean-room original color palettes (R, G, B) for procedural 16x16 pixel art
ITEM_PALETTES = {
    "logistics_node": ("node", (40, 48, 62), (51, 181, 229), (220, 240, 255)),
    "wrench": ("wrench", (50, 56, 68), (51, 181, 229), (220, 60, 60)),
    "pattern_setter": ("card", (60, 68, 82), (245, 200, 70), (235, 240, 248)),
    "small_filter": ("card", (225, 228, 234), (100, 140, 190), (80, 90, 110)),
    "medium_filter": ("card", (225, 228, 234), (70, 165, 215), (60, 80, 105)),
    "big_filter": ("card", (225, 228, 234), (45, 190, 220), (45, 70, 95)),
    "tag_filter": ("card", (225, 228, 234), (120, 190, 90), (50, 90, 50)),
    "amount_filter": ("card", (225, 228, 234), (240, 160, 50), (110, 70, 25)),
    "durability_filter": ("card", (225, 228, 234), (220, 90, 90), (100, 35, 35)),
    "nbt_filter": ("card", (225, 228, 234), (170, 110, 220), (75, 45, 105)),
    "mod_filter": ("card", (225, 228, 234), (70, 200, 180), (35, 95, 85)),
    "slot_filter": ("card", (225, 228, 234), (230, 210, 80), (110, 95, 35)),
    "name_filter": ("card", (225, 228, 234), (235, 120, 175), (105, 45, 80)),
    "iron_upgrade": ("chip", (165, 172, 182), (220, 225, 232), (80, 90, 105)),
    "gold_upgrade": ("chip", (215, 170, 45), (255, 225, 100), (125, 90, 20)),
    "diamond_upgrade": ("chip", (55, 195, 215), (165, 248, 255), (25, 95, 115)),
    "netherite_upgrade": ("chip", (68, 60, 66), (118, 102, 112), (35, 28, 34)),
    "dimensional_upgrade": ("chip", (90, 45, 145), (200, 120, 255), (38, 16, 68)),
    "mekanism_chemical_upgrade": ("chip", (45, 155, 95), (115, 235, 155), (20, 75, 45)),
    "ars_source_upgrade": ("chip", (150, 75, 215), (230, 165, 255), (75, 30, 115)),
    "network_upgrade": ("chip", (35, 90, 155), (85, 200, 255), (20, 45, 82)),
}

RECIPES = {
    "computer": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["III", "IGI", "ICI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "G": "minecraft:glass",
            "C": "minecraft:comparator",
        },
        "result": {"id": "logisticsnetworks:computer", "count": 1},
    },
    "server_rack": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["ECE", "OPO", "NSN"],
        "key": {
            "E": "minecraft:echo_shard",
            "C": "minecraft:crafter",
            "O": "minecraft:crying_obsidian",
            "P": "logisticsnetworks:computer",
            "N": "minecraft:netherite_ingot",
            "S": "minecraft:nether_star",
        },
        "result": {"id": "logisticsnetworks:server_rack", "count": 1},
    },
    "logistics_node": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["ORO", "HEH", "OTO"],
        "key": {
            "O": "minecraft:obsidian",
            "R": "minecraft:redstone_block",
            "H": "minecraft:hopper",
            "E": "minecraft:ender_eye",
            "T": "minecraft:redstone_torch",
        },
        "result": {"id": "logisticsnetworks:logistics_node", "count": 1},
    },
    "wrench": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["T T", "BGB", "PPP"],
        "key": {
            "T": "minecraft:redstone_torch",
            "B": "minecraft:stone_button",
            "G": "minecraft:glass_pane",
            "P": "minecraft:polished_blackstone",
        },
        "result": {"id": "logisticsnetworks:wrench", "count": 1},
    },
    "iron_upgrade": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["IHI", "CSC", "IHI"],
        "key": {
            "I": "minecraft:iron_ingot",
            "H": "minecraft:hopper",
            "C": "minecraft:chest",
            "S": "minecraft:smooth_stone",
        },
        "result": {"id": "logisticsnetworks:iron_upgrade", "count": 1},
    },
    "gold_upgrade": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["GHG", "CSC", "GHG"],
        "key": {
            "G": "minecraft:gold_ingot",
            "H": "minecraft:hopper",
            "C": "minecraft:chest",
            "S": "minecraft:smooth_stone",
        },
        "result": {"id": "logisticsnetworks:gold_upgrade", "count": 1},
    },
    "diamond_upgrade": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["DHD", "CSC", "DHD"],
        "key": {
            "D": "minecraft:diamond",
            "H": "minecraft:hopper",
            "C": "minecraft:chest",
            "S": "minecraft:smooth_stone",
        },
        "result": {"id": "logisticsnetworks:diamond_upgrade", "count": 1},
    },
    "netherite_upgrade": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["NHN", "CSC", "NHN"],
        "key": {
            "N": "minecraft:netherite_ingot",
            "H": "minecraft:hopper",
            "C": "minecraft:chest",
            "S": "minecraft:smooth_stone",
        },
        "result": {"id": "logisticsnetworks:netherite_upgrade", "count": 1},
    },
    "dimensional_upgrade": {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": ["CEC", "BSB", "CEC"],
        "key": {
            "C": "minecraft:crying_obsidian",
            "E": "minecraft:end_crystal",
            "B": "minecraft:dragon_breath",
            "S": "minecraft:nether_star",
        },
        "result": {"id": "logisticsnetworks:dimensional_upgrade", "count": 1},
    },
}

# Upstream `data/logisticsnetworks/tags/item/filters.json` exact member list
ITEM_FILTER_TAG_IDS = [
    "small_filter",
    "medium_filter",
    "big_filter",
    "mod_filter",
    "name_filter",
]

UPGRADE_LIMITS = {
    "none": {"minTicks": 20, "itemBatch": 8, "fluidBatch": 500, "energyBatch": 2000, "chemicalBatch": 500, "sourceBatch": 500},
    "iron": {"minTicks": 10, "itemBatch": 16, "fluidBatch": 1000, "energyBatch": 10000, "chemicalBatch": 1000, "sourceBatch": 1000},
    "gold": {"minTicks": 5, "itemBatch": 32, "fluidBatch": 5000, "energyBatch": 50000, "chemicalBatch": 5000, "sourceBatch": 5000},
    "diamond": {"minTicks": 1, "itemBatch": 64, "fluidBatch": 20000, "energyBatch": 250000, "chemicalBatch": 20000, "sourceBatch": 20000},
    "netherite": {"minTicks": 1, "itemBatch": 10000, "fluidBatch": 1000000, "energyBatch": 2147483647, "chemicalBatch": 1000000, "sourceBatch": 1000000},
}


def encode_png_rgba(width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> bytes:
    """Minimal stdlib-only RGBA PNG encoder."""
    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    raw = bytearray()
    for y in range(height):
        raw.append(0)
        for x in range(width):
            r, g, b, a = pixels[y * width + x]
            raw.extend((r, g, b, a))
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")


def write_png(path: Path, pixels: list[tuple[int, int, int, int]]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(encode_png_rgba(16, 16, pixels))


def make_block_texture(kind: str) -> list[tuple[int, int, int, int]]:
    px: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            border = x in (0, 15) or y in (0, 15)
            if kind == "computer_front":
                if border:
                    c = (42, 48, 58, 255)
                elif 2 <= x <= 13 and 2 <= y <= 9:
                    c = (20, 44, 66, 255)
                    if (x in (4, 5, 6, 8, 9, 10) and y == 4) or (x in (4, 5, 7, 8, 9, 11) and y == 6):
                        c = (51, 200, 240, 255)
                elif 3 <= x <= 12 and y == 12:
                    c = (51, 181, 229, 255) if x % 2 == 0 else (30, 36, 44, 255)
                else:
                    c = (74, 82, 96, 255)
            elif kind == "server_rack_front":
                if border:
                    c = (32, 36, 44, 255)
                elif y in (4, 8, 12):
                    c = (28, 32, 40, 255)
                elif x in (3, 4) and y in (2, 6, 10):
                    c = (60, 225, 130, 255) if y != 6 else (51, 181, 229, 255)
                elif 6 <= x <= 12 and y in (2, 6, 10):
                    c = (48, 54, 66, 255) if x % 2 == 0 else (92, 100, 114, 255)
                else:
                    c = (56, 62, 74, 255)
            else:
                # clean-room metal casing side/top
                c = (44, 50, 62, 255) if border else (88, 96, 112, 255)
                if (x in (2, 13) and y in (2, 13)):
                    c = (130, 140, 158, 255)
            px.append(c)
    return px


def make_item_texture(shape: str, base: tuple[int, int, int], accent: tuple[int, int, int], trim: tuple[int, int, int]) -> list[tuple[int, int, int, int]]:
    px: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            a = (0, 0, 0, 0)
            if shape == "chip":
                if 3 <= x <= 12 and 3 <= y <= 12:
                    if x in (3, 12) or y in (3, 12):
                        a = (*trim, 255)
                    elif 5 <= x <= 10 and 5 <= y <= 10:
                        a = (*accent, 255) if (x == y or x + y == 15) else (*base, 255)
                    else:
                        a = (*base, 255)
                elif (x in (5, 7, 9, 10) and y in (2, 13)) or (y in (5, 7, 9, 10) and x in (2, 13)):
                    a = (*trim, 255)
            elif shape == "card":
                if 3 <= x <= 12 and 2 <= y <= 13:
                    if x in (3, 12) or y in (2, 13):
                        a = (*trim, 255)
                    elif 5 <= x <= 10 and y in (4, 5, 7, 9, 11):
                        a = (*accent, 255)
                    else:
                        a = (*base, 255)
            elif shape == "node":
                dx, dy = abs(x - 7.5), abs(y - 7.5)
                if dx + dy <= 5.5:
                    if dx <= 1.5 and dy <= 1.5:
                        a = (*trim, 255)
                    elif dx + dy <= 3.5:
                        a = (*accent, 255)
                    else:
                        a = (*base, 255)
            elif shape == "wrench":
                if (x + y in (14, 15, 16) and 4 <= x <= 12 and 4 <= y <= 12) or (2 <= x <= 5 and 2 <= y <= 5 and not (x == 2 and y == 2)):
                    a = (*base, 255)
                if x in (3, 4) and y in (3, 4):
                    a = (*accent, 255)
                if x in (11, 12) and y == 12:
                    a = (*trim, 255)
            px.append(a)
    return px


def reset_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_block_loot_table(block_id: str) -> None:
    cc.write_json(
        MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{block_id}.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{block_id}"}],
                    "rolls": 1,
                }
            ],
            "random_sequence": f"{NS}:blocks/{block_id}",
        },
    )


def main() -> None:
    reset_dir(MOD_DIR / "data")
    reset_dir(MOD_DIR / "assets")

    # 1. Blocks + clean-room blockstates, models, textures, loot tables
    write_png(MOD_DIR / "assets" / NS / "textures" / "block" / "casing.png", make_block_texture("casing"))
    write_png(MOD_DIR / "assets" / NS / "textures" / "block" / "computer_front.png", make_block_texture("computer_front"))
    write_png(MOD_DIR / "assets" / NS / "textures" / "block" / "server_rack_front.png", make_block_texture("server_rack_front"))

    for bid, spec in BLOCKS.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", spec)
        write_block_loot_table(bid)
        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "block" / f"{bid}.json",
            {
                "parent": "minecraft:block/orientable",
                "textures": {
                    "top": f"{NS}:block/casing",
                    "front": f"{NS}:block/{bid}_front",
                    "side": f"{NS}:block/casing",
                },
            },
        )
        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{bid}.json",
            {"parent": f"{NS}:block/{bid}"},
        )
        cc.write_json(
            MOD_DIR / "assets" / NS / "blockstates" / f"{bid}.json",
            {
                "variants": {
                    "facing=north,main=true": {"model": f"{NS}:block/{bid}"},
                    "facing=east,main=true": {"model": f"{NS}:block/{bid}", "y": 90},
                    "facing=south,main=true": {"model": f"{NS}:block/{bid}", "y": 180},
                    "facing=west,main=true": {"model": f"{NS}:block/{bid}", "y": 270},
                    "facing=north,main=false": {"model": f"{NS}:block/{bid}"},
                    "facing=east,main=false": {"model": f"{NS}:block/{bid}", "y": 90},
                    "facing=south,main=false": {"model": f"{NS}:block/{bid}", "y": 180},
                    "facing=west,main=false": {"model": f"{NS}:block/{bid}", "y": 270},
                }
            },
        )

    # Item models provided verbatim by `[[jar]]` (do not emit byte-identical copies into mod/assets/).
    JAR_PROVIDED_ITEM_MODELS = {
        "amount_filter",
        "big_filter",
        "dimensional_upgrade",
        "durability_filter",
        "iron_upgrade",
        "medium_filter",
        "mod_filter",
        "name_filter",
        "nbt_filter",
        "network_upgrade",
        "slot_filter",
        "small_filter",
        "tag_filter",
    }

    # 2. Items + clean-room procedural textures & item models
    for iid, template in ITEMS.items():
        item_spec = {"template": template}
        item_spec.update(ITEM_PROPS.get(iid, {}))
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json",
            item_spec,
        )
        shape, base, accent, trim = ITEM_PALETTES[iid]
        write_png(
            MOD_DIR / "assets" / NS / "textures" / "item" / f"{iid}.png",
            make_item_texture(shape, base, accent, trim),
        )
        if iid not in JAR_PROVIDED_ITEM_MODELS:
            cc.write_json(
                MOD_DIR / "assets" / NS / "models" / "item" / f"{iid}.json",
                {
                    "parent": "minecraft:item/generated",
                    "textures": {"layer0": f"{NS}:item/{iid}"},
                },
            )

    # 3. 26.4.1 item model definitions (all 23 items)
    all_item_ids = list(BLOCKS.keys()) + list(ITEMS.keys())
    for iid in all_item_ids:
        cc.write_item_definition(MOD_DIR, NS, iid)

    # 3b. Block atlas entries so every clean-room block texture stitches cleanly
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": f"{NS}:block/casing"},
                {"type": "minecraft:single", "resource": f"{NS}:block/computer_front"},
                {"type": "minecraft:single", "resource": f"{NS}:block/server_rack_front"},
            ]
        },
    )

    # 4. Clean-room lang file
    cc.write_json(MOD_DIR / "assets" / NS / "lang" / "en_us.json", LANG_EN_US)

    # 5. Recipes (9 self-contained vanilla+mod shaped recipes, MC 26.4.1 flat string keys)
    for rid, recipe in RECIPES.items():
        cc.write_json(MOD_DIR / "data" / NS / "recipe" / f"{rid}.json", recipe)

    # 5b. Clean-room MC 26.4.1 root advancement
    cc.write_json(
        MOD_DIR / "data" / NS / "advancement" / "root.json",
        {
            "display": {
                "icon": {"id": f"{NS}:wrench"},
                "title": {"translate": "advancement.logisticsnetworks.root.title"},
                "description": {"translate": "advancement.logisticsnetworks.root.description"},
                "background": "minecraft:gui/advancements/backgrounds/stone",
                "show_toast": True,
                "announce_to_chat": False,
            },
            "criteria": {
                "has_wrench": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": f"{NS}:wrench"}]},
                },
                "has_node": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": f"{NS}:logistics_node"}]},
                },
                "has_computer": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": f"{NS}:computer"}]},
                },
            },
            "requirements": [["has_wrench", "has_node", "has_computer"]],
        },
    )

    # 6. Tags (strictly inside logisticsnetworks namespace; no foreign sable/mekanism)
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "filters.json",
        {
            "replace": False,
            "values": [f"{NS}:{k}" for k in ITEM_FILTER_TAG_IDS],
        },
    )
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "upgrades.json",
        {
            "replace": False,
            "values": [f"{NS}:{k}" for k in ITEMS if k.endswith("_upgrade")],
        },
    )
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "item" / "blacklist" / "item.json", {"replace": False, "values": []})
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "block" / "blacklist.json", {"replace": False, "values": []})
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "fluid" / "blacklist" / "fluid.json", {"replace": False, "values": []})

    # 7. Upgrade limits reference JSON
    cc.write_json(MOD_DIR / "data" / NS / "upgrade-limits.json", UPGRADE_LIMITS)

    print(
        f"[OK] Clean-room generated {len(BLOCKS)} blocks, {len(ITEMS)} items, "
        f"{len(all_item_ids)} item defs, 24 procedural PNGs, blocks atlas (3), "
        f"{len(RECIPES)} recipes, 1 advancement, 5 tags, 2 loot tables"
    )


if __name__ == "__main__":
    main()
