#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations, data, and procedural assets for Ars Technica.

Asset policy: ARR_USE_JAR
- NEVER reads or copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Upstream jar (`ars_technica-1.21.1-2.7.6.jar`, SHA-512 `5b2e8f46...`) is CurseForge-only (not on
  Modrinth), so `[[jar]]` in `horizon-mod.toml` pins the exact CurseForge CDN URL (`files/7642/730`)
  and SHA-512 for `ARR_USE_JAR` layering via `cargo-horizon-mod`.
- Generates 100% clean-room procedural 16x16 PNG textures, blockstates, models, 26.4.1 item
  definitions, and clean-room en_us.json alongside verified Horizon 26.4.1 data definitions
  matching bytecode from `ars_technica-1.21.1-2.7.6.jar` (`BlockRegistry`, `ATMaterials`,
  `ItemRegistry`, `GlyphRegistry`).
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
NS = "ars_technica"

# Exact block hardness/resistance/sound from BlockRegistry bytecode:
# strength(1.5f, 6.0f), SoundType.STONE, MapColor.COLOR_PURPLE, NoteBlockInstrument.BASEDRUM.
# IMPORTANT: "sounds" MUST be a real block ID, never a sound-group name.
BLOCKS: dict[str, dict] = {
    "source_motor": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:stone",
            "requires_tool": False,
            "occludes": True,
        },
    },
    "precise_relay": {
        "template": "minecraft:amethyst_block",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:stone",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "transmutation_turret": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:stone",
            "requires_tool": False,
            "occludes": False,
        },
    },
}


def armor_spec(
    template: str,
    slot: str,
    modifier_slot_name: str,
    max_damage: int,
    armor: float,
    toughness: float,
    knockback_resistance: float,
    enchantability: int,
) -> dict:
    """Build exact Horizon 26.4.1 armor item declaration matching ATMaterials bytecode."""
    modifiers: list[dict] = [
        {
            "type": "minecraft:armor",
            "id": f"minecraft:armor.{modifier_slot_name}",
            "amount": armor,
            "operation": "add_value",
            "slot": slot,
        }
    ]
    if toughness > 0.0:
        modifiers.append(
            {
                "type": "minecraft:armor_toughness",
                "id": f"minecraft:armor.{modifier_slot_name}",
                "amount": toughness,
                "operation": "add_value",
                "slot": slot,
            }
        )
    if knockback_resistance > 0.0:
        modifiers.append(
            {
                "type": "minecraft:knockback_resistance",
                "id": f"minecraft:armor.{modifier_slot_name}",
                "amount": knockback_resistance,
                "operation": "add_value",
                "slot": slot,
            }
        )
    return {
        "template": template,
        "max_stack_size": 1,
        "rarity": "epic",
        "components": {
            "minecraft:max_damage": max_damage,
            "minecraft:enchantable": {"value": enchantability},
            "minecraft:attribute_modifiers": modifiers,
            "minecraft:equippable": {
                "slot": slot,
                "equip_sound": "minecraft:item.armor.equip_netherite",
            },
        },
    }


# Exact standalone items from ItemRegistry & ATMaterials (durability multiplier = 30).
# Vanilla base durabilities: helmet=11 (330), chestplate=16 (480), leggings=15 (450), boots=13 (390).
# ATMaterials verified via javap:
#   techno_light  (Artificer):    prot [2, 6, 5, 2], toughness 1.0, kb 0.0,  ench 50, rarity EPIC
#   techno        (Technomancer): prot [3, 8, 6, 3], toughness 2.0, kb 0.0,  ench 40, rarity EPIC
#   techno_heavy  (Machinaguard): prot [4, 10, 7, 4], toughness 4.0, kb 0.05, ench 30, rarity EPIC
ITEMS: dict[str, dict] = {
    # Medium Technomancer armor
    "technomancer_helmet": armor_spec("minecraft:diamond_helmet", "head", "helmet", 330, 3.0, 2.0, 0.0, 40),
    "technomancer_chestplate": armor_spec("minecraft:diamond_chestplate", "chest", "chestplate", 480, 8.0, 2.0, 0.0, 40),
    "technomancer_leggings": armor_spec("minecraft:diamond_leggings", "legs", "leggings", 450, 6.0, 2.0, 0.0, 40),
    "technomancer_boots": armor_spec("minecraft:diamond_boots", "feet", "boots", 390, 3.0, 2.0, 0.0, 40),
    # Light Artificer armor
    "artificer_cap": armor_spec("minecraft:leather_helmet", "head", "helmet", 330, 2.0, 1.0, 0.0, 50),
    "artificer_tunic": armor_spec("minecraft:leather_chestplate", "chest", "chestplate", 480, 6.0, 1.0, 0.0, 50),
    "artificer_pants": armor_spec("minecraft:leather_leggings", "legs", "leggings", 450, 5.0, 1.0, 0.0, 50),
    "artificer_shoes": armor_spec("minecraft:leather_boots", "feet", "boots", 390, 2.0, 1.0, 0.0, 50),
    # Heavy Machinaguard armor
    "machinaguard_helmet": armor_spec("minecraft:netherite_helmet", "head", "helmet", 330, 4.0, 4.0, 0.05, 30),
    "machinaguard_chestplate": armor_spec("minecraft:netherite_chestplate", "chest", "chestplate", 480, 10.0, 4.0, 0.05, 30),
    "machinaguard_leggings": armor_spec("minecraft:netherite_leggings", "legs", "leggings", 450, 7.0, 4.0, 0.05, 30),
    "machinaguard_boots": armor_spec("minecraft:netherite_boots", "feet", "boots", 390, 4.0, 4.0, 0.05, 30),
    # Tools, curios, materials, experience gems, music discs
    "runic_spanner": {
        "template": "minecraft:stick",
        "max_stack_size": 1,
        "rarity": "uncommon",
    },
    "spy_monocle": {
        "template": "minecraft:spyglass",
        "max_stack_size": 1,
        "rarity": "uncommon",
    },
    "transmutation_focus": {
        "template": "minecraft:amethyst_shard",
        "max_stack_size": 1,
        "rarity": "rare",
    },
    "thread_pressure": {
        "template": "minecraft:string",
        "max_stack_size": 64,
    },
    "mark_of_technomancy": {
        "template": "minecraft:gold_nugget",
        "max_stack_size": 64,
        "rarity": "uncommon",
    },
    "calibrated_precision_mechanism": {
        "template": "minecraft:clock",
        "max_stack_size": 64,
        "rarity": "rare",
    },
    "giant_experience_gem": {
        "template": "minecraft:emerald_block",
        "max_stack_size": 64,
        "rarity": "uncommon",
    },
    "gargantuan_experience_gem": {
        "template": "minecraft:emerald_block",
        "max_stack_size": 64,
        "rarity": "rare",
    },
    "blank_disc": {
        "template": "minecraft:music_disc_13",
        "max_stack_size": 1,
    },
    "pocket_factory": {
        "template": "minecraft:music_disc_cat",
        "max_stack_size": 1,
        "rarity": "rare",
        "components": {
            "minecraft:jukebox_playable": f"{NS}:pocket_factory",
        },
    },
}

# 11 Glyphs from GlyphRegistry: (id, rarity, display_name)
GLYPHS: list[tuple[str, str, str]] = [
    ("glyph_apply", "common", "Glyph of Apply"),
    ("glyph_carve", "common", "Glyph of Carve"),
    ("glyph_fuse", "common", "Glyph of Fuse"),
    ("glyph_insert", "common", "Glyph of Insert"),
    ("glyph_obliterate", "rare", "Glyph of Obliterate"),
    ("glyph_pack", "common", "Glyph of Pack"),
    ("glyph_polish", "uncommon", "Glyph of Polish"),
    ("glyph_press", "uncommon", "Glyph of Press"),
    ("glyph_superheat", "rare", "Glyph of Superheat"),
    ("glyph_telefeast", "uncommon", "Glyph of Telefeast"),
    ("glyph_whirl", "uncommon", "Glyph of Whirl"),
]

# Clean-room English display names (authored independently; NOT read from upstream lang).
CLEAN_ROOM_LANG: dict[str, str] = {
    f"itemGroup.{NS}": "Ars Technica",
    f"block.{NS}.source_motor": "Source Motor",
    f"block.{NS}.precise_relay": "Precise Relay",
    f"block.{NS}.transmutation_turret": "Transmutation Turret",
    f"item.{NS}.transmutation_turret": "Transmutation Turret",
    f"item.{NS}.technomancer_helmet": "Technomancer Helmet",
    f"item.{NS}.technomancer_chestplate": "Technomancer Chestplate",
    f"item.{NS}.technomancer_leggings": "Technomancer Leggings",
    f"item.{NS}.technomancer_boots": "Technomancer Boots",
    f"item.{NS}.artificer_cap": "Artificer Cap",
    f"item.{NS}.artificer_tunic": "Artificer Tunic",
    f"item.{NS}.artificer_pants": "Artificer Pants",
    f"item.{NS}.artificer_shoes": "Artificer Shoes",
    f"item.{NS}.machinaguard_helmet": "Machinaguard Helmet",
    f"item.{NS}.machinaguard_chestplate": "Machinaguard Chestplate",
    f"item.{NS}.machinaguard_leggings": "Machinaguard Leggings",
    f"item.{NS}.machinaguard_boots": "Machinaguard Boots",
    f"item.{NS}.runic_spanner": "Arcane Wrench",
    f"item.{NS}.spy_monocle": "Spy Monocle",
    f"item.{NS}.spy_monocle.tooltip": "Use %s to magnify view",
    f"item.{NS}.transmutation_focus": "Focus of Transmutation",
    f"item.{NS}.thread_pressure": "Thread of Pressure",
    f"item.{NS}.mark_of_technomancy": "Mark of Technomancy",
    f"item.{NS}.calibrated_precision_mechanism": "Calibrated Precision Mechanism",
    f"item.{NS}.giant_experience_gem": "Giant Experience Gem",
    f"item.{NS}.gargantuan_experience_gem": "Gargantuan Experience Gem",
    f"item.{NS}.blank_disc": "Blank Disc",
    f"item.{NS}.pocket_factory": "Music Disc (Pocket Factory)",
    f"item.{NS}.pocket_factory.desc": "Pocket Factory (clean-room placeholder audio)",
    **{f"item.{NS}.{gid}": name for gid, _, name in GLYPHS},
}

RGBA = tuple[int, int, int, int]
TRANSPARENT: RGBA = (0, 0, 0, 0)


def write_png(path: Path, pixels: list[list[RGBA]]) -> None:
    """Write a minimal RGBA PNG using only stdlib zlib + struct."""
    height = len(pixels)
    width = len(pixels[0])
    raw = bytearray()
    for row in pixels:
        raw.append(0)  # filter type 0 (None)
        for r, g, b, a in row:
            raw.extend((r, g, b, a))

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def blank_canvas(size: int = 16) -> list[list[RGBA]]:
    return [[TRANSPARENT for _ in range(size)] for _ in range(size)]


def paint_rect(px: list[list[RGBA]], x0: int, y0: int, x1: int, y1: int, color: RGBA) -> None:
    for y in range(max(0, y0), min(len(px), y1)):
        for x in range(max(0, x0), min(len(px[0]), x1)):
            px[y][x] = color


def paint_block_texture(kind: str) -> list[list[RGBA]]:
    px = blank_canvas(16)
    brass = (196, 152, 68, 255)
    brass_dk = (128, 92, 34, 255)
    slate = (52, 50, 66, 255)
    violet = (168, 92, 232, 255)
    violet_hi = (222, 178, 255, 255)
    paint_rect(px, 0, 0, 16, 16, slate)
    # Brass beveled border
    paint_rect(px, 0, 0, 16, 2, brass)
    paint_rect(px, 0, 14, 16, 16, brass_dk)
    paint_rect(px, 0, 0, 2, 16, brass)
    paint_rect(px, 14, 0, 16, 16, brass_dk)
    if kind == "source_motor":
        # Corner rivets + glowing central arcane coil
        for rx, ry in [(2, 2), (13, 2), (2, 13), (13, 13)]:
            px[ry][rx] = (232, 198, 108, 255)
        paint_rect(px, 4, 4, 12, 12, (74, 44, 106, 255))
        paint_rect(px, 5, 5, 11, 11, violet)
        paint_rect(px, 6, 6, 10, 10, violet_hi)
        paint_rect(px, 7, 2, 9, 5, brass)
        paint_rect(px, 7, 11, 9, 14, brass_dk)
        paint_rect(px, 2, 7, 5, 9, brass)
        paint_rect(px, 11, 7, 14, 9, brass_dk)
    elif kind == "precise_relay":
        # Diamond crystal relay
        for y in range(3, 13):
            for x in range(3, 13):
                dist = abs(x - 7.5) + abs(y - 7.5)
                if dist <= 2.2:
                    px[y][x] = violet_hi
                elif dist <= 4.2:
                    px[y][x] = violet
                elif dist <= 5.2:
                    px[y][x] = (92, 56, 132, 255)
    else:  # transmutation_turret
        # Octagonal barrel + gold aperture
        paint_rect(px, 3, 3, 13, 13, (68, 56, 92, 255))
        paint_rect(px, 4, 4, 12, 12, brass_dk)
        paint_rect(px, 5, 5, 11, 11, (38, 28, 52, 255))
        paint_rect(px, 6, 6, 10, 10, violet)
        paint_rect(px, 7, 7, 9, 9, violet_hi)
    return px


def paint_armor_icon(slot: str, primary: RGBA, trim: RGBA, dark: RGBA) -> list[list[RGBA]]:
    px = blank_canvas(16)
    if slot == "helmet":
        paint_rect(px, 3, 3, 13, 10, primary)
        paint_rect(px, 3, 3, 13, 5, trim)
        paint_rect(px, 4, 8, 12, 10, dark)
        paint_rect(px, 6, 6, 10, 8, (186, 138, 255, 255))
    elif slot == "chest":
        paint_rect(px, 2, 3, 14, 7, primary)
        paint_rect(px, 4, 6, 12, 14, primary)
        paint_rect(px, 6, 4, 10, 12, trim)
        paint_rect(px, 2, 3, 5, 5, dark)
        paint_rect(px, 11, 3, 14, 5, dark)
        paint_rect(px, 7, 6, 9, 8, (206, 148, 255, 255))
    elif slot == "legs":
        paint_rect(px, 3, 2, 13, 6, primary)
        paint_rect(px, 3, 2, 13, 4, trim)
        paint_rect(px, 3, 6, 7, 14, primary)
        paint_rect(px, 9, 6, 13, 14, primary)
        paint_rect(px, 3, 12, 7, 14, dark)
        paint_rect(px, 9, 12, 13, 14, dark)
    else:  # feet
        paint_rect(px, 2, 7, 7, 13, primary)
        paint_rect(px, 9, 7, 14, 13, primary)
        paint_rect(px, 2, 11, 7, 13, dark)
        paint_rect(px, 9, 11, 14, 13, dark)
        paint_rect(px, 3, 7, 6, 9, trim)
        paint_rect(px, 10, 7, 13, 9, trim)
    return px


def paint_glyph_icon(idx: int) -> list[list[RGBA]]:
    px = blank_canvas(16)
    parchment = (232, 222, 198, 255)
    edge = (146, 124, 92, 255)
    palette = [
        (168, 88, 232, 255),
        (96, 176, 228, 255),
        (224, 124, 62, 255),
        (124, 204, 118, 255),
    ]
    ink = palette[idx % len(palette)]
    paint_rect(px, 2, 2, 14, 14, parchment)
    paint_rect(px, 2, 2, 14, 3, edge)
    paint_rect(px, 2, 13, 14, 14, edge)
    paint_rect(px, 2, 2, 3, 14, edge)
    paint_rect(px, 13, 2, 14, 14, edge)
    # Distinct simple symmetric rune per glyph index
    if idx % 3 == 0:
        paint_rect(px, 7, 4, 9, 12, ink)
        paint_rect(px, 4, 7, 12, 9, ink)
    elif idx % 3 == 1:
        paint_rect(px, 5, 5, 11, 11, ink)
        paint_rect(px, 6, 6, 10, 10, parchment)
        paint_rect(px, 7, 7, 9, 9, ink)
    else:
        for i in range(4, 12):
            px[i][i] = ink
            px[i][15 - i] = ink
    px[4 + (idx % 3)][7] = (255, 220, 120, 255)
    return px


def paint_misc_item(item_id: str) -> list[list[RGBA]]:
    px = blank_canvas(16)
    brass = (206, 160, 72, 255)
    brass_dk = (128, 92, 34, 255)
    violet = (176, 98, 240, 255)
    violet_hi = (228, 188, 255, 255)
    emerald = (64, 204, 124, 255)
    emerald_hi = (164, 248, 196, 255)

    if item_id == "runic_spanner":
        for i in range(3, 12):
            px[15 - i][i] = brass_dk
            px[14 - i][i] = brass
        paint_rect(px, 9, 2, 14, 7, brass)
        paint_rect(px, 11, 4, 13, 6, TRANSPARENT)
        paint_rect(px, 2, 11, 5, 14, violet)
    elif item_id == "spy_monocle":
        paint_rect(px, 4, 4, 12, 12, brass)
        paint_rect(px, 5, 5, 11, 11, (148, 212, 246, 255))
        paint_rect(px, 6, 6, 8, 8, (228, 248, 255, 255))
        paint_rect(px, 11, 11, 14, 14, brass_dk)
    elif item_id == "transmutation_focus":
        for y in range(3, 13):
            for x in range(3, 13):
                d = abs(x - 7.5) + abs(y - 7.5)
                if d <= 2.2:
                    px[y][x] = violet_hi
                elif d <= 4.0:
                    px[y][x] = violet
                elif d <= 5.0:
                    px[y][x] = brass
    elif item_id == "thread_pressure":
        for y in range(3, 13):
            x = 7 + (1 if (y // 2) % 2 == 0 else -1)
            px[y][x] = (212, 224, 232, 255)
            px[y][x + 1] = brass
    elif item_id == "mark_of_technomancy":
        paint_rect(px, 4, 4, 12, 12, brass)
        paint_rect(px, 5, 5, 11, 11, violet)
        paint_rect(px, 7, 3, 9, 13, brass_dk)
        paint_rect(px, 3, 7, 13, 9, brass_dk)
    elif item_id == "calibrated_precision_mechanism":
        paint_rect(px, 3, 3, 13, 13, brass_dk)
        paint_rect(px, 4, 4, 12, 12, brass)
        paint_rect(px, 6, 6, 10, 10, violet)
        paint_rect(px, 7, 7, 9, 9, violet_hi)
    elif item_id in ("giant_experience_gem", "gargantuan_experience_gem"):
        core = violet_hi if item_id == "gargantuan_experience_gem" else emerald_hi
        body = violet if item_id == "gargantuan_experience_gem" else emerald
        rim = brass if item_id == "gargantuan_experience_gem" else (28, 126, 72, 255)
        for y in range(2, 14):
            for x in range(2, 14):
                d = abs(x - 7.5) + abs(y - 7.5)
                if d <= 2.3:
                    px[y][x] = core
                elif d <= 4.3:
                    px[y][x] = body
                elif d <= 5.5:
                    px[y][x] = rim
    else:  # blank_disc, pocket_factory
        ring = (62, 62, 74, 255)
        label = (188, 188, 198, 255) if item_id == "blank_disc" else violet
        for y in range(3, 13):
            for x in range(3, 13):
                d = (x - 7.5) ** 2 + (y - 7.5) ** 2
                if d <= 2.5:
                    px[y][x] = TRANSPARENT
                elif d <= 8.5:
                    px[y][x] = label
                elif d <= 25.0:
                    px[y][x] = ring
        if item_id == "pocket_factory":
            px[6][6] = brass
            px[9][9] = brass
    return px


def clean_generated() -> None:
    for rel in [
        MOD_DIR / "data" / NS,
        MOD_DIR / "data" / "minecraft",
        MOD_DIR / "data" / "c",
        MOD_DIR / "assets" / NS,
        MOD_DIR / "assets" / "minecraft",
    ]:
        if rel.exists():
            shutil.rmtree(rel)


def write_blocks() -> None:
    for block_id, spec in BLOCKS.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", spec)
        # Horizon / MC 26.4.1 loot_table schema: int rolls, no bonus_rolls, singular condition:{type}.
        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{block_id}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{block_id}"}],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{block_id}",
            },
        )


def write_items() -> None:
    for item_id, spec in ITEMS.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json", spec)
    for glyph_id, rarity, _ in GLYPHS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{glyph_id}.json",
            {
                "template": "minecraft:paper",
                "max_stack_size": 64,
                "rarity": rarity,
            },
        )


def write_jukebox_song() -> None:
    # Clean-room jukebox metadata matching comparator_output=3 & length=153.6s.
    # Uses vanilla music_disc.cat as safe fallback audio because upstream .ogg stays in the user's jar.
    cc.write_json(
        MOD_DIR / "data" / NS / "jukebox_song" / "pocket_factory.json",
        {
            "comparator_output": 3,
            "description": {"translate": f"item.{NS}.pocket_factory.desc"},
            "length_in_seconds": 153.6,
            "sound_event": "minecraft:music_disc.cat",
        },
    )


def write_creative_tab() -> None:
    ordered_items = (
        [f"{NS}:{b}" for b in BLOCKS]
        + [f"{NS}:{i}" for i in ITEMS]
        + [f"{NS}:{g}" for g, _, _ in GLYPHS]
    )
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": "Ars Technica",
            "icon": f"{NS}:source_motor",
            "items": ordered_items,
        },
    )


def write_recipes() -> None:
    # Horizon 26.4.1 crafting recipes use bare string ingredients.
    cc.write_json(
        MOD_DIR / "data" / NS / "recipe" / "gargantuan_experience_gem.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [
                f"{NS}:giant_experience_gem",
                f"{NS}:giant_experience_gem",
                f"{NS}:giant_experience_gem",
                f"{NS}:giant_experience_gem",
            ],
            "result": {"id": f"{NS}:gargantuan_experience_gem", "count": 1},
        },
    )
    cc.write_json(
        MOD_DIR / "data" / NS / "recipe" / "giant_from_gargantuan_experience_gem.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:gargantuan_experience_gem"],
            "result": {"id": f"{NS}:giant_experience_gem", "count": 4},
        },
    )
    cc.write_json(
        MOD_DIR / "data" / NS / "recipe" / "runic_spanner_standalone.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "equipment",
            "pattern": [" I ", " AI", "S  "],
            "key": {
                "I": "minecraft:gold_ingot",
                "A": "minecraft:amethyst_shard",
                "S": "minecraft:stick",
            },
            "result": {"id": f"{NS}:runic_spanner", "count": 1},
        },
    )


def write_advancements() -> int:
    """Emit MC 26.4.1 recipe-unlock advancements for active vanilla-craftable recipes."""
    advs = [
        (
            "gargantuan_experience_gem",
            "has_giant_experience_gem",
            f"{NS}:giant_experience_gem",
            f"{NS}:gargantuan_experience_gem",
        ),
        (
            "giant_from_gargantuan_experience_gem",
            "has_gargantuan_experience_gem",
            f"{NS}:gargantuan_experience_gem",
            f"{NS}:giant_from_gargantuan_experience_gem",
        ),
    ]
    for name, criterion, item_id, recipe_id in advs:
        cc.write_json(
            MOD_DIR / "data" / NS / "advancement" / "recipes" / "misc" / f"{name}.json",
            {
                "parent": "minecraft:recipes/root",
                "criteria": {
                    criterion: {
                        "conditions": {"items": [{"items": item_id}]},
                        "trigger": "minecraft:inventory_changed",
                    },
                    "has_the_recipe": {
                        "conditions": {"recipes": [recipe_id]},
                        "trigger": "minecraft:recipe_unlocked",
                    },
                },
                "requirements": [["has_the_recipe", criterion]],
                "rewards": {"recipes": [recipe_id]},
            },
        )
    return len(advs)


def write_tags() -> int:
    head = [f"{NS}:technomancer_helmet", f"{NS}:artificer_cap", f"{NS}:machinaguard_helmet"]
    chest = [f"{NS}:technomancer_chestplate", f"{NS}:artificer_tunic", f"{NS}:machinaguard_chestplate"]
    legs = [f"{NS}:technomancer_leggings", f"{NS}:artificer_pants", f"{NS}:machinaguard_leggings"]
    feet = [f"{NS}:technomancer_boots", f"{NS}:artificer_shoes", f"{NS}:machinaguard_boots"]
    all_armor = [
        f"{NS}:technomancer_helmet",
        f"{NS}:technomancer_chestplate",
        f"{NS}:technomancer_leggings",
        f"{NS}:technomancer_boots",
        f"{NS}:artificer_cap",
        f"{NS}:artificer_tunic",
        f"{NS}:artificer_pants",
        f"{NS}:artificer_shoes",
        f"{NS}:machinaguard_helmet",
        f"{NS}:machinaguard_chestplate",
        f"{NS}:machinaguard_leggings",
        f"{NS}:machinaguard_boots",
    ]
    count = 0

    for name, values in {
        "technomancer_armor": all_armor[0:4],
        "artificer_armor": all_armor[4:8],
        "machinaguard_armor": all_armor[8:12],
        "experience_gems": [f"{NS}:giant_experience_gem", f"{NS}:gargantuan_experience_gem"],
        "glyphs": [f"{NS}:{g}" for g, _, _ in GLYPHS],
    }.items():
        cc.write_json(MOD_DIR / "data" / NS / "tags" / "item" / f"{name}.json", {"replace": False, "values": values})
        count += 1

    for name, values in {
        "head_armor": head,
        "chest_armor": chest,
        "leg_armor": legs,
        "foot_armor": feet,
        "enchantable/armor": all_armor,
        "enchantable/durability": all_armor,
        "enchantable/equippable": all_armor,
        "enchantable/head_armor": head,
        "enchantable/chest_armor": chest,
        "enchantable/leg_armor": legs,
        "enchantable/foot_armor": feet,
    }.items():
        cc.write_json(
            MOD_DIR / "data" / "minecraft" / "tags" / "item" / f"{name}.json",
            {"replace": False, "values": values},
        )
        count += 1

    for name, values in {
        "blank_music_disc": [
            f"{NS}:blank_disc",
            {"id": "etched:blank_music_disc", "required": False},
        ],
        "music_discs": [f"{NS}:pocket_factory"],
        "consumables/experience_48": [f"{NS}:giant_experience_gem"],
        "consumables/experience_192": [f"{NS}:gargantuan_experience_gem"],
    }.items():
        cc.write_json(MOD_DIR / "data" / "c" / "tags" / "item" / f"{name}.json", {"replace": False, "values": values})
        count += 1

    return count


def write_clean_room_assets() -> tuple[int, int]:
    """Generate 100% clean-room procedural textures, blockstates, models, item defs, and en_us.json."""
    assets = MOD_DIR / "assets" / NS
    tex_count = 0
    model_count = 0

    for block_id in BLOCKS:
        write_png(assets / "textures" / "block" / f"{block_id}.png", paint_block_texture(block_id))
        tex_count += 1
        cc.write_json(
            assets / "blockstates" / f"{block_id}.json",
            {"variants": {"": {"model": f"{NS}:block/{block_id}"}}},
        )
        cc.write_json(
            assets / "models" / "block" / f"{block_id}.json",
            {
                "parent": "minecraft:block/cube_all",
                "textures": {"all": f"{NS}:block/{block_id}"},
            },
        )
        cc.write_json(
            assets / "models" / "item" / f"{block_id}.json",
            {"parent": f"{NS}:block/{block_id}"},
        )
        cc.write_item_definition(MOD_DIR, NS, block_id, f"{NS}:item/{block_id}")
        model_count += 1

    armor_themes = {
        "artificer": ((194, 134, 78, 255), (108, 206, 204, 255), (112, 72, 42, 255), {
            "artificer_cap": "helmet",
            "artificer_tunic": "chest",
            "artificer_pants": "legs",
            "artificer_shoes": "feet",
        }),
        "technomancer": ((124, 76, 178, 255), (214, 170, 74, 255), (68, 40, 102, 255), {
            "technomancer_helmet": "helmet",
            "technomancer_chestplate": "chest",
            "technomancer_leggings": "legs",
            "technomancer_boots": "feet",
        }),
        "machinaguard": ((66, 68, 86, 255), (222, 182, 86, 255), (38, 40, 52, 255), {
            "machinaguard_helmet": "helmet",
            "machinaguard_chestplate": "chest",
            "machinaguard_leggings": "legs",
            "machinaguard_boots": "feet",
        }),
    }
    armor_written: set[str] = set()
    for primary, trim, dark, pieces in armor_themes.values():
        for item_id, slot in pieces.items():
            write_png(assets / "textures" / "item" / f"{item_id}.png", paint_armor_icon(slot, primary, trim, dark))
            tex_count += 1
            armor_written.add(item_id)

    for item_id in ITEMS:
        if item_id not in armor_written:
            write_png(assets / "textures" / "item" / f"{item_id}.png", paint_misc_item(item_id))
            tex_count += 1
        cc.write_json(
            assets / "models" / "item" / f"{item_id}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{item_id}"},
            },
        )
        cc.write_item_definition(MOD_DIR, NS, item_id, f"{NS}:item/{item_id}")
        model_count += 1

    for idx, (glyph_id, _, _) in enumerate(GLYPHS):
        write_png(assets / "textures" / "item" / f"{glyph_id}.png", paint_glyph_icon(idx))
        tex_count += 1
        cc.write_json(
            assets / "models" / "item" / f"{glyph_id}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{glyph_id}"},
            },
        )
        cc.write_item_definition(MOD_DIR, NS, glyph_id, f"{NS}:item/{glyph_id}")
        model_count += 1

    cc.write_json(assets / "lang" / "en_us.json", CLEAN_ROOM_LANG)

    # Horizon 0342a42 requires assets/minecraft/atlases/blocks.json to list referenced textures.
    atlas_sources = [
        {"type": "minecraft:single", "resource": f"{NS}:block/{block_id}"}
        for block_id in BLOCKS
    ] + [
        {"type": "minecraft:single", "resource": f"{NS}:item/{item_id}"}
        for item_id in ITEMS
    ] + [
        {"type": "minecraft:single", "resource": f"{NS}:item/{glyph_id}"}
        for glyph_id, _, _ in GLYPHS
    ]
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": atlas_sources},
    )
    return tex_count, model_count


def main() -> None:
    clean_generated()
    write_blocks()
    write_items()
    write_jukebox_song()
    write_creative_tab()
    write_recipes()
    adv_count = write_advancements()
    tag_count = write_tags()
    tex_count, model_count = write_clean_room_assets()
    print(
        f"[ARR_USE_JAR clean-room] Generated {NS}: "
        f"blocks={len(BLOCKS)}, items={len(ITEMS)}, glyphs={len(GLYPHS)}, "
        f"jukebox_songs=1, recipes=3, advancements={adv_count}, tags={tag_count}, "
        f"procedural_textures={tex_count}, models_and_defs={model_count}, "
        f"atlas_sources={len(BLOCKS) + len(ITEMS) + len(GLYPHS)}, "
        f"lang_keys={len(CLEAN_ROOM_LANG)} (zero upstream assets copied)"
    )


if __name__ == "__main__":
    main()
