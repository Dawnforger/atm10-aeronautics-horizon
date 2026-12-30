#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations, data, and asset overrides for Ars Elemental.

Asset policy: ARR_USE_JAR
  - NEVER copies upstream textures, models, sounds, or lang files into mod/assets/.
  - Client visual assets from the player's jar are wired externally via [[jar]] in
    horizon-mod.toml (`take = ["assets/ars_elemental"]`).
  - Only clean-room Horizon declarations (blocks, items, mob_effects, damage_types,
    creative_tab, MC 26.4.1 loot tables, standalone crafting recipes, vanilla block tags),
    MC 26.4.1 `items/*.json` definitions, clean-room blockstate/model overrides fixing
    broken cross-namespace/builtin refs, 14 procedural 16x16 RGBA PNGs for missing external
    sprites, and the 1 missing lang key (`block.ars_elemental.source_vines`) are generated.
"""
from __future__ import annotations

import json
import shutil
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSETS_DIR = MOD_DIR / "assets" / "ars_elemental"
DATA_DIR = MOD_DIR / "data" / "ars_elemental"
MC_DATA_DIR = MOD_DIR / "data" / "minecraft"

# All 31 blocks from ars_elemental-1.21.1-0.7.10.4.jar
# IMPORTANT: "sounds" MUST be a real block ID (never a sound-group name like "metal"/"wood").
BLOCKS: list[tuple[str, str, dict]] = [
    ("advanced_prism", "minecraft:iron_block", {"hardness": 2.0, "light": 4, "sounds": "minecraft:amethyst_block"}),
    ("air_relay", "minecraft:amethyst_block", {"hardness": 1.5, "light": 3, "sounds": "minecraft:amethyst_block"}),
    ("air_turret", "minecraft:stone", {"hardness": 2.5, "sounds": "minecraft:stone"}),
    ("air_upstream", "minecraft:stone", {"hardness": 2.0, "light": 2, "sounds": "minecraft:stone"}),
    ("arc_prism", "minecraft:iron_block", {"hardness": 2.0, "light": 4, "sounds": "minecraft:amethyst_block"}),
    ("earth_relay", "minecraft:amethyst_block", {"hardness": 1.5, "light": 3, "sounds": "minecraft:amethyst_block"}),
    ("earth_turret", "minecraft:stone", {"hardness": 2.5, "sounds": "minecraft:stone"}),
    ("everfull_urn", "minecraft:cauldron", {"hardness": 2.0, "sounds": "minecraft:stone"}),
    ("fire_relay", "minecraft:amethyst_block", {"hardness": 1.5, "light": 5, "sounds": "minecraft:amethyst_block"}),
    ("fire_turret", "minecraft:stone", {"hardness": 2.5, "light": 4, "sounds": "minecraft:stone"}),
    ("flashpine_pod", "minecraft:cocoa", {"hardness": 0.5, "light": 6, "sounds": "minecraft:oak_planks"}),
    ("homing_prism", "minecraft:iron_block", {"hardness": 2.0, "light": 4, "sounds": "minecraft:amethyst_block"}),
    ("magma_upstream", "minecraft:magma_block", {"hardness": 2.0, "light": 6, "sounds": "minecraft:magma_block"}),
    ("manipulation_turret", "minecraft:stone", {"hardness": 2.5, "sounds": "minecraft:stone"}),
    ("mermaid_rock", "minecraft:prismarine", {"hardness": 2.0, "light": 3, "sounds": "minecraft:prismarine"}),
    ("potted_sparkflower", "minecraft:potted_dandelion", {"hardness": 0.0, "light": 5, "sounds": "minecraft:stone"}),
    ("potted_yellow_archwood_sapling", "minecraft:potted_oak_sapling", {"hardness": 0.0, "sounds": "minecraft:stone"}),
    ("source_vines", "minecraft:cave_vines", {"hardness": 0.2, "light": 7, "sounds": "minecraft:vine"}),
    ("source_vines_plant", "minecraft:cave_vines_plant", {"hardness": 0.2, "light": 7, "sounds": "minecraft:vine"}),
    ("sparkflower", "minecraft:dandelion", {"hardness": 0.0, "light": 6, "sounds": "minecraft:grass_block"}),
    ("spell_mirror", "minecraft:glass", {"hardness": 1.5, "light": 2, "sounds": "minecraft:glass"}),
    ("spore_blossom_up", "minecraft:spore_blossom", {"hardness": 0.0, "sounds": "minecraft:moss_block"}),
    ("stripped_yellow_archwood", "minecraft:stripped_oak_wood", {"hardness": 2.0, "sounds": "minecraft:oak_log"}),
    ("stripped_yellow_archwood_log", "minecraft:stripped_oak_log", {"hardness": 2.0, "sounds": "minecraft:oak_log"}),
    ("water_relay", "minecraft:amethyst_block", {"hardness": 1.5, "light": 3, "sounds": "minecraft:amethyst_block"}),
    ("water_turret", "minecraft:stone", {"hardness": 2.5, "sounds": "minecraft:stone"}),
    ("water_upstream", "minecraft:prismarine", {"hardness": 2.0, "light": 2, "sounds": "minecraft:prismarine"}),
    ("yellow_archwood", "minecraft:oak_wood", {"hardness": 2.0, "sounds": "minecraft:oak_log"}),
    ("yellow_archwood_leaves", "minecraft:oak_leaves", {"hardness": 0.2, "sounds": "minecraft:oak_leaves"}),
    ("yellow_archwood_log", "minecraft:oak_log", {"hardness": 2.0, "sounds": "minecraft:oak_log"}),
    ("yellow_archwood_sapling", "minecraft:oak_sapling", {"hardness": 0.0, "sounds": "minecraft:grass_block"}),
]

# Blocks without a standalone block item of the same name
NO_ITEM_BLOCKS = {
    "potted_sparkflower",
    "potted_yellow_archwood_sapling",
    "source_vines_plant",
    "arc_prism",
    "homing_prism",
}

# Non-block items registered by Ars Elemental (mapped to vanilla templates)
ITEMS: list[tuple[str, str]] = [
    # Foci
    ("fire_focus", "minecraft:amethyst_shard"),
    ("water_focus", "minecraft:amethyst_shard"),
    ("air_focus", "minecraft:amethyst_shard"),
    ("earth_focus", "minecraft:amethyst_shard"),
    ("necrotic_focus", "minecraft:amethyst_shard"),
    ("lesser_fire_focus", "minecraft:quartz"),
    ("lesser_water_focus", "minecraft:quartz"),
    ("lesser_air_focus", "minecraft:quartz"),
    ("lesser_earth_focus", "minecraft:quartz"),
    # Bangles
    ("base_bangle", "minecraft:iron_nugget"),
    ("fire_bangle", "minecraft:gold_ingot"),
    ("water_bangle", "minecraft:gold_ingot"),
    ("air_bangle", "minecraft:gold_ingot"),
    ("earth_bangle", "minecraft:gold_ingot"),
    ("summon_bangle", "minecraft:gold_ingot"),
    ("anima_bangle", "minecraft:gold_ingot"),
    # Prism lenses
    ("homing_prism_lens", "minecraft:glass_pane"),
    ("arc_prism_lens", "minecraft:glass_pane"),
    ("acceleration_prism_lens", "minecraft:glass_pane"),
    ("deceleration_prism_lens", "minecraft:glass_pane"),
    ("piercing_prism_lens", "minecraft:glass_pane"),
    ("chaining_prism_lens", "minecraft:glass_pane"),
    ("rainbow_prism_lens", "minecraft:glass_pane"),
    # Misc tools / relics
    ("mark_of_mastery", "minecraft:nether_star"),
    ("spell_horn", "minecraft:goat_horn"),
    ("curio_bag", "minecraft:bundle"),
    ("caster_bag", "minecraft:bundle"),
    ("debug", "minecraft:stick"),
    ("anima_essence", "minecraft:prismarine_crystals"),
    # Familiar charms & shards
    ("siren_shards", "minecraft:prismarine_shard"),
    ("flashjack_shards", "minecraft:prismarine_shard"),
    ("siren_charm", "minecraft:totem_of_undying"),
    ("firenando_charm", "minecraft:totem_of_undying"),
    ("flashjack_charm", "minecraft:totem_of_undying"),
    ("spawn_egg_siren", "minecraft:guardian_spawn_egg"),
    ("spawn_egg_flashjack", "minecraft:parrot_spawn_egg"),
    # Caster tomes
    ("fire_caster_tome", "minecraft:enchanted_book"),
    ("water_caster_tome", "minecraft:enchanted_book"),
    ("air_caster_tome", "minecraft:enchanted_book"),
    ("earth_caster_tome", "minecraft:enchanted_book"),
    ("anima_caster_tome", "minecraft:enchanted_book"),
    ("manipulation_caster_tome", "minecraft:enchanted_book"),
    # Armor threads
    ("thread_shock", "minecraft:string"),
    ("thread_spore", "minecraft:string"),
    ("thread_summon", "minecraft:string"),
    # Ritual tablets
    ("ritual_archwood_forest", "minecraft:clay_ball"),
    ("ritual_archwood_forestation", "minecraft:clay_ball"),
    ("ritual_attraction", "minecraft:clay_ball"),
    ("ritual_detection", "minecraft:clay_ball"),
    ("ritual_pollination", "minecraft:clay_ball"),
    ("ritual_repulsion", "minecraft:clay_ball"),
    ("ritual_squirrels", "minecraft:clay_ball"),
    ("ritual_tesla_coil", "minecraft:clay_ball"),
]

# Elemental armor sets: 4 schools x 3 tiers x 4 slots = 48 items
for school in ("fire", "aqua", "earth", "air"):
    ITEMS.extend([
        (f"{school}_hat", "minecraft:leather_helmet"),
        (f"{school}_robes", "minecraft:leather_chestplate"),
        (f"{school}_pants", "minecraft:leather_leggings"),
        (f"{school}_shoes", "minecraft:leather_boots"),
        (f"{school}_hood", "minecraft:iron_helmet"),
        (f"{school}_tunic", "minecraft:iron_chestplate"),
        (f"{school}_leggings", "minecraft:iron_leggings"),
        (f"{school}_boots", "minecraft:iron_boots"),
        (f"{school}_helmet", "minecraft:diamond_helmet"),
        (f"{school}_chestplate", "minecraft:diamond_chestplate"),
        (f"{school}_leggings_heavy", "minecraft:diamond_leggings"),
        (f"{school}_boots_heavy", "minecraft:diamond_boots"),
    ])

# All 15 mob effects from ModPotions
MOB_EFFECTS: list[dict] = [
    {"id": "hellfire", "category": "neutral", "color": 0xE49B3A},
    {"id": "frozen", "category": "harmful", "color": 0x73D2FF},
    {"id": "watery_grave", "category": "harmful", "color": 0x00B8FF},
    {"id": "mana_shield", "category": "beneficial", "color": 0x00B8FF},
    {"id": "enthralled", "category": "neutral", "color": 0xFF70A6},
    {"id": "life_link", "category": "neutral", "color": 0x52D681},
    {"id": "hymn_of_order", "category": "harmful", "color": 0xD9D9D9},
    {"id": "enderference", "category": "harmful", "color": 0x7B4EBF},
    {"id": "static_charged", "category": "harmful", "color": 0xFFF275},
    {"id": "repel", "category": "neutral", "color": 0xB8F2E6},
    {"id": "venom", "category": "harmful", "color": 0x5B8C2A},
    {"id": "slip_feet", "category": "neutral", "color": 0x90E0EF},
    {
        "id": "mist",
        "category": "neutral",
        "color": 0xCFD8DC,
        "attribute_modifiers": [
            {
                "attribute": "minecraft:follow_range",
                "id": "ars_elemental:mist",
                "amount": -0.75,
                "operation": "add_multiplied_total",
            }
        ],
    },
    {
        "id": "rust",
        "category": "harmful",
        "color": 0xB7410E,
        "attribute_modifiers": [
            {
                "attribute": "minecraft:armor",
                "id": "ars_elemental:rust",
                "amount": -0.15,
                "operation": "add_multiplied_total",
            }
        ],
    },
    {"id": "shock", "category": "harmful", "color": 0xFFE66D},
]

# Custom damage types (matching jar data/ars_elemental/damage_type/*)
DAMAGE_TYPES = ["beheading", "cavitation", "hellfire", "poison", "spark", "water_jet"]

RELAYS = ["air_relay", "earth_relay", "fire_relay", "water_relay"]

TURRETS: dict[str, tuple[tuple[int, int, int], tuple[int, int, int], tuple[int, int, int]]] = {
    # name -> (stone_base, accent, core_glow)
    "air_turret": ((78, 86, 98), (190, 224, 240), (238, 250, 255)),
    "earth_turret": ((84, 76, 66), (118, 168, 92), (176, 220, 120)),
    "fire_turret": ((76, 56, 56), (222, 108, 46), (255, 210, 96)),
    "manipulation_turret": ((72, 62, 88), (178, 118, 232), (235, 198, 255)),
    "water_turret": ((56, 72, 92), (56, 152, 220), (144, 224, 255)),
}

RITUAL_COLORS: dict[str, tuple[tuple[int, int, int], tuple[int, int, int], tuple[int, int, int]]] = {
    # name -> (tablet_body, rune_primary, rune_accent)
    "ritual_archwood_forest": ((118, 98, 72), (104, 186, 92), (238, 208, 110)),
    "ritual_archwood_forestation": ((108, 92, 68), (82, 166, 118), (242, 220, 128)),
    "ritual_attraction": ((96, 92, 108), (168, 120, 226), (232, 192, 255)),
    "ritual_detection": ((94, 96, 108), (238, 202, 74), (255, 244, 178)),
    "ritual_pollination": ((114, 98, 74), (240, 198, 62), (138, 212, 98)),
    "ritual_repulsion": ((92, 104, 114), (118, 214, 232), (222, 248, 255)),
    "ritual_squirrels": ((124, 96, 70), (226, 148, 64), (252, 216, 134)),
    "ritual_tesla_coil": ((88, 92, 112), (112, 202, 255), (255, 242, 122)),
}


def encode_rgba_png(width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> bytes:
    """Encode an RGBA pixel list into a clean-room PNG using stdlib only."""
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        row_start = y * width
        for r, g, b, a in pixels[row_start : row_start + width]:
            raw.extend((r, g, b, a))

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=9)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")


def write_png(path: Path, pixels: list[tuple[int, int, int, int]], size: int = 16) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(encode_rgba_png(size, size, pixels))


def shade(rgb: tuple[int, int, int], delta: int, alpha: int = 255) -> tuple[int, int, int, int]:
    return (
        max(0, min(255, rgb[0] + delta)),
        max(0, min(255, rgb[1] + delta)),
        max(0, min(255, rgb[2] + delta)),
        alpha,
    )


def make_turret_texture(base: tuple[int, int, int], accent: tuple[int, int, int], glow: tuple[int, int, int]) -> list[tuple[int, int, int, int]]:
    """Procedural 16x16 stylized arcane turret block face."""
    px: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            border = x in (0, 15) or y in (0, 15)
            trim = x in (1, 14) or y in (1, 14)
            cx = abs(x - 7.5)
            cy = abs(y - 7.5)
            dist = cx + cy
            diag = abs(cx - cy) < 1.0
            if border:
                px.append(shade(base, -26))
            elif trim:
                px.append(shade(accent, -16 if (x + y) % 2 == 0 else 8))
            elif dist <= 2.2:
                px.append(shade(glow, 12 if dist <= 1.1 else -10))
            elif dist <= 4.2 or (diag and max(cx, cy) <= 5.5):
                px.append(shade(accent, 14 if (x + y) % 2 == 0 else -8))
            else:
                grain = ((x * 13 + y * 29) % 11) - 5
                px.append(shade(base, grain * 2))
    return px


def make_essence_texture() -> list[tuple[int, int, int, int]]:
    """Procedural 16x16 Anima Essence orb sprite."""
    px: list[tuple[int, int, int, int]] = []
    outer = (88, 56, 138)
    mid = (168, 92, 224)
    inner = (232, 186, 255)
    core = (255, 240, 255)
    for y in range(16):
        for x in range(16):
            dx = x - 7.5
            dy = y - 7.5
            r2 = dx * dx + dy * dy
            wisp = (x in (5, 10) and y == 3) or (x in (3, 12) and y == 8) or (x == 8 and y == 13)
            if r2 <= 3.0:
                px.append(shade(core, 0))
            elif r2 <= 9.0:
                px.append(shade(inner, -12 if (x + y) % 2 else 0))
            elif r2 <= 18.0:
                px.append(shade(mid, -10 if dx + dy > 0 else 10))
            elif r2 <= 25.0:
                px.append(shade(outer, -14 if dy > 0 else 6))
            elif wisp:
                px.append(shade(inner, -18, 220))
            else:
                px.append((0, 0, 0, 0))
    return px


def make_ritual_tablet_texture(
    body: tuple[int, int, int],
    rune: tuple[int, int, int],
    accent: tuple[int, int, int],
) -> list[tuple[int, int, int, int]]:
    """Procedural 16x16 carved ritual tablet icon."""
    px: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            in_x = 3 <= x <= 12
            in_y = 2 <= y <= 13
            corner = (x in (3, 12)) and (y in (2, 13))
            if not (in_x and in_y) or corner:
                px.append((0, 0, 0, 0))
                continue
            edge = x in (3, 12) or y in (2, 13)
            inlay = (x in (5, 10) and 4 <= y <= 11) or (y in (4, 11) and 5 <= x <= 10)
            center = 7 <= x <= 8 and 7 <= y <= 8
            cross = (x in (7, 8) and 5 <= y <= 10) or (y in (7, 8) and 5 <= x <= 10)
            if edge:
                px.append(shade(body, -28 if (x == 12 or y == 13) else 10))
            elif center:
                px.append(shade(accent, 10))
            elif cross:
                px.append(shade(rune, 16))
            elif inlay:
                px.append(shade(rune, -18))
            else:
                grain = ((x * 17 + y * 23) % 9) - 4
                px.append(shade(body, grain * 2))
    return px


def write_loot_tables() -> None:
    """Write MC 26.4.1 schema-compliant block loot tables for all 31 blocks."""
    loot_dir = DATA_DIR / "loot_table" / "blocks"

    def simple_drop(block_id: str, item_id: str) -> None:
        cc.write_json(
            loot_dir / f"{block_id}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": item_id}],
                    }
                ],
                "random_sequence": f"ars_elemental:blocks/{block_id}",
            },
        )

    for block_id, _tmpl, _props in BLOCKS:
        if block_id == "mermaid_rock":
            simple_drop(block_id, "minecraft:prismarine")
        elif block_id in ("arc_prism", "homing_prism"):
            simple_drop(block_id, "ars_elemental:advanced_prism")
        elif block_id in ("source_vines", "source_vines_plant"):
            simple_drop(block_id, "minecraft:air")
        elif block_id in ("potted_sparkflower", "potted_yellow_archwood_sapling"):
            plant = "ars_elemental:sparkflower" if block_id == "potted_sparkflower" else "ars_elemental:yellow_archwood_sapling"
            cc.write_json(
                loot_dir / f"{block_id}.json",
                {
                    "type": "minecraft:block",
                    "pools": [
                        {
                            "rolls": 1,
                            "condition": {"type": "minecraft:survives_explosion"},
                            "entries": [{"type": "minecraft:item", "name": "minecraft:flower_pot"}],
                        },
                        {
                            "rolls": 1,
                            "condition": {"type": "minecraft:survives_explosion"},
                            "entries": [{"type": "minecraft:item", "name": plant}],
                        },
                    ],
                    "random_sequence": f"ars_elemental:blocks/{block_id}",
                },
            )
        elif block_id == "flashpine_pod":
            cc.write_json(
                loot_dir / "flashpine_pod.json",
                {
                    "type": "minecraft:block",
                    "pools": [
                        {
                            "rolls": 1,
                            "entries": [
                                {
                                    "type": "minecraft:item",
                                    "name": "ars_elemental:flashpine_pod",
                                    "modifier": [
                                        {
                                            "type": "minecraft:set_count",
                                            "condition": {
                                                "type": "minecraft:match_block",
                                                "blocks": "ars_elemental:flashpine_pod",
                                                "state": {"age": "2"},
                                            },
                                            "count": 3,
                                        },
                                        {"type": "minecraft:explosion_decay"},
                                    ],
                                }
                            ],
                        }
                    ],
                    "random_sequence": "ars_elemental:blocks/flashpine_pod",
                },
            )
        elif block_id == "yellow_archwood_leaves":
            shear_or_silk = {
                "type": "minecraft:any_of",
                "terms": [
                    "minecraft:tool/can_shear",
                    "minecraft:tool/can_silk_touch",
                ],
            }
            cc.write_json(
                loot_dir / "yellow_archwood_leaves.json",
                {
                    "type": "minecraft:block",
                    "pools": [
                        {
                            "rolls": 1,
                            "entries": [
                                {
                                    "type": "minecraft:alternatives",
                                    "children": [
                                        {
                                            "type": "minecraft:item",
                                            "condition": shear_or_silk,
                                            "name": "ars_elemental:yellow_archwood_leaves",
                                        },
                                        {
                                            "type": "minecraft:item",
                                            "condition": {
                                                "type": "minecraft:all_of",
                                                "terms": [
                                                    {"type": "minecraft:survives_explosion"},
                                                    {
                                                        "type": "minecraft:table_bonus",
                                                        "chances": [0.05, 0.0625, 0.083333336, 0.1],
                                                        "enchantment": "minecraft:fortune",
                                                    },
                                                ],
                                            },
                                            "name": "ars_elemental:yellow_archwood_sapling",
                                        },
                                    ],
                                }
                            ],
                        },
                        {
                            "rolls": 1,
                            "condition": {"type": "minecraft:inverted", "term": shear_or_silk},
                            "entries": [
                                {
                                    "type": "minecraft:item",
                                    "condition": {
                                        "type": "minecraft:table_bonus",
                                        "chances": [0.02, 0.022222223, 0.025, 0.033333335, 0.1],
                                        "enchantment": "minecraft:fortune",
                                    },
                                    "modifier": [
                                        {
                                            "type": "minecraft:set_count",
                                            "count": {"type": "minecraft:uniform", "min": 1, "max": 2},
                                        },
                                        {"type": "minecraft:explosion_decay"},
                                    ],
                                    "name": "minecraft:stick",
                                }
                            ],
                        },
                    ],
                    "random_sequence": "ars_elemental:blocks/yellow_archwood_leaves",
                },
            )
        else:
            simple_drop(block_id, f"ars_elemental:{block_id}")


def write_recipes() -> None:
    """Write standalone MC 26.4.1 crafting recipes (no unresolved ars_nouveau or #c: refs)."""
    rec_dir = DATA_DIR / "recipe"
    cc.write_json(
        rec_dir / "alt_blossom.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": ["ars_elemental:spore_blossom_up"],
            "result": {"id": "minecraft:spore_blossom", "count": 1},
        },
    )
    cc.write_json(
        rec_dir / "spore_blossom_up.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": ["minecraft:spore_blossom"],
            "result": {"id": "ars_elemental:spore_blossom_up", "count": 1},
        },
    )
    cc.write_json(
        rec_dir / "sparkflower_to_glowstone.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": ["ars_elemental:sparkflower"],
            "result": {"id": "minecraft:glowstone_dust", "count": 1},
        },
    )
    cc.write_json(
        rec_dir / "yellow_archwood.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "group": "bark",
            "pattern": ["xx", "xx"],
            "key": {"x": "ars_elemental:yellow_archwood_log"},
            "result": {"id": "ars_elemental:yellow_archwood", "count": 3},
        },
    )
    cc.write_json(
        rec_dir / "stripped_yellow_archwood.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "group": "bark",
            "pattern": ["##", "##"],
            "key": {"#": "ars_elemental:stripped_yellow_archwood_log"},
            "result": {"id": "ars_elemental:stripped_yellow_archwood", "count": 3},
        },
    )


def write_tags() -> None:
    """Write standard vanilla block tags for Ars Elemental blocks."""
    tb = MC_DATA_DIR / "tags" / "block"
    logs = [
        "ars_elemental:yellow_archwood_log",
        "ars_elemental:yellow_archwood",
        "ars_elemental:stripped_yellow_archwood_log",
        "ars_elemental:stripped_yellow_archwood",
    ]
    cc.write_json(tb / "logs.json", {"replace": False, "values": logs})
    cc.write_json(tb / "logs_that_burn.json", {"replace": False, "values": logs})
    cc.write_json(tb / "leaves.json", {"replace": False, "values": ["ars_elemental:yellow_archwood_leaves"]})
    cc.write_json(tb / "saplings.json", {"replace": False, "values": ["ars_elemental:yellow_archwood_sapling"]})
    cc.write_json(tb / "small_flowers.json", {"replace": False, "values": ["ars_elemental:sparkflower"]})
    cc.write_json(
        tb / "mineable" / "axe.json",
        {"replace": False, "values": logs + ["ars_elemental:flashpine_pod"]},
    )
    cc.write_json(
        tb / "mineable" / "pickaxe.json",
        {
            "replace": False,
            "values": [
                "ars_elemental:advanced_prism",
                "ars_elemental:arc_prism",
                "ars_elemental:homing_prism",
                "ars_elemental:air_relay",
                "ars_elemental:earth_relay",
                "ars_elemental:fire_relay",
                "ars_elemental:water_relay",
                "ars_elemental:air_turret",
                "ars_elemental:earth_turret",
                "ars_elemental:fire_turret",
                "ars_elemental:manipulation_turret",
                "ars_elemental:water_turret",
                "ars_elemental:air_upstream",
                "ars_elemental:magma_upstream",
                "ars_elemental:water_upstream",
                "ars_elemental:everfull_urn",
                "ars_elemental:mermaid_rock",
                "ars_elemental:spell_mirror",
            ],
        },
    )


def write_assets() -> None:
    """Write clean-room items/*.json, blockstate/model overrides, procedural PNGs, and missing lang key."""
    # 1. Procedural 16x16 PNGs for missing external sprites (zero upstream bytes)
    for tname, (base, accent, glow) in TURRETS.items():
        write_png(ASSETS_DIR / "textures" / "block" / f"{tname}.png", make_turret_texture(base, accent, glow))

    write_png(ASSETS_DIR / "textures" / "item" / "anima_essence.png", make_essence_texture())

    for rname, (body, rune, accent) in RITUAL_COLORS.items():
        write_png(
            ASSETS_DIR / "textures" / "item" / f"{rname}.png",
            make_ritual_tablet_texture(body, rune, accent),
        )

    # 2. Clean-room blockstate overrides matching declared templates & fixing ars_nouveau:block/empty
    for bid in ("advanced_prism", "arc_prism", "homing_prism", "everfull_urn", "spell_mirror", "mermaid_rock"):
        cc.write_json(
            ASSETS_DIR / "blockstates" / f"{bid}.json",
            {"variants": {"": {"model": f"ars_elemental:block/{bid}"}}},
        )

    # 3. Clean-room block model overrides (fixing ars_nouveau:* refs and builtin/entity blocks)
    cc.write_json(
        ASSETS_DIR / "models" / "block" / "advanced_prism.json",
        {
            "parent": "minecraft:block/cube_all",
            "textures": {"all": "ars_elemental:block/spell_prism_base"},
        },
    )
    for relay in RELAYS:
        cc.write_json(
            ASSETS_DIR / "models" / "block" / f"{relay}.json",
            {
                "parent": "minecraft:block/cube_all",
                "textures": {"all": f"ars_elemental:block/{relay}"},
            },
        )
    for turret in TURRETS:
        cc.write_json(
            ASSETS_DIR / "models" / "block" / f"{turret}.json",
            {
                "parent": "minecraft:block/cube_all",
                "textures": {"all": f"ars_elemental:block/{turret}"},
            },
        )
    for idx in ("", "_1", "_2", "_3"):
        cc.write_json(
            ASSETS_DIR / "models" / "block" / "archwood" / f"stripped_yellow_archwood_log{idx}.json",
            {
                "parent": "minecraft:block/cube_column",
                "textures": {
                    "end": "ars_elemental:block/stripped_archwood_log_top",
                    "side": f"ars_elemental:block/stripped_yellow_archwood_log{idx}",
                },
            },
        )
        cc.write_json(
            ASSETS_DIR / "models" / "block" / "archwood" / f"stripped_yellow_archwood_log_horizontal{idx}.json",
            {
                "parent": "minecraft:block/cube_column_horizontal",
                "textures": {
                    "end": "ars_elemental:block/stripped_archwood_log_top",
                    "side": f"ars_elemental:block/stripped_yellow_archwood_log{idx}",
                },
            },
        )

    # 4. Clean-room item model overrides (fixing sauce:*, ars_nouveau:*, and builtin/entity spell_horn)
    for iid in ["anima_essence", "spell_horn", *RITUAL_COLORS.keys()]:
        cc.write_json(
            ASSETS_DIR / "models" / "item" / f"{iid}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"ars_elemental:item/{iid}"},
            },
        )

    # 5. MC 26.4.1 items/*.json for ALL 127 declared items (26 block-items + 101 standalone items)
    block_model_items = {"source_vines", "advanced_prism", *RELAYS, *TURRETS}
    for block_id, _tmpl, _props in BLOCKS:
        if block_id in NO_ITEM_BLOCKS:
            continue
        mref = f"ars_elemental:block/{block_id}" if block_id in block_model_items else f"ars_elemental:item/{block_id}"
        cc.write_json(
            ASSETS_DIR / "items" / f"{block_id}.json",
            {"model": {"type": "minecraft:model", "model": mref}},
        )
    for item_id, _tmpl in ITEMS:
        cc.write_json(
            ASSETS_DIR / "items" / f"{item_id}.json",
            {"model": {"type": "minecraft:model", "model": f"ars_elemental:item/{item_id}"}},
        )

    # 6. Do NOT write mod/assets/ars_elemental/lang/en_us.json — Horizon overrides lang
    # files whole-file (not per-key), so a partial mod en_us.json would shadow all 668
    # upstream jar keys. Letting [[jar]] provide assets/ars_elemental/lang/en_us.json
    # preserves 126/127 item & block names cleanly with zero ARR leaks.


def main() -> None:
    # Clean & regenerate mod/assets (strictly clean-room overrides + procedural PNGs)
    assets_root = MOD_DIR / "assets"
    if assets_root.exists():
        for child in assets_root.iterdir():
            if child.name == ".gitkeep":
                continue
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    assets_root.mkdir(parents=True, exist_ok=True)

    # Clean & regenerate mod/data/ars_elemental and mod/data/minecraft cleanly
    for d in (DATA_DIR, MC_DATA_DIR):
        if d.exists():
            shutil.rmtree(d)
        d.mkdir(parents=True, exist_ok=True)

    for block_id, template, props in BLOCKS:
        decl = {
            "template": template,
            "properties": props,
            "item": block_id not in NO_ITEM_BLOCKS,
        }
        if block_id == "source_vines":
            decl["growing_plant"] = {
                "head": "ars_elemental:source_vines",
                "body": "ars_elemental:source_vines_plant",
                "direction": "down",
                "kelp": False,
            }
        cc.write_json(DATA_DIR / "horizon" / "block" / f"{block_id}.json", decl)

    for item_id, template in ITEMS:
        cc.write_json(DATA_DIR / "horizon" / "item" / f"{item_id}.json", {"template": template})

    for eff in MOB_EFFECTS:
        decl: dict = {"category": eff["category"], "color": eff["color"]}
        if "attribute_modifiers" in eff:
            decl["attribute_modifiers"] = eff["attribute_modifiers"]
        cc.write_json(DATA_DIR / "horizon" / "mob_effect" / f"{eff['id']}.json", decl)

    for dt in DAMAGE_TYPES:
        msg_id = "cut" if dt == "beheading" else dt
        cc.write_json(
            DATA_DIR / "damage_type" / f"{dt}.json",
            {
                "exhaustion": 0.1,
                "message_id": msg_id,
                "scaling": "when_caused_by_living_non_player",
            },
        )

    # Creative tab exposing all 127 declared Ars Elemental items
    block_item_ids = [f"ars_elemental:{b}" for b, _, _ in BLOCKS if b not in NO_ITEM_BLOCKS]
    standalone_item_ids = [f"ars_elemental:{i}" for i, _ in ITEMS]
    cc.write_json(
        DATA_DIR / "horizon" / "creative_tab" / "general.json",
        {
            "title": "Ars Elemental",
            "icon": "ars_elemental:fire_focus",
            "items": standalone_item_ids + block_item_ids,
        },
    )

    write_loot_tables()
    write_recipes()
    write_tags()
    write_assets()

    print(
        f"[ARR_USE_JAR] Generated clean-room Horizon declarations + overrides: "
        f"blocks={len(BLOCKS)} block_items={len(block_item_ids)} items={len(ITEMS)} "
        f"total_items={len(block_item_ids) + len(ITEMS)} mob_effects={len(MOB_EFFECTS)} "
        f"damage_types={len(DAMAGE_TYPES)} loot_tables={len(BLOCKS)} recipes=5 "
        f"procedural_pngs={len(TURRETS) + 1 + len(RITUAL_COLORS)}"
    )


if __name__ == "__main__":
    main()
