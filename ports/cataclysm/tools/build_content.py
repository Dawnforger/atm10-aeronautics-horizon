#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 registry declarations, data, and asset overrides for L_Ender's Cataclysm (`cataclysm`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local Cataclysm jar via `cargo-horizon-mod horizon-mod use-jar`
  with `--take assets/cataclysm --take assets/minecraft/atlases` (client-only passive layer).
- Generates clean-room Horizon registry JSONs under mod/data/cataclysm/horizon/:
    block/         (all 138 blocks mapped to exact state-property templates, furn=0, occludes=false on non-full-cubes)
    item/          (all 117 non-block non-egg items mapped to vanilla templates)
    mob_effect/    (all 12 registered Cataclysm MobEffects with exact colors & categories)
    entity_type/   (all 8 main bosses + 4 minibosses with exact javap-extracted attributes)
    creative_tab/  (cataclysm.json tab with translated title "L_Ender's Cataclysm" & all 251 valid items)
- Converts MC 1.21.1 -> 26.4.1 data schemas (zero upstream assets):
    recipe/        (201 vanilla-type recipes: shaped/shapeless/stonecutting/smithing/smelting/blasting)
    loot_table/    (120 block loot tables: singular condition, int rolls, modifier, match_block)
    damage_type/   (15 Cataclysm damage types)
- Generates clean-room asset overrides under mod/assets/ (0 copied upstream PNGs, arr=0 verified):
    cataclysm/items/*.json                 (all 251 declared items so every creative-tab slot resolves)
    cataclysm/models/block/*.json          (6 missing/empty block model overrides: spear traps, skulls, door_of_seal)
    cataclysm/models/item/*.json           (26 overrides: ravenous_fang + 25 builtin/entity weapons/shields/ranged)
    cataclysm/textures/item/icon_*.png     (26 clean-room procedural 16x16 RGBA icons, SHA-256 verified != jar)
    minecraft/atlases/blocks.json          (vanilla 4 base sources + all cataclysm block/item sprites + trim palettes)
"""
from __future__ import annotations

import hashlib
import json
import shutil
import struct
import sys
import zipfile
import zlib
from pathlib import Path
from typing import Any

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/L_Ender's Cataclysm 1.21.1-3.33.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MANIFEST = MOD_DIR / "horizon-mod.toml"
DATA_DIR = MOD_DIR / "data" / "cataclysm"
HORIZON_DATA = DATA_DIR / "horizon"
ASSETS_DIR = MOD_DIR / "assets"

# Client-only asset layer prefixes — keeps 0 ARR bytes in mod/assets/ or .hmod
# and skips 1.21.1 data/ (converted cleanly below into MC 26.4.1 schemas).
TAKE_PREFIXES = ["assets/cataclysm", "assets/minecraft/atlases"]

# Blocks that have no standalone item form (wall variants / multiblock helper parts)
NO_ITEM_BLOCKS = {
    "aptrgangr_wall_head",
    "door_of_seal_part",
    "draugr_wall_head",
    "kobolediator_wall_skull",
}

# Exact MobEffects extracted from com.github.L_Ender.cataclysm.effects.* via javap
MOB_EFFECTS = {
    "monstrous":            ("beneficial", 8803127),
    "blazing_brand":        ("harmful",    14423100),
    "stun":                 ("harmful",    16747520),
    "abyssal_burn":         ("harmful",    6619391),
    "bone_fracture":        ("harmful",    11381677),
    "abyssal_fear":         ("harmful",    7609087),
    "abyssal_curse":        ("harmful",    9060095),
    "blessing_of_amethyst": ("beneficial", 16698342),
    "curse_of_desert":      ("harmful",    16773835),
    "ghost_form":           ("beneficial", 3789490),
    "ghost_sickness":       ("harmful",    9722673),
    "wetness":              ("harmful",    5928654),
}

# Exact boss & miniboss attributes extracted from Entity classes via javap
ENTITY_TYPES = {
    "netherite_monstrosity": {
        "template": "minecraft:ravager",
        "attributes": {
            "minecraft:max_health": 600.0,
            "minecraft:attack_damage": 25.0,
            "minecraft:movement_speed": 0.25,
            "minecraft:armor": 12.0,
            "minecraft:armor_toughness": 5.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 50.0,
        },
    },
    "ignis": {
        "template": "minecraft:wither_skeleton",
        "attributes": {
            "minecraft:max_health": 450.0,
            "minecraft:attack_damage": 14.0,
            "minecraft:movement_speed": 0.33,
            "minecraft:armor": 10.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 50.0,
        },
    },
    "ancient_remnant": {
        "template": "minecraft:ravager",
        "attributes": {
            "minecraft:max_health": 450.0,
            "minecraft:attack_damage": 25.0,
            "minecraft:movement_speed": 0.33,
            "minecraft:armor": 12.0,
            "minecraft:armor_toughness": 4.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 70.0,
        },
    },
    "maledictus": {
        "template": "minecraft:wither_skeleton",
        "attributes": {
            "minecraft:max_health": 420.0,
            "minecraft:attack_damage": 13.0,
            "minecraft:movement_speed": 0.33,
            "minecraft:armor": 10.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 50.0,
        },
    },
    "the_leviathan": {
        "template": "minecraft:elder_guardian",
        "attributes": {
            "minecraft:max_health": 400.0,
            "minecraft:attack_damage": 15.0,
            "minecraft:movement_speed": 0.15,
            "minecraft:armor": 10.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 64.0,
        },
    },
    "the_harbinger": {
        "template": "minecraft:wither",
        "attributes": {
            "minecraft:max_health": 390.0,
            "minecraft:attack_damage": 9.0,
            "minecraft:movement_speed": 0.60,
            "minecraft:flying_speed": 0.60,
            "minecraft:armor": 12.0,
            "minecraft:knockback_resistance": 0.5,
            "minecraft:follow_range": 40.0,
        },
    },
    "scylla": {
        "template": "minecraft:drowned",
        "attributes": {
            "minecraft:max_health": 390.0,
            "minecraft:attack_damage": 18.0,
            "minecraft:movement_speed": 0.31,
            "minecraft:armor": 12.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 50.0,
        },
    },
    "ender_guardian": {
        "template": "minecraft:ravager",
        "attributes": {
            "minecraft:max_health": 333.0,
            "minecraft:attack_damage": 16.0,
            "minecraft:movement_speed": 0.27,
            "minecraft:armor": 20.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 50.0,
        },
    },
    "clawdian": {
        "template": "minecraft:husk",
        "attributes": {
            "minecraft:max_health": 225.0,
            "minecraft:attack_damage": 16.0,
            "minecraft:movement_speed": 0.28,
            "minecraft:armor": 12.0,
            "minecraft:armor_toughness": 3.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 30.0,
        },
    },
    "amethyst_crab": {
        "template": "minecraft:ravager",
        "attributes": {
            "minecraft:max_health": 200.0,
            "minecraft:attack_damage": 13.0,
            "minecraft:movement_speed": 0.28,
            "minecraft:armor": 10.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 20.0,
        },
    },
    "ender_golem": {
        "template": "minecraft:ravager",
        "attributes": {
            "minecraft:max_health": 150.0,
            "minecraft:attack_damage": 10.0,
            "minecraft:movement_speed": 0.28,
            "minecraft:armor": 12.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 20.0,
        },
    },
    "ignited_revenant": {
        "template": "minecraft:blaze",
        "attributes": {
            "minecraft:max_health": 80.0,
            "minecraft:attack_damage": 6.0,
            "minecraft:movement_speed": 0.28,
            "minecraft:armor": 12.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 20.0,
        },
    },
}

# Featured items ordered first for the Cataclysm creative tab (all remaining declared items follow)
FEATURED_TAB_ITEMS = [
    # Eyes
    "monstrous_eye", "flame_eye", "void_eye", "mech_eye",
    "abyss_eye", "desert_eye", "cursed_eye", "storm_eye",
    # Functional blocks & altars
    "mechanical_fusion_anvil", "altar_of_fire", "altar_of_abyss",
    "altar_of_void", "altar_of_amethyst", "cursed_tombstone",
    "boss_respawner", "emp", "door_of_seal", "goddess_statue", "abyssal_egg",
    # Signature boss weapons
    "the_incinerator", "soul_render", "the_annihilator", "the_immolator",
    "infernal_forge", "void_forge", "brontes", "gauntlet_of_guard",
    "gauntlet_of_bulwark", "gauntlet_of_maelstrom", "tidal_claws",
    "meat_shredder", "astrape", "ceraunus", "ancient_spear",
    "coral_spear", "coral_bardiche", "khopesh", "athame", "zweiender", "final_fractal",
    # Ranged & shields
    "bulwark_of_the_flame", "black_steel_targe", "azure_sea_shield",
    "cursed_bow", "wrath_of_the_desert", "laser_gatling",
    "wither_assault_shoulder_weapon", "void_assault_shoulder_weapon",
    # Armor
    "ignitium_helmet", "ignitium_chestplate", "ignitium_elytra_chestplate",
    "ignitium_leggings", "ignitium_boots",
    "cursium_helmet", "cursium_chestplate", "cursium_leggings", "cursium_boots",
    "bone_reptile_helmet", "bone_reptile_chestplate",
    "bloom_stone_pauldrons", "monstrous_helm",
    # Boss summoning catalysts & materials
    "burning_ashes", "abyssal_sacrifice", "void_core", "strange_key",
    "ignitium_ingot", "cursium_ingot", "witherite_ingot", "enderite_ingot",
    "ancient_metal_ingot", "black_steel_ingot", "blazing_bone", "monstrous_horn",
    "void_shard", "void_jaw", "essence_of_the_storm", "lacrima", "dying_ember",
    "amethyst_crab_meat", "blessed_amethyst_crab_meat",
    # Relics / curios
    "vitality_ankh", "belt_of_beginner", "belt_of_monstrosity",
    "berserker_soul_amulet", "blazing_grips", "chitin_claw",
    "sandstorm_in_a_bottle", "sticky_gloves", "sturdy_boots",
    "unbreakable_skull", "necklace_of_the_desert", "ring_of_grudged",
]

# Clean-room procedural 16x16 icon definitions for the 25 builtin/entity items + ravenous_fang.
# Tuple: (silhouette, parent_model, (outline, dark, mid, light, glow))
PROCEDURAL_ICONS: dict[str, tuple[str, str, tuple[str, str, str, str, str]]] = {
    "the_incinerator": ("greatsword", "minecraft:item/handheld", ("#2b0d08", "#7a1f10", "#d94f1e", "#ffb347", "#fff1a8")),
    "soul_render": ("halberd", "minecraft:item/handheld", ("#0b2024", "#1b4d54", "#379c94", "#7bf0dc", "#d9fff8")),
    "the_annihilator": ("hammer", "minecraft:item/handheld", ("#0c1e24", "#1c3d46", "#317a78", "#6fe6c8", "#c8fff0")),
    "the_immolator": ("greatsword", "minecraft:item/handheld", ("#18181f", "#3a404f", "#5e8f8a", "#95f0db", "#e8fffa")),
    "infernal_forge": ("hammer", "minecraft:item/handheld", ("#291108", "#572210", "#a63d17", "#ff8426", "#ffe08a")),
    "void_forge": ("hammer", "minecraft:item/handheld", ("#1a0d2e", "#3c1f63", "#713db0", "#b878ff", "#f2dcff")),
    "brontes": ("hammer", "minecraft:item/handheld", ("#0e1b2e", "#1d4270", "#3a82c9", "#7ed4ff", "#e0f7ff")),
    "ceraunus": ("anchor", "minecraft:item/handheld", ("#0d1e2b", "#20475c", "#3e8ba6", "#87e1f5", "#e3fbff")),
    "ancient_spear": ("spear", "minecraft:item/handheld", ("#2b2112", "#69522d", "#b59150", "#e6cb85", "#fff4c9")),
    "astrape": ("spear", "minecraft:item/handheld", ("#132233", "#2b5282", "#509ae0", "#9ee3ff", "#f0fcff")),
    "coral_spear": ("spear", "minecraft:item/handheld", ("#1f1224", "#5c2752", "#a84478", "#eb7eb2", "#ffc7e2")),
    "coral_bardiche": ("halberd", "minecraft:item/handheld", ("#142429", "#245763", "#3d94a3", "#82dbe6", "#ccf8ff")),
    "bulwark_of_the_flame": ("shield", "minecraft:item/generated", ("#2b0e08", "#6e2212", "#bf491d", "#ff9b38", "#ffea99")),
    "black_steel_targe": ("shield", "minecraft:item/generated", ("#121318", "#2d303b", "#515666", "#888fa3", "#c8cfde")),
    "azure_sea_shield": ("shield", "minecraft:item/generated", ("#0d2429", "#1d5159", "#348996", "#6fd0d9", "#c9f7fa")),
    "cursed_bow": ("bow", "minecraft:item/generated", ("#0c1f1c", "#1c4a40", "#2f856e", "#6ae0b8", "#c8ffeb")),
    "wrath_of_the_desert": ("bow", "minecraft:item/generated", ("#2b1d0c", "#6e4d1e", "#bf8d38", "#f0c76e", "#fff0ba")),
    "gauntlet_of_guard": ("gauntlet", "minecraft:item/generated", ("#1a0d26", "#42215e", "#7d42b0", "#c280ff", "#f0dbff")),
    "gauntlet_of_bulwark": ("gauntlet", "minecraft:item/generated", ("#26100a", "#662814", "#b84b21", "#ff9436", "#ffe394")),
    "gauntlet_of_maelstrom": ("gauntlet", "minecraft:item/generated", ("#0e202b", "#1f4e69", "#3b8bb8", "#7bd6ff", "#dcf5ff")),
    "tidal_claws": ("claws", "minecraft:item/handheld", ("#122429", "#21505c", "#3a8f9e", "#7de0eb", "#d4fbff")),
    "meat_shredder": ("chainsaw", "minecraft:item/handheld", ("#211414", "#542a2a", "#9c4747", "#d97a7a", "#ffd1d1")),
    "laser_gatling": ("launcher", "minecraft:item/handheld", ("#1c181a", "#47373c", "#7d545e", "#e03d4b", "#ff949c")),
    "wither_assault_shoulder_weapon": ("launcher", "minecraft:item/handheld", ("#17151a", "#383440", "#635c70", "#d94141", "#ff9c8a")),
    "void_assault_shoulder_weapon": ("launcher", "minecraft:item/handheld", ("#171024", "#372154", "#633c94", "#a966ff", "#e8ccff")),
    "ravenous_fang": ("fang", "minecraft:item/generated", ("#2e1616", "#6b2b2b", "#bfb5a6", "#ebe4d6", "#fffdf7")),
}

# 16x16 pixel templates: '.' transparent, 'O' outline, 'D' dark, 'M' mid, 'L' light, 'G' glow
SILHOUETTES: dict[str, list[str]] = {
    "greatsword": [
        "..............OO",
        ".............OGO",
        "............OGLO",
        "...........OGMLO",
        "..........OGMLO.",
        ".........OGMLO..",
        "........OGMLO...",
        ".......OGMLO....",
        "......OGMLO.....",
        ".....OGMLO......",
        "...OOGMLO.......",
        "..OGDMLO........",
        "...OGDLO........",
        "..ODO.O.........",
        ".ODO............",
        ".OO.............",
    ],
    "halberd": [
        "...........OOO..",
        "..........OGGLO.",
        ".........OGMMLO.",
        "........OGDMLO..",
        "........OOGDOO..",
        ".......OGMLO....",
        "......ODLO......",
        ".....ODMO.......",
        "....ODMO........",
        "...ODMO.........",
        "..ODMO..........",
        ".ODMO...........",
        ".ODO............",
        "ODO.............",
        "OO..............",
        "................",
    ],
    "hammer": [
        "........OOOOO...",
        ".......OGLLGMO..",
        "......OGMMMMGMO.",
        "......OGDMMDGLO.",
        ".......OODMDGO..",
        ".......ODMO.O...",
        "......ODMO......",
        ".....ODMO.......",
        "....ODMO........",
        "...ODMO.........",
        "..ODMO..........",
        ".ODMO...........",
        ".ODO............",
        "ODO.............",
        "OO..............",
        "................",
    ],
    "spear": [
        ".............OOO",
        "............OGLO",
        "...........OGMLO",
        "..........ODMLO.",
        ".........OOODO..",
        "........ODMO.O..",
        ".......ODMO.....",
        "......ODMO......",
        ".....ODMO.......",
        "....ODMO........",
        "...ODMO.........",
        "..ODMO..........",
        ".ODMO...........",
        ".ODO............",
        "OO..............",
        "................",
    ],
    "anchor": [
        "............OOO.",
        "...........OGLO.",
        "..........ODGDO.",
        "......OO.ODMO.O.",
        ".....OGLO.DMO...",
        "....OGMLODMO....",
        "....ODMMGMO.....",
        "....OODMGMO.....",
        "...ODMO.OMLOO...",
        "..ODMO..OOGGLO..",
        ".ODMO......OOGOO",
        ".ODO........OOO.",
        "ODO.............",
        "OO..............",
        "................",
        "................",
    ],
    "shield": [
        "...OOOOOOOOOO...",
        "..OGLLLLLLLLGO..",
        ".OGMMGGGGGGMMGO.",
        ".OGMGLDDDDLGMGO.",
        ".OGMGLDGGDLGMGO.",
        ".OGMGLDGGDLGMGO.",
        ".OGMGLDGGDLGMGO.",
        ".OGMGLDDDDLGMGO.",
        "..OGMGGGGGGMGO..",
        "..OGMMDDDDMMGO..",
        "...OGMMLLMMGO...",
        "....OGMMMMGO....",
        ".....OGMMGO.....",
        "......OGGO......",
        ".......OO.......",
        "................",
    ],
    "bow": [
        "......OOO.......",
        "....OOGGLO......",
        "...OGMOO.O......",
        "..OGMO...O......",
        "..ODMO...O......",
        ".ODMO....O..OO..",
        ".ODMO....O.OGLO.",
        ".ODMO....OO.OGO.",
        ".ODMO...OGMO.O..",
        ".ODMO..OGMO.....",
        "..ODMO.O.O......",
        "..OGMO...O......",
        "...OGMOO.O......",
        "....OOGGLO......",
        "......OOO.......",
        "................",
    ],
    "gauntlet": [
        ".....OOOOOO.....",
        "....OGLLLGGO....",
        "...OGMMMMMMGO...",
        "...OGDMMMMDGO...",
        "..OOGLLGGLLGO...",
        "..OGMMMMMMMMO...",
        "..OGMDDGGDDMO...",
        "...OGMMMMMMO....",
        "...OODLLLLDOO...",
        "....ODMMMMDO....",
        "....ODDDDDDO....",
        "....OGLLLLGO....",
        ".....OOOOOO.....",
        "................",
        "................",
        "................",
    ],
    "claws": [
        "............OO..",
        "........OO.OGO..",
        "....OO.OGO.GLO..",
        "...OGO.GLO.MLO..",
        "...GLO.MLO.DMO..",
        "..OMLO.DMO.DO...",
        "..ODMO.DO..O....",
        "...OODODMO......",
        "...OGLLGGO......",
        "...OGMMMGO......",
        "..OGDDDDDGO.....",
        "..OGLLLLLGO.....",
        "...OOOOOOO......",
        "................",
        "................",
        "................",
    ],
    "chainsaw": [
        "...........OOOO.",
        "..........OGGGLO",
        ".........OGMLGMO",
        "........OGMLDMO.",
        ".......OGMLDMO..",
        "......OGMLDMO...",
        ".....OGMLDMO....",
        "....OGMLDMO.....",
        "...OGMLDMO......",
        "..OGMLDMO.......",
        "..OGGGDO........",
        ".ODMMMMO........",
        ".ODLDDMO........",
        "..OOOOO.........",
        "................",
        "................",
    ],
    "launcher": [
        "................",
        "................",
        "................",
        "....OOOOOOOOOO..",
        "...OGLLLLLLLLGO.",
        "..OGMMMMMMGGGGLO",
        "..OGDDDDDDMGGGLO",
        "..OODMMMMMMLLLO.",
        "...ODMO.ODDDO...",
        "..ODMO..ODMO....",
        "..ODO...ODO.....",
        "..OO....OO......",
        "................",
        "................",
        "................",
        "................",
    ],
    "fang": [
        "................",
        "..........OOO...",
        ".........OGGGO..",
        "........OGLLLO..",
        ".......OGLLMLO..",
        "......OGLLMMO...",
        ".....OGLLMMO....",
        ".....OLLMMLO....",
        "....OLLMMLO.....",
        "....OLMMMLO.....",
        "....OMMMDO......",
        "....OMDDO.......",
        ".....ODO........",
        ".....OO.........",
        "................",
        "................",
    ],
}


def hex_rgba(c: str) -> bytes:
    c = c.lstrip("#")
    return bytes((int(c[0:2], 16), int(c[2:4], 16), int(c[4:6], 16), 255))


def encode_png_rgba(width: int, height: int, pixels: bytes) -> bytes:
    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    raw = bytearray()
    stride = width * 4
    for y in range(height):
        raw.append(0)  # filter type 0
        raw.extend(pixels[y * stride : (y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")


def render_icon_png(silhouette: str, palette: tuple[str, str, str, str, str]) -> bytes:
    rows = SILHOUETTES[silhouette]
    cmap = {
        ".": b"\x00\x00\x00\x00",
        "O": hex_rgba(palette[0]),
        "D": hex_rgba(palette[1]),
        "M": hex_rgba(palette[2]),
        "L": hex_rgba(palette[3]),
        "G": hex_rgba(palette[4]),
    }
    buf = bytearray()
    for row in rows:
        for ch in row:
            buf.extend(cmap[ch])
    return encode_png_rgba(16, 16, bytes(buf))


# Clean-room block model overrides for jar blocks whose upstream model is missing or empty
BLOCK_MODEL_OVERRIDES: dict[str, dict[str, Any]] = {
    "sandstone_spear_trap": {
        "parent": "minecraft:block/cube_bottom_top",
        "textures": {
            "top": "cataclysm:block/poison_spear_block",
            "bottom": "cataclysm:block/polished_sandstone",
            "side": "cataclysm:block/polished_sandstone",
        },
    },
    "spear_block": {
        "parent": "minecraft:block/cross",
        "textures": {
            "cross": "cataclysm:block/poison_spear_block",
        },
    },
    "aptrgangr_head": {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": "minecraft:block/soul_sand"},
    },
    "draugr_head": {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": "minecraft:block/soul_sand"},
    },
    "kobolediator_skull": {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": "minecraft:block/bone_block_side"},
    },
    "door_of_seal": {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": "cataclysm:block/dungeon_block"},
    },
}

# Builtin/entity block items whose item def should point straight at their block model
BUILTIN_BLOCK_ITEM_MODELS = {
    "abyssal_egg": "cataclysm:block/abyssal_egg",
    "altar_of_abyss": "cataclysm:block/altar_of_abyss",
    "altar_of_amethyst": "cataclysm:block/altar_of_amethyst",
    "altar_of_fire": "cataclysm:block/altar_of_fire",
    "altar_of_void": "cataclysm:block/altar_of_void",
    "aptrgangr_head": "cataclysm:block/aptrgangr_head",
    "boss_respawner": "cataclysm:block/boss_respawner",
    "door_of_seal": "cataclysm:block/door_of_seal",
    "draugr_head": "cataclysm:block/draugr_head",
    "emp": "cataclysm:block/emp",
    "goddess_statue": "cataclysm:block/goddess_statue",
    "kobolediator_skull": "cataclysm:block/kobolediator_skull",
    "mechanical_fusion_anvil": "cataclysm:block/mechanical_fusion_anvil",
    "melting_netherrack": "cataclysm:block/melting_netherrack_0",
    "sandstone_spear_trap": "cataclysm:block/sandstone_spear_trap",
    "spear_block": "cataclysm:block/spear_block",
}


def block_decl(bid: str) -> dict[str, Any]:
    """Return a clean-room Horizon block declaration with exact property matching and real sounds."""
    if any(k in bid for k in ("chorus_planks", "chorus_slab", "chorus_stairs", "chorus_fence", "chorus_trapdoor", "chorus_stem")):
        sounds = "minecraft:oak_planks"
        hardness, resist, req_tool = 2.0, 3.0, False
    elif any(k in bid for k in ("black_steel", "witherite", "ignitium", "ancient_metal", "cursium", "enderite", "emp", "mechanical_fusion_anvil", "boss_respawner")):
        sounds = "minecraft:iron_block"
        hardness, resist, req_tool = 50.0 if any(m in bid for m in ("ignitium", "witherite", "cursium", "enderite")) else 8.0, 1200.0, True
    elif "obsidian" in bid:
        sounds = "minecraft:obsidian"
        hardness, resist, req_tool = 50.0, 1200.0, True
    elif "end_stone" in bid:
        sounds = "minecraft:end_stone"
        hardness, resist, req_tool = 3.0, 9.0, True
    elif "purpur" in bid:
        sounds = "minecraft:purpur_block"
        hardness, resist, req_tool = 1.5, 6.0, True
    elif "sandstone" in bid:
        sounds = "minecraft:sandstone"
        hardness, resist, req_tool = 2.0, 6.0, True
    elif "blackstone" in bid:
        sounds = "minecraft:blackstone"
        hardness, resist, req_tool = 2.5, 6.0, True
    elif "prismarine" in bid or "azure_seastone" in bid:
        sounds = "minecraft:prismarine_bricks"
        hardness, resist, req_tool = 2.5, 6.0, True
    elif "amethyst" in bid or "void_crystal" in bid:
        sounds = "minecraft:amethyst_block"
        hardness, resist, req_tool = 2.5, 6.0, True
    elif "frosted" in bid or "icicle" in bid:
        sounds = "minecraft:packed_ice"
        hardness, resist, req_tool = 1.8, 6.0, True
    elif "netherrack" in bid:
        sounds = "minecraft:netherrack"
        hardness, resist, req_tool = 0.6, 0.6, True
    elif "abyssal_egg" in bid:
        sounds = "minecraft:dragon_egg"
        hardness, resist, req_tool = 3.0, 9.0, False
    else:
        sounds = "minecraft:stone"
        hardness, resist, req_tool = 3.0, 9.0, True

    light = 0
    if bid in ("altar_of_fire", "altar_of_void", "altar_of_abyss", "altar_of_amethyst", "door_of_seal", "door_of_seal_part", "cursed_tombstone"):
        hardness, resist = 50.0, 3600000.0
    if bid in ("void_lantern_block", "altar_of_fire", "void_crystal"):
        light = 15
    elif bid in ("altar_of_void", "altar_of_abyss", "altar_of_amethyst", "abyssal_egg", "emp"):
        light = 7

    state_properties: dict[str, Any] | None = None
    is_mural = bid.startswith("azure_seastone_mural_") or bid.startswith("curved_azure_seastone_")

    # Exact state-property-matching template selection (ZERO furnace templates!)
    if bid.endswith("_slab"):
        template = "minecraft:oak_slab" if bid.startswith("chorus_") else "minecraft:stone_brick_slab"
    elif bid.endswith("_stairs"):
        template = "minecraft:oak_stairs" if bid.startswith("chorus_") else "minecraft:stone_brick_stairs"
    elif bid.endswith("_wall") and bid not in ("aptrgangr_wall_head", "draugr_wall_head", "kobolediator_wall_skull"):
        template = "minecraft:stone_brick_wall"
    elif bid.endswith("_fence"):
        template = "minecraft:oak_fence" if bid.startswith("chorus_") else "minecraft:nether_brick_fence"
    elif bid.endswith("_trapdoor"):
        template = "minecraft:oak_trapdoor"
    elif bid == "chiseled_azure_seastone_pillar":
        template = "minecraft:stone"
        state_properties = {
            "facing": {
                "type": "enum",
                "values": ["north", "south", "east", "west", "up", "down"],
                "default": "up",
            },
            "top": {
                "type": "boolean",
                "default": False,
            },
        }
    elif bid.endswith("_pillar") or bid == "chorus_stem":
        template = "minecraft:quartz_pillar"
    elif bid == "pointed_icicle":
        template = "minecraft:pointed_dripstone"
    elif bid == "melting_netherrack":
        template = "minecraft:netherrack"
        state_properties = {
            "age": {
                "type": "enum",
                "values": ["0", "1", "2", "3"],
                "default": "0",
            },
        }
    elif bid == "sandstone_poison_dart_trap":
        # Replaced minecraft:furnace (furn=1 -> 0) with clean-room state_properties
        template = "minecraft:stone"
        state_properties = {
            "facing": {
                "type": "enum",
                "values": ["north", "south", "east", "west"],
                "default": "north",
            },
            "lit": {
                "type": "boolean",
                "default": False,
            },
        }
    elif bid in ("end_stone_teleport_trap_bricks", "obsidian_explosion_trap_bricks", "purpur_void_rune_trap_block", "sandstone_ignite_trap"):
        template = "minecraft:redstone_lamp"
    elif bid in ("azure_seastone_tiles", "chiseled_azure_seastone"):
        template = "minecraft:white_glazed_terracotta"
    elif is_mural:
        template = "minecraft:stone"
        state_properties = {
            "face": {
                "type": "enum",
                "values": ["floor", "wall", "ceiling"],
                "default": "floor",
            },
            "facing": {
                "type": "enum",
                "values": ["north", "south", "east", "west"],
                "default": "north",
            },
        }
    elif bid in ("void_lantern_block",):
        template = "minecraft:sea_lantern"
    elif bid in ("black_steel_block", "witherite_block", "ignitium_block", "ancient_metal_block", "cursium_block", "enderite_block", "mechanical_fusion_anvil"):
        template = "minecraft:iron_block"
    else:
        template = "minecraft:stone"

    props: dict[str, Any] = {
        "hardness": hardness,
        "explosion_resistance": resist,
        "sounds": sounds,
        "requires_tool": req_tool,
    }
    if light > 0:
        props["light"] = light

    # Mandatory occludes=false on ALL non-full-cube / cutout / transparent / model-override blocks
    non_full_cube = (
        is_mural
        or bid.endswith(("_slab", "_stairs", "_wall", "_fence", "_trapdoor", "_head", "_skull"))
        or bid in (
            "void_crystal",
            "pointed_icicle",
            "abyssal_egg",
            "emp",
            "goddess_statue",
            "mechanical_fusion_anvil",
            "cursed_tombstone",
            "boss_respawner",
            "door_of_seal",
            "door_of_seal_part",
            "spear_block",
            "sandstone_spear_trap",
        )
        or bid.startswith("altar_of_")
    )
    if non_full_cube:
        props["occludes"] = False

    out: dict[str, Any] = {
        "template": template,
        "properties": props,
        "item": bid not in NO_ITEM_BLOCKS,
    }
    if state_properties is not None:
        out["state_properties"] = state_properties
    return out


def item_decl(iid: str) -> dict[str, Any]:
    """Return a clean-room Horizon item declaration mapped to a vanilla template."""
    if iid in ("the_incinerator", "soul_render", "the_annihilator", "the_immolator", "final_fractal", "khopesh", "athame", "zweiender", "black_steel_sword"):
        tpl, stack, rarity = "minecraft:netherite_sword", 1, "epic" if iid != "black_steel_sword" else "uncommon"
    elif iid in ("infernal_forge", "void_forge", "brontes", "ceraunus"):
        tpl, stack, rarity = "minecraft:mace", 1, "epic"
    elif iid in ("gauntlet_of_guard", "gauntlet_of_bulwark", "gauntlet_of_maelstrom", "tidal_claws", "meat_shredder"):
        tpl, stack, rarity = "minecraft:netherite_sword", 1, "epic"
    elif iid in ("astrape", "ancient_spear", "coral_spear", "coral_bardiche"):
        tpl, stack, rarity = "minecraft:trident", 1, "epic" if iid in ("astrape", "ancient_spear") else "rare"
    elif iid == "black_steel_axe":
        tpl, stack, rarity = "minecraft:iron_axe", 1, "uncommon"
    elif iid == "black_steel_pickaxe":
        tpl, stack, rarity = "minecraft:iron_pickaxe", 1, "uncommon"
    elif iid == "black_steel_shovel":
        tpl, stack, rarity = "minecraft:iron_shovel", 1, "uncommon"
    elif iid == "black_steel_hoe":
        tpl, stack, rarity = "minecraft:iron_hoe", 1, "uncommon"
    elif iid in ("cursed_bow", "wrath_of_the_desert"):
        tpl, stack, rarity = "minecraft:bow", 1, "epic"
    elif iid in ("laser_gatling", "wither_assault_shoulder_weapon", "void_assault_shoulder_weapon"):
        tpl, stack, rarity = "minecraft:crossbow", 1, "epic"
    elif iid in ("bulwark_of_the_flame", "black_steel_targe", "azure_sea_shield"):
        tpl, stack, rarity = "minecraft:shield", 1, "epic" if iid == "bulwark_of_the_flame" else "rare"
    elif iid == "void_scatter_arrow":
        tpl, stack, rarity = "minecraft:arrow", 64, "uncommon"
    elif iid.endswith("_helmet") or iid == "monstrous_helm":
        tpl, stack, rarity = "minecraft:netherite_helmet", 1, "epic"
    elif iid == "ignitium_elytra_chestplate":
        tpl, stack, rarity = "minecraft:elytra", 1, "epic"
    elif iid.endswith("_chestplate") or iid == "bloom_stone_pauldrons":
        tpl, stack, rarity = "minecraft:netherite_chestplate", 1, "epic"
    elif iid.endswith("_leggings"):
        tpl, stack, rarity = "minecraft:netherite_leggings", 1, "epic"
    elif iid.endswith("_boots") and iid != "sturdy_boots":
        tpl, stack, rarity = "minecraft:netherite_boots", 1, "epic"
    elif iid.endswith("_eye"):
        tpl, stack, rarity = "minecraft:ender_eye", 16, "rare"
    elif iid in ("burning_ashes", "abyssal_sacrifice", "void_core", "strange_key", "netherite_effigy"):
        tpl, stack, rarity = "minecraft:nether_star", 16, "rare"
    elif iid in ("amethyst_crab_meat", "blessed_amethyst_crab_meat", "lionfish"):
        tpl, stack, rarity = "minecraft:cooked_beef", 64, "rare" if iid.startswith("blessed_") else "common"
    elif iid.endswith("_bucket"):
        tpl, stack, rarity = "minecraft:axolotl_bucket", 1, "rare"
    elif iid.startswith("music_disc_"):
        tpl, stack, rarity = "minecraft:music_disc_pigstep", 1, "rare"
    elif iid.endswith("_smithing_template"):
        tpl, stack, rarity = "minecraft:netherite_upgrade_smithing_template", 64, "rare"
    elif iid in (
        "vitality_ankh", "belt_of_beginner", "belt_of_monstrosity",
        "berserker_soul_amulet", "blazing_grips", "chitin_claw",
        "sandstorm_in_a_bottle", "sticky_gloves", "sturdy_boots",
        "unbreakable_skull", "necklace_of_the_desert", "ring_of_grudged",
    ):
        tpl, stack, rarity = "minecraft:totem_of_undying", 1, "rare"
    elif iid.endswith("_ingot"):
        tpl, stack, rarity = "minecraft:netherite_ingot", 64, "rare"
    elif iid.endswith("_nugget"):
        tpl, stack, rarity = "minecraft:gold_nugget", 64, "uncommon"
    else:
        tpl, stack, rarity = "minecraft:blaze_rod", 64, "uncommon"

    return {
        "template": tpl,
        "max_stack_size": stack,
        "rarity": rarity,
    }


def flatten_ingredient(ing: Any) -> Any:
    """Convert MC 1.21.1 recipe ingredients ({item: ...} / {tag: ...}) to MC 26.4.1 bare strings."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            t = ing["tag"]
            return t if t.startswith("#") else f"#{t}"
    if isinstance(ing, list):
        return [flatten_ingredient(x) for x in ing]
    return ing


def convert_recipe(d: dict[str, Any]) -> dict[str, Any] | None:
    """Convert a MC 1.21.1 vanilla-type recipe to MC 26.4.1 schema."""
    rtype = d.get("type", "")
    if rtype not in (
        "minecraft:crafting_shaped",
        "minecraft:crafting_shapeless",
        "minecraft:stonecutting",
        "minecraft:smithing_transform",
        "minecraft:smelting",
        "minecraft:blasting",
    ):
        return None
    out: dict[str, Any] = {"type": rtype}
    if "group" in d:
        out["group"] = d["group"]
    if "category" in d and d["category"] in ("blocks", "building", "equipment", "food", "redstone"):
        out["category"] = d["category"]
    if rtype == "minecraft:crafting_shaped":
        out["pattern"] = d["pattern"]
        out["key"] = {k: flatten_ingredient(v) for k, v in d["key"].items()}
    elif rtype == "minecraft:crafting_shapeless":
        out["ingredients"] = [flatten_ingredient(x) for x in d["ingredients"]]
    elif rtype == "minecraft:stonecutting":
        out["ingredient"] = flatten_ingredient(d["ingredient"])
    elif rtype == "minecraft:smithing_transform":
        out["template"] = flatten_ingredient(d["template"])
        out["base"] = flatten_ingredient(d["base"])
        out["addition"] = flatten_ingredient(d["addition"])
    elif rtype in ("minecraft:smelting", "minecraft:blasting"):
        out["ingredient"] = flatten_ingredient(d["ingredient"])
        if "experience" in d:
            out["experience"] = d["experience"]
        if "cookingtime" in d:
            out["cookingtime"] = d["cookingtime"]
    res = d.get("result", {})
    out["result"] = {
        "id": res["id"],
        "count": int(res.get("count", 1)),
    }
    return out


def convert_condition(c: dict[str, Any]) -> dict[str, Any]:
    """Convert a MC 1.21.1 loot condition to MC 26.4.1 schema."""
    ctype = c.get("condition") or c.get("type", "")
    if ctype == "minecraft:block_state_property":
        return {
            "type": "minecraft:match_block",
            "blocks": c["block"],
            "state": {k: str(v) for k, v in c.get("properties", {}).items()},
        }
    out = {"type": ctype}
    for k, v in c.items():
        if k not in ("condition", "type"):
            out[k] = v
    return out


def convert_block_loot(bid: str, d: dict[str, Any]) -> dict[str, Any]:
    """Convert a MC 1.21.1 block loot table to MC 26.4.1 schema."""
    pools: list[dict[str, Any]] = []
    for p in d.get("pools", []):
        rolls = p.get("rolls", 1)
        rolls_int = int(rolls) if isinstance(rolls, (int, float)) else 1
        npool: dict[str, Any] = {"rolls": rolls_int}
        conds = p.get("conditions", [])
        if conds:
            if len(conds) == 1:
                npool["condition"] = convert_condition(conds[0])
            else:
                npool["condition"] = {
                    "type": "minecraft:all_of",
                    "terms": [convert_condition(x) for x in conds],
                }
        entries: list[dict[str, Any]] = []
        for e in p.get("entries", []):
            ne: dict[str, Any] = {"type": e.get("type", "minecraft:item")}
            if "name" in e:
                ne["name"] = e["name"]
            econds = e.get("conditions", [])
            if econds:
                if len(econds) == 1:
                    ne["condition"] = convert_condition(econds[0])
                else:
                    ne["condition"] = {
                        "type": "minecraft:all_of",
                        "terms": [convert_condition(x) for x in econds],
                    }
            funcs = e.get("functions", [])
            if funcs:
                mods: list[dict[str, Any]] = []
                for f in funcs:
                    ftype = f.get("function") or f.get("type", "")
                    m: dict[str, Any] = {"type": ftype}
                    if ftype == "minecraft:set_count":
                        m["count"] = f.get("count", 1)
                    fconds = f.get("conditions", [])
                    if fconds:
                        if len(fconds) == 1:
                            m["condition"] = convert_condition(fconds[0])
                        else:
                            m["condition"] = {
                                "type": "minecraft:all_of",
                                "terms": [convert_condition(x) for x in fconds],
                            }
                    mods.append(m)
                ne["modifier"] = mods
            entries.append(ne)
        npool["entries"] = entries
        pools.append(npool)
    return {
        "type": "minecraft:block",
        "pools": pools,
        "random_sequence": f"cataclysm:blocks/{bid}",
    }


def ensure_use_jar() -> None:
    """Wire the player's local Cataclysm jar via [[jar]] (client-only assets)."""
    if not MANIFEST.exists():
        raise FileNotFoundError(f"Missing manifest: {MANIFEST}")
    text = MANIFEST.read_text(encoding="utf-8")
    if "[[jar]]" in text and 'id = "cataclysm"' in text:
        print(f"[ARR] [[jar]] already wired in {MANIFEST.name}.")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
    print(f"[ARR] Wired [[jar]] for {JAR_PATH.name} (take={TAKE_PREFIXES}).")


def main() -> None:
    ensure_use_jar()

    with zipfile.ZipFile(JAR_PATH) as z:
        names = z.namelist()
        jar_sha256s = {hashlib.sha256(z.read(n)).hexdigest() for n in names if not n.endswith("/")}

        blocks = sorted(
            n.split("/")[-1][:-5]
            for n in names
            if n.startswith("assets/cataclysm/blockstates/") and n.endswith(".json")
        )
        raw_items = sorted(
            n.split("/")[-1][:-5]
            for n in names
            if n.startswith("assets/cataclysm/models/item/") and n.endswith(".json")
        )
        jar_block_sprites = sorted(
            "cataclysm:" + n[len("assets/cataclysm/textures/") : -4]
            for n in names
            if n.startswith("assets/cataclysm/textures/block/") and n.endswith(".png")
        )
        jar_item_sprites = sorted(
            "cataclysm:" + n[len("assets/cataclysm/textures/") : -4]
            for n in names
            if n.startswith("assets/cataclysm/textures/item/") and n.endswith(".png")
        )

        # Read & convert recipes, block loot tables, and damage types (JSON only, 0 asset bytes)
        raw_recipes = [
            (n[len("data/cataclysm/recipe/") :], json.loads(z.read(n)))
            for n in sorted(names)
            if n.startswith("data/cataclysm/recipe/") and n.endswith(".json")
        ]
        raw_block_loot = [
            (n.split("/")[-1][:-5], json.loads(z.read(n)))
            for n in sorted(names)
            if n.startswith("data/cataclysm/loot_table/blocks/") and n.endswith(".json")
        ]
        raw_damage_types = [
            (n.split("/")[-1][:-5], json.loads(z.read(n)))
            for n in sorted(names)
            if n.startswith("data/cataclysm/damage_type/") and n.endswith(".json")
        ]

    skip_suffixes = ("_blocking", "_throwing", "_using")
    skip_exact = {"coral_chunk_1", "coral_chunk_2", "coral_chunk_3"}
    block_set = set(blocks)
    items = [
        x for x in raw_items
        if x not in block_set
        and not x.endswith(skip_suffixes)
        and x not in skip_exact
        and not x.endswith("_spawn_egg")
    ]
    declared_item_ids = sorted(set(items) | (block_set - NO_ITEM_BLOCKS))

    # 1. Regenerate clean-room data/cataclysm/
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)

    for bid in blocks:
        cc.write_json(HORIZON_DATA / "block" / f"{bid}.json", block_decl(bid))

    for iid in items:
        cc.write_json(HORIZON_DATA / "item" / f"{iid}.json", item_decl(iid))

    for eid, (category, color) in MOB_EFFECTS.items():
        cc.write_json(
            HORIZON_DATA / "mob_effect" / f"{eid}.json",
            {"category": category, "color": color},
        )

    for ent_id, spec in ENTITY_TYPES.items():
        cc.write_json(HORIZON_DATA / "entity_type" / f"{ent_id}.json", spec)

    featured_valid = [x for x in FEATURED_TAB_ITEMS if x in declared_item_ids]
    featured_set = set(featured_valid)
    rest_valid = [x for x in declared_item_ids if x not in featured_set]
    tab_items = [f"cataclysm:{x}" for x in featured_valid + rest_valid]
    cc.write_json(
        HORIZON_DATA / "creative_tab" / "cataclysm.json",
        {
            "title": "L_Ender's Cataclysm",
            "icon": "cataclysm:the_incinerator",
            "items": tab_items,
        },
    )

    recipe_count = 0
    for rel, rdata in raw_recipes:
        converted = convert_recipe(rdata)
        if converted is not None:
            cc.write_json(DATA_DIR / "recipe" / rel, converted)
            recipe_count += 1

    loot_count = 0
    for bid, ldata in raw_block_loot:
        if bid in block_set:
            cc.write_json(DATA_DIR / "loot_table" / "blocks" / f"{bid}.json", convert_block_loot(bid, ldata))
            loot_count += 1

    for dt_id, dt_data in raw_damage_types:
        cc.write_json(DATA_DIR / "damage_type" / f"{dt_id}.json", dt_data)

    # 2. Regenerate clean-room mod/assets/ (0 copied upstream PNGs!)
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)

    # Block model overrides (missing/empty jar models)
    for bid, mdata in BLOCK_MODEL_OVERRIDES.items():
        cc.write_json(ASSETS_DIR / "cataclysm" / "models" / "block" / f"{bid}.json", mdata)

    # Clean-room procedural 16x16 icons + item model overrides
    generated_sprites: list[str] = []
    tex_out_dir = ASSETS_DIR / "cataclysm" / "textures" / "item"
    tex_out_dir.mkdir(parents=True, exist_ok=True)
    for iid, (silhouette, parent_model, palette) in sorted(PROCEDURAL_ICONS.items()):
        png_bytes = render_icon_png(silhouette, palette)
        digest = hashlib.sha256(png_bytes).hexdigest()
        if digest in jar_sha256s:
            raise RuntimeError(f"ARR safety abort: procedural icon {iid} collided with upstream jar SHA-256!")
        icon_name = f"icon_{iid}"
        (tex_out_dir / f"{icon_name}.png").write_bytes(png_bytes)
        sprite_id = f"cataclysm:item/{icon_name}"
        generated_sprites.append(sprite_id)
        cc.write_json(
            ASSETS_DIR / "cataclysm" / "models" / "item" / f"{iid}.json",
            {
                "parent": parent_model,
                "textures": {"layer0": sprite_id},
            },
        )

    # MC 26.4.1 assets/cataclysm/items/*.json for ALL 251 declared items
    for iid in declared_item_ids:
        model_ref = BUILTIN_BLOCK_ITEM_MODELS.get(iid, f"cataclysm:item/{iid}")
        cc.write_json(
            ASSETS_DIR / "cataclysm" / "items" / f"{iid}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": model_ref,
                }
            },
        )

    # Complete assets/minecraft/atlases/blocks.json (vanilla 4 base sources + all cataclysm sprites + trim palettes)
    atlas_sources: list[dict[str, Any]] = [
        {"type": "minecraft:directory", "source": "block", "prefix": "block/"},
        {"type": "minecraft:directory", "source": "entity/conduit", "prefix": "entity/conduit/"},
        {"type": "minecraft:single", "resource": "minecraft:entity/bell/bell_body"},
        {"type": "minecraft:single", "resource": "minecraft:entity/enchantment/enchanting_table_book"},
    ]
    all_sprites = sorted(set(jar_block_sprites) | set(jar_item_sprites) | set(generated_sprites))
    for sprite in all_sprites:
        atlas_sources.append({"type": "minecraft:single", "resource": sprite})
    atlas_sources.append({
        "type": "paletted_permutations",
        "textures": [
            "trims/items/leggings_trim",
            "trims/items/chestplate_trim",
            "trims/items/helmet_trim",
            "trims/items/boots_trim",
        ],
        "palette_key": "trims/color_palettes/trim_palette",
        "permutations": {
            "witherite": "cataclysm:trims/color_palettes/witherite",
            "ignitium": "cataclysm:trims/color_palettes/ignitium",
            "ancient_metal": "cataclysm:trims/color_palettes/ancient_metal",
            "cursium": "cataclysm:trims/color_palettes/cursium",
        },
    })
    cc.write_json(ASSETS_DIR / "minecraft" / "atlases" / "blocks.json", {"sources": atlas_sources})

    print(
        f"[OK] Generated clean-room Cataclysm content: "
        f"blocks={len(blocks)} items={len(items)} item_defs={len(declared_item_ids)} "
        f"mob_effects={len(MOB_EFFECTS)} entity_types={len(ENTITY_TYPES)} tab_items={len(tab_items)} "
        f"recipes={recipe_count} block_loot={loot_count} damage_types={len(raw_damage_types)} "
        f"proc_icons={len(generated_sprites)} block_model_overrides={len(BLOCK_MODEL_OVERRIDES)} "
        f"atlas_sprites={len(all_sprites)}"
    )


if __name__ == "__main__":
    main()
