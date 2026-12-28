#!/usr/bin/env python3
"""Generate clean-room mod/assets and mod/data for Relics (Horizon 26.4.1).

Asset policy: ARR_USE_JAR
STRICT COMPLIANCE: This script NEVER reads or copies textures, models, sounds,
shaders, or lang files from the upstream Relics jar. All PNG icons, item models,
item definitions, lang strings, Horizon item declarations, recipes, and tags are
synthesized cleanly from scratch in this script.
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# All 20 Relics: (id, display_name, slot, primary_rgb, secondary_rgb, accent_rgb, glyph_kind)
RELIC_ITEMS = [
    # Back (mantles)
    ("leafy_mantle", "Leafy Mantle", "back", (54, 138, 62), (32, 92, 38), (156, 214, 92), "mantle"),
    ("midnight_mantle", "Midnight Mantle", "back", (36, 38, 92), (18, 18, 52), (180, 210, 255), "mantle"),
    ("glitchy_mantle", "Glitchy Mantle", "back", (118, 42, 168), (44, 18, 72), (64, 240, 224), "mantle"),
    ("ghostly_mantle", "Ghostly Mantle", "back", (166, 206, 218), (92, 128, 146), (235, 252, 255), "mantle"),
    # Belt
    ("kinetic_belt", "Kinetic Belt", "belt", (168, 118, 62), (112, 74, 34), (242, 198, 78), "belt"),
    ("hunting_belt", "Hunting Belt", "belt", (128, 86, 52), (82, 52, 28), (196, 68, 62), "belt"),
    # Charm
    ("experience_disperser", "Experience Disperser", "charm", (88, 196, 108), (42, 128, 66), (230, 255, 130), "gem"),
    # Feet
    ("springy_boot", "Springy Boot", "feet", (78, 186, 128), (38, 116, 74), (220, 244, 196), "boot"),
    ("roller_skate", "Roller Skate", "feet", (196, 74, 74), (116, 34, 42), (242, 220, 110), "boot"),
    ("cut_glass_boot", "Cut Glass Boot", "feet", (134, 212, 238), (62, 136, 178), (240, 252, 255), "boot"),
    # Head
    ("piglin_mask", "Piglin Mask", "head", (204, 152, 122), (146, 94, 74), (242, 202, 72), "mask"),
    ("chef_hat", "Chef Hat", "head", (242, 242, 240), (196, 198, 206), (232, 118, 92), "hat"),
    # Necklace
    ("reflective_necklace", "Reflective Necklace", "necklace", (198, 206, 222), (118, 128, 152), (110, 224, 255), "necklace"),
    ("jellyfish_necklace", "Jellyfish Necklace", "necklace", (72, 168, 214), (36, 98, 156), (228, 138, 255), "necklace"),
    # Ring
    ("ring_of_the_seven_deadly_sins", "Ring of the Seven Deadly Sins", "ring", (212, 168, 56), (132, 82, 24), (218, 36, 62), "ring"),
    # Active / Handheld
    ("chorus_staff", "Chorus Staff", "hand", (152, 86, 196), (92, 48, 126), (240, 192, 255), "staff"),
    ("clot_of_time", "Clot of Time", "hand", (76, 188, 208), (32, 98, 128), (255, 224, 118), "orb"),
    ("rider_flute", "Rider Flute", "hand", (212, 182, 118), (138, 108, 62), (118, 224, 178), "flute"),
    ("shield_of_retaliation", "Shield of Retaliation", "hand", (142, 152, 172), (82, 92, 112), (242, 92, 58), "shield"),
    ("sphere_of_self_sacrifice", "Sphere of Self-Sacrifice", "hand", (188, 44, 62), (108, 18, 32), (255, 196, 128), "orb"),
]

# 5 Misc / Food items: (id, display_name, rarity, food, primary_rgb, secondary_rgb, accent_rgb, glyph_kind)
MISC_ITEMS = [
    ("relic_experience_bottle", "Relic Experience Bottle", "uncommon", None, (108, 224, 126), (48, 138, 72), (235, 255, 168), "bottle"),
    ("golden_tooth", "Golden Tooth", "uncommon", None, (242, 196, 62), (168, 118, 28), (255, 244, 178), "tooth"),
    ("pet_bone", "Pet Bone", "common", None, (238, 232, 214), (176, 166, 146), (232, 98, 98), "bone"),
    ("raw_meatball", "Raw Meatball", "common", {"nutrition": 3, "saturation": 1.8}, (188, 78, 74), (132, 44, 42), (232, 156, 142), "ball"),
    ("cooked_meatball", "Cooked Meatball", "common", {"nutrition": 8, "saturation": 12.8}, (136, 74, 44), (82, 42, 24), (212, 132, 74), "ball"),
]

GLYPHS = {
    "mantle": [
        "....11111111....",
        "...1233333321...",
        "..121133331121..",
        "..111111111111..",
        ".11112111121111.",
        ".11112111121111.",
        ".11111133111111.",
        ".11111133111111.",
        ".11111111111111.",
        ".12111111111121.",
        ".12111111111121.",
        "..121111111121..",
        "..12111..11121..",
        "...111....111...",
        "................",
        "................",
    ],
    "belt": [
        "................",
        "................",
        "................",
        "................",
        "..222222222222..",
        ".21111333311112.",
        ".21113222231112.",
        ".21113211231112.",
        ".21113222231112.",
        ".21111333311112.",
        "..222222222222..",
        "................",
        "................",
        "................",
        "................",
        "................",
    ],
    "gem": [
        "................",
        ".......33.......",
        "......3113......",
        ".....311113.....",
        "....21133112....",
        "...2113333112...",
        "..211133331112..",
        "..211113311112..",
        "..211111111112..",
        "...2111111112...",
        "....21111112....",
        ".....211112.....",
        "......2112......",
        ".......22.......",
        "................",
        "................",
    ],
    "boot": [
        "................",
        "................",
        "....222222......",
        "....211112......",
        "....213312......",
        "....211112......",
        "....211112......",
        "....21111222....",
        "....211111122...",
        "...21111111122..",
        "...21111111112..",
        "...23333333332..",
        "...22222222222..",
        "................",
        "................",
        "................",
    ],
    "mask": [
        "................",
        "................",
        "...2222222222...",
        "..211111111112..",
        "..211111111112..",
        ".21122111122112.",
        ".21122111122112.",
        ".21111133111112.",
        ".21113333331112.",
        "..211322223112..",
        "..211111111112..",
        "...2113333112...",
        "....22222222....",
        "................",
        "................",
        "................",
    ],
    "hat": [
        "................",
        "....11111111....",
        "...1111111111...",
        "..111111111111..",
        "..111211112111..",
        "..111111111111..",
        "..111111111111..",
        "...2111111112...",
        "....21111112....",
        "....23333332....",
        "....21111112....",
        "....22222222....",
        "................",
        "................",
        "................",
        "................",
    ],
    "necklace": [
        "................",
        "....22....22....",
        "...2..2..2..2...",
        "...2..2..2..2...",
        "....2..22..2....",
        ".....2....2.....",
        "......2112......",
        ".....213312.....",
        "....21333312....",
        "....21133112....",
        ".....211112.....",
        "......2112......",
        ".......22.......",
        "................",
        "................",
        "................",
    ],
    "ring": [
        "................",
        ".......33.......",
        "......3333......",
        "......2332......",
        "....22111122....",
        "...2112222112...",
        "..2112....2112..",
        "..212......212..",
        "..212......212..",
        "..2112....2112..",
        "...2112222112...",
        "....22111122....",
        "......2222......",
        "................",
        "................",
        "................",
    ],
    "staff": [
        "...........33...",
        "..........3113..",
        ".........31331..",
        "..........3113..",
        ".........2222...",
        "........212.....",
        ".......212......",
        "......212.......",
        ".....212........",
        "....212.........",
        "...212..........",
        "..212...........",
        ".212............",
        ".22.............",
        "................",
        "................",
    ],
    "orb": [
        "................",
        "................",
        ".....222222.....",
        "...2211111122...",
        "..211133311112..",
        "..211333311112..",
        "..211331111112..",
        "..211111111112..",
        "..211111111112..",
        "..211111111112..",
        "...2111111112...",
        "....22111122....",
        "......2222......",
        "................",
        "................",
        "................",
    ],
    "flute": [
        "................",
        "................",
        "................",
        "............22..",
        "..........2112..",
        "........21312...",
        ".......2112.....",
        ".....21312......",
        "....2112........",
        "..21312.........",
        ".2112...........",
        ".22.............",
        "................",
        "................",
        "................",
        "................",
    ],
    "shield": [
        "................",
        "..222222222222..",
        "..211113311112..",
        "..211133331112..",
        "..211331133112..",
        "..211331133112..",
        "..211133331112..",
        "...2111331112...",
        "...2111111112...",
        "....21111112....",
        ".....211112.....",
        "......2112......",
        ".......22.......",
        "................",
        "................",
        "................",
    ],
    "bottle": [
        "................",
        "......2222......",
        "......2332......",
        ".......22.......",
        "......2112......",
        ".....211112.....",
        "....21133112....",
        "...2113333112...",
        "...2111331112...",
        "...2111111112...",
        "...2111111112...",
        "....21111112....",
        ".....222222.....",
        "................",
        "................",
        "................",
    ],
    "tooth": [
        "................",
        "................",
        "....22222222....",
        "...2111331112...",
        "...2113331112...",
        "...2111111112...",
        "...2111111112...",
        "....21111112....",
        "....21122112....",
        "....212..212....",
        "....212..212....",
        ".....2....2.....",
        "................",
        "................",
        "................",
        "................",
    ],
    "bone": [
        "................",
        "................",
        "..........222...",
        ".........21112..",
        ".........21112..",
        "........21122...",
        ".......2112.....",
        "......2112......",
        ".....2112.......",
        "...22112........",
        "..21112.........",
        "..21112.........",
        "...222..........",
        "................",
        "................",
        "................",
    ],
    "ball": [
        "................",
        "................",
        ".....222222.....",
        "...2211111122...",
        "..211133111112..",
        "..211331111212..",
        "..211111211112..",
        "..211111111112..",
        "..212111131112..",
        "..211111111112..",
        "...2111111112...",
        "....22111122....",
        "......2222......",
        "................",
        "................",
        "................",
    ],
}


def encode_png_rgba(width: int, height: int, pixels: bytes) -> bytes:
    """Pure-stdlib PNG encoder for clean-room procedural 16x16 icons."""
    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    raw = bytearray()
    stride = width * 4
    for y in range(height):
        raw.append(0)
        raw.extend(pixels[y * stride : (y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), level=9))
        + chunk(b"IEND", b"")
    )


def render_icon(glyph_kind: str, c1: tuple[int, int, int], c2: tuple[int, int, int], c3: tuple[int, int, int]) -> bytes:
    rows = GLYPHS[glyph_kind]
    buf = bytearray()
    for row in rows:
        for ch in row:
            if ch == "1":
                buf.extend((c1[0], c1[1], c1[2], 255))
            elif ch == "2":
                buf.extend((c2[0], c2[1], c2[2], 255))
            elif ch == "3":
                buf.extend((c3[0], c3[1], c3[2], 255))
            else:
                buf.extend((0, 0, 0, 0))
    return encode_png_rgba(16, 16, bytes(buf))


def write_json(path: Path, obj: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def main() -> None:
    # Start clean so no stale/foreign namespace files ever remain
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)

    lang: dict[str, str] = {
        "effect.relics.immortality": "Immortality",
        "effect.relics.confusion": "Confusion",
        "effect.relics.paralysis": "Paralysis",
        "effect.relics.vanishing": "Vanishing",
        "effect.relics.anti_heal": "Anti-Heal",
        "effect.relics.bleeding": "Bleeding",
        "effect.relics.glitch": "Glitch",
        "effect.relics.flight": "Flight",
        "effect.relics.tremor": "Tremor",
        "effect.relics.stun": "Stun",
    }

    # 1. Generate all 20 relics
    for rid, display_name, _slot, c1, c2, c3, glyph in RELIC_ITEMS:
        lang[f"item.relics.{rid}"] = display_name

        # Horizon 26.4.1 item declaration
        write_json(
            MOD_DIR / f"data/relics/horizon/item/{rid}.json",
            {
                "template": "minecraft:emerald_block",
                "max_stack_size": 1,
                "rarity": "uncommon",
            },
        )
        # Clean-room procedural texture
        tex_path = MOD_DIR / f"assets/relics/textures/item/{rid}.png"
        tex_path.parent.mkdir(parents=True, exist_ok=True)
        tex_path.write_bytes(render_icon(glyph, c1, c2, c3))
        # Item model + 26.4.1 items definition
        write_json(
            MOD_DIR / f"assets/relics/models/item/{rid}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"relics:item/{rid}"},
            },
        )
        write_json(
            MOD_DIR / f"assets/relics/items/{rid}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"relics:item/{rid}",
                }
            },
        )

    # 2. Generate all 5 misc/food items
    for rid, display_name, rarity, food, c1, c2, c3, glyph in MISC_ITEMS:
        lang[f"item.relics.{rid}"] = display_name
        decl: dict[str, object] = {
            "template": "minecraft:paper",
            "rarity": rarity,
        }
        if food is not None:
            decl["components"] = {"minecraft:food": food}
        write_json(MOD_DIR / f"data/relics/horizon/item/{rid}.json", decl)
        tex_path = MOD_DIR / f"assets/relics/textures/item/{rid}.png"
        tex_path.parent.mkdir(parents=True, exist_ok=True)
        tex_path.write_bytes(render_icon(glyph, c1, c2, c3))
        write_json(
            MOD_DIR / f"assets/relics/models/item/{rid}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"relics:item/{rid}"},
            },
        )
        write_json(
            MOD_DIR / f"assets/relics/items/{rid}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"relics:item/{rid}",
                }
            },
        )

    # 3. Clean-room en_us lang
    write_json(MOD_DIR / "assets/relics/lang/en_us.json", lang)

    # 4. Convert the 5 Relics recipes to Horizon 26.4.1 format (string ingredients)
    recipes = {
        "cooked_meatball_from_campfire_cooking_raw_meatball": {
            "type": "minecraft:campfire_cooking",
            "category": "food",
            "ingredient": "relics:raw_meatball",
            "result": {"id": "relics:cooked_meatball", "count": 1},
            "experience": 0.35,
            "cookingtime": 600,
        },
        "cooked_meatball_from_smelting_raw_meatball": {
            "type": "minecraft:smelting",
            "category": "food",
            "ingredient": "relics:raw_meatball",
            "result": {"id": "relics:cooked_meatball", "count": 1},
            "experience": 0.35,
            "cookingtime": 200,
        },
        "cooked_meatball_from_smoking_raw_meatball": {
            "type": "minecraft:smoking",
            "category": "food",
            "ingredient": "relics:raw_meatball",
            "result": {"id": "relics:cooked_meatball", "count": 1},
            "experience": 0.35,
            "cookingtime": 100,
        },
        "gold_ingot_from_golden_tooth": {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [
                "relics:golden_tooth",
                "relics:golden_tooth",
                "relics:golden_tooth",
            ],
            "result": {"id": "minecraft:gold_ingot", "count": 1},
        },
        "gold_nugget_from_golden_tooth": {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": ["relics:golden_tooth"],
            "result": {"id": "minecraft:gold_nugget", "count": 3},
        },
    }
    for name, body in recipes.items():
        write_json(MOD_DIR / f"data/relics/recipe/{name}.json", body)

    # 5. Tags (relics own namespace + minecraft item tags only; NO foreign namespaces)
    write_json(
        MOD_DIR / "data/relics/tags/item/relic.json",
        {"replace": False, "values": [f"relics:{rid}" for rid, *_ in RELIC_ITEMS]},
    )
    write_json(
        MOD_DIR / "data/minecraft/tags/item/meat.json",
        {"replace": False, "values": ["relics:raw_meatball", "relics:cooked_meatball"]},
    )
    write_json(
        MOD_DIR / "data/minecraft/tags/item/wolf_food.json",
        {"replace": False, "values": ["relics:raw_meatball", "relics:cooked_meatball"]},
    )
    write_json(
        MOD_DIR / "data/minecraft/tags/item/piglin_loved.json",
        {"replace": False, "values": ["relics:golden_tooth"]},
    )

    print(
        f"[ARR_CLEAN_ROOM] relics: items={len(RELIC_ITEMS) + len(MISC_ITEMS)} "
        f"(relics={len(RELIC_ITEMS)}, misc={len(MISC_ITEMS)}), "
        f"recipes={len(recipes)}, tags=4, procedural_icons={len(RELIC_ITEMS) + len(MISC_ITEMS)}"
    )


if __name__ == "__main__":
    main()
