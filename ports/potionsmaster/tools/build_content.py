#!/usr/bin/env python3
"""Generate clean-room data/ and procedural assets/ for PotionsMaster.

Asset policy: ARR_USE_JAR
NEVER copies textures, models, sounds, or lang files from the upstream jar.
Every JSON definition and PNG texture emitted here is clean-room generated.
"""
from __future__ import annotations

import json
import math
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
ASSETS_DIR = MOD_DIR / "assets"
MOD_ID = "potionsmaster"

ORE_SIGHT_DURATION_TICKS = 2500

# All 22 ATM10 Aeronautics OreSight entries (10 vanilla + 12 modded ATM10A ores).
# Tuple: (entry_name, display_name, ore_tag, rgb_24bit, vanilla_recipe_item_or_none)
ORES: list[tuple[str, str, str, int, str | None]] = [
    ("coal", "Coal", "c:ores/coal", 0x202020, "minecraft:coal"),
    ("copper", "Copper", "c:ores/copper", 0xB7703A, "minecraft:raw_copper"),
    ("iron", "Iron", "c:ores/iron", 0xE4C0AA, "minecraft:raw_iron"),
    ("gold", "Gold", "c:ores/gold", 0xD4AF37, "minecraft:raw_gold"),
    ("redstone", "Redstone", "c:ores/redstone", 0xFF0000, "minecraft:redstone"),
    ("lapis", "Lapis Lazuli", "c:ores/lapis", 0x0000FF, "minecraft:lapis_lazuli"),
    ("emerald", "Emerald", "c:ores/emerald", 0x00FF00, "minecraft:emerald"),
    ("diamond", "Diamond", "c:ores/diamond", 0x3DDBE3, "minecraft:diamond"),
    ("quartz", "Quartz", "c:ores/quartz", 0xFFFFFF, "minecraft:quartz"),
    ("netherite_scrap", "Netherite", "c:ores/netherite_scrap", 0xFFA500, "minecraft:netherite_scrap"),
    # 12 modded ATM10A ores (use #c:ores/<name> tag in recipes; no foreign mod namespaces required)
    ("allthemodium", "Allthemodium", "c:ores/allthemodium", 0xFED95A, None),
    ("aluminum", "Aluminum", "c:ores/aluminum", 0xE3E3E3, None),
    ("lead", "Lead", "c:ores/lead", 0x7C8CC6, None),
    ("nickel", "Nickel", "c:ores/nickel", 0xA9A984, None),
    ("osmium", "Osmium", "c:ores/osmium", 0x0000CC, None),
    ("platinum", "Platinum", "c:ores/platinum", 0xB5B5FF, None),
    ("silver", "Silver", "c:ores/silver", 0xA4E0E7, None),
    ("tin", "Tin", "c:ores/tin", 0xF27273, None),
    ("unobtainium", "Unobtainium", "c:ores/unobtainium", 0xD152E3, None),
    ("uranium", "Uranium", "c:ores/uranium", 0x7EE778, None),
    ("vibranium", "Vibranium", "c:ores/vibranium", 0x26DE88, None),
    ("zinc", "Zinc", "c:ores/zinc", 0xB5B575, None),
]

CURES: list[tuple[str, str, str, int, int]] = [
    ("bezoar", "Bezoar", "minecraft:poison", 0x8B775A, 0x564833),
    ("gallbladder", "Gallbladder", "minecraft:mining_fatigue", 0x6F8B3D, 0x455823),
    ("activated_charcoal", "Activated Charcoal", "minecraft:wither", 0x2D2D32, 0x161619),
]


def write_json(path: Path, payload: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")


def write_png(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Minimal clean-room RGBA PNG encoder using only Python stdlib."""
    assert len(pixels) == width * height
    path.parent.mkdir(parents=True, exist_ok=True)
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type 0 (None)
        row_start = y * width
        for r, g, b, a in pixels[row_start : row_start + width]:
            raw.extend((max(0, min(255, r)), max(0, min(255, g)), max(0, min(255, b)), max(0, min(255, a))))

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.write_bytes(png)


def rgb_tuple(rgb: int) -> tuple[int, int, int]:
    return ((rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF)


def shade(color: tuple[int, int, int], factor: float, lift: int = 0) -> tuple[int, int, int]:
    r, g, b = color
    return (
        max(0, min(255, int(r * factor) + lift)),
        max(0, min(255, int(g * factor) + lift)),
        max(0, min(255, int(b * factor) + lift)),
    )


def hash2d(x: int, y: int, seed: int) -> float:
    n = (x * 374761393 + y * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0


def make_powder_png(path: Path, rgb: int, calcinated: bool, seed: int) -> None:
    base = rgb_tuple(rgb)
    # Keep very dark colors (e.g. coal 0x202020) clearly visible with rim highlights.
    bright = shade(base, 1.15, lift=42 if max(base) < 80 else 28)
    dark = shade(base, 0.58)
    outline = shade(base, 0.35)
    pixels: list[tuple[int, int, int, int]] = [(0, 0, 0, 0)] * 256
    for y in range(16):
        for x in range(16):
            # Mound silhouette centered around (7.5, 10.5)
            dx = (x - 7.5) / 5.7
            dy = (y - 10.8) / 3.9 if y >= 10 else (y - 10.8) / 6.3
            dist = dx * dx + dy * dy
            noise = (hash2d(x, y, seed) - 0.5) * 0.22
            if dist + noise <= 0.92 and y >= 4 and y <= 13:
                if dist + noise > 0.72:
                    c = outline
                else:
                    n = hash2d(x, y, seed + 17)
                    lit = (1.0 - (y - 4.0) / 9.0) * 0.55 + (1.0 - abs(x - 6.5) / 6.5) * 0.25 + n * 0.28
                    if lit > 0.78:
                        c = bright
                    elif lit < 0.38:
                        c = dark
                    else:
                        c = base
                    if calcinated and ((x + y) % 5 == 0 and n > 0.58):
                        # Warm glowing ember fleck for calcinated ore powders
                        c = (
                            min(255, int(c[0] * 0.55 + 255 * 0.45)),
                            min(255, int(c[1] * 0.55 + 230 * 0.45)),
                            min(255, int(c[2] * 0.55 + 150 * 0.45)),
                        )
                pixels[y * 16 + x] = (*c, 255)
            elif calcinated and y >= 2 and y <= 13 and hash2d(x, y, seed + 99) > 0.955 and dist < 1.85:
                # Subtle floating spark above calcinated mound
                pixels[y * 16 + x] = (255, 240, 170, 220)
    write_png(path, 16, 16, pixels)


def make_effect_icon_png(path: Path, rgb: int) -> None:
    """Clean-room 18x18 OreSight eye/prism icon tinted with the ore color."""
    base = rgb_tuple(rgb)
    bright = shade(base, 1.2, lift=55 if max(base) < 90 else 30)
    dark = shade(base, 0.45)
    pixels: list[tuple[int, int, int, int]] = [(0, 0, 0, 0)] * (18 * 18)
    cx, cy = 8.5, 8.5
    for y in range(18):
        for x in range(18):
            nx = (x - cx) / 7.5
            ny = (y - cy) / 4.8
            eye = (nx * nx) + (ny * ny) * (1.0 + 0.45 * abs(nx))
            iris = math.hypot(x - cx, y - cy)
            if eye <= 1.0:
                if eye >= 0.78:
                    pixels[y * 18 + x] = (28, 30, 38, 255)
                elif iris <= 1.7:
                    pixels[y * 18 + x] = (18, 18, 24, 255)
                elif iris <= 3.7:
                    if x == 7 and y == 7:
                        pixels[y * 18 + x] = (255, 255, 255, 255)
                    elif y < 9:
                        pixels[y * 18 + x] = (*bright, 255)
                    else:
                        pixels[y * 18 + x] = (*base, 255)
                elif iris <= 4.3:
                    pixels[y * 18 + x] = (*dark, 255)
                else:
                    pixels[y * 18 + x] = (232, 236, 242, 255)
    write_png(path, 18, 18, pixels)


def make_pestle_png(path: Path) -> None:
    pixels: list[tuple[int, int, int, int]] = [(0, 0, 0, 0)] * 256
    for y in range(16):
        for x in range(16):
            # Diagonal quartz shaft with cyan diamond grinding tip at bottom-left
            d = abs((x + y) - 15)
            if 2 <= x <= 13 and 2 <= y <= 13 and d <= 1:
                if x <= 5 and y >= 10:
                    c = (61, 219, 227) if (x + y) % 2 == 0 else (34, 155, 170)
                elif x >= 11 and y <= 4:
                    c = (245, 245, 250)
                elif d == 0:
                    c = (235, 232, 226)
                else:
                    c = (182, 176, 170)
                pixels[y * 16 + x] = (*c, 255)
    # Diamond bulb head at (3..5, 10..12)
    for y in range(10, 14):
        for x in range(2, 6):
            if (x, y) in {(2, 10), (5, 13)}:
                continue
            c = (130, 245, 250) if (x == 3 and y == 11) else (61, 219, 227) if y < 13 else (28, 130, 145)
            pixels[y * 16 + x] = (*c, 255)
    write_png(path, 16, 16, pixels)


def make_orb_item_png(path: Path, rgb: int, dark_rgb: int, seed: int) -> None:
    base = rgb_tuple(rgb)
    dark = rgb_tuple(dark_rgb)
    bright = shade(base, 1.25, lift=25)
    pixels: list[tuple[int, int, int, int]] = [(0, 0, 0, 0)] * 256
    for y in range(16):
        for x in range(16):
            dist = math.hypot((x - 7.5) / 5.2, (y - 8.0) / 4.8)
            n = hash2d(x, y, seed)
            if dist + (n - 0.5) * 0.16 <= 1.0:
                if dist > 0.80:
                    c = dark
                elif x < 7 and y < 8 and n > 0.35:
                    c = bright
                elif n > 0.72:
                    c = dark
                else:
                    c = base
                pixels[y * 16 + x] = (*c, 255)
    write_png(path, 16, 16, pixels)


def make_mortar_textures(tex_dir: Path) -> None:
    # Mortar side (stone bowl exterior)
    side: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            n = hash2d(x, y, 701)
            base = 128 + int((n - 0.5) * 26)
            if y < 2:
                base += 18
            elif y > 13:
                base -= 22
            side.append((base, base - 2, base - 5, 255))
    write_png(tex_dir / "mortar_side.png", 16, 16, side)

    # Mortar top (stone rim + dark recessed cavity)
    top: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            n = hash2d(x, y, 702)
            inside = 3 <= x <= 12 and 3 <= y <= 12
            base = (68 if inside else 142) + int((n - 0.5) * 22)
            top.append((base, base - 2, base - 4, 255))
    write_png(tex_dir / "mortar_top.png", 16, 16, top)

    # Mortar bottom
    bottom: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            n = hash2d(x, y, 703)
            base = 104 + int((n - 0.5) * 20)
            bottom.append((base, base - 2, base - 4, 255))
    write_png(tex_dir / "mortar_bottom.png", 16, 16, bottom)


def write_item_assets(item_id: str, texture_id: str) -> None:
    write_json(
        ASSETS_DIR / MOD_ID / "models" / "item" / f"{item_id}.json",
        {"parent": "minecraft:item/generated", "textures": {"layer0": texture_id}},
    )
    write_json(
        ASSETS_DIR / MOD_ID / "items" / f"{item_id}.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD_ID}:item/{item_id}"}},
    )


def build_all() -> dict[str, int]:
    # Clean previous generated outputs so stale files never linger.
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)

    counts = {
        "blocks": 0,
        "items": 0,
        "mob_effects": 0,
        "potions": 0,
        "recipes": 0,
        "textures": 0,
        "loot_tables": 0,
    }

    # --- 1. Mortar block (tile_mortar) ---
    write_json(
        DATA_DIR / MOD_ID / "horizon" / "block" / "tile_mortar.json",
        {
            "template": "minecraft:stone",
            "item": True,
            "use_block_description_prefix": True,
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 2.0,
                "sounds": "minecraft:stone",
                "requires_tool": False,
                "occludes": False,
            },
            "shapes": {
                "default": [[0.1875, 0.0, 0.1875, 0.8125, 0.3125, 0.8125]],
            },
            "components": {
                "minecraft:max_stack_size": 1,
            },
        },
    )
    counts["blocks"] += 1

    write_json(
        DATA_DIR / MOD_ID / "loot_table" / "blocks" / "tile_mortar.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{MOD_ID}:tile_mortar"}],
                }
            ],
            "random_sequence": f"{MOD_ID}:blocks/tile_mortar",
        },
    )
    counts["loot_tables"] += 1

    write_json(
        DATA_DIR / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": [f"{MOD_ID}:tile_mortar"]},
    )

    # Clean-room blockstate & stepped bowl model matching [3,0,3]-[13,5,13]
    write_json(
        ASSETS_DIR / MOD_ID / "blockstates" / "tile_mortar.json",
        {"variants": {"": {"model": f"{MOD_ID}:block/tile_mortar"}}},
    )
    write_json(
        ASSETS_DIR / MOD_ID / "models" / "block" / "tile_mortar.json",
        {
            "textures": {
                "side": f"{MOD_ID}:block/mortar_side",
                "top": f"{MOD_ID}:block/mortar_top",
                "bottom": f"{MOD_ID}:block/mortar_bottom",
                "particle": f"{MOD_ID}:block/mortar_side",
            },
            "elements": [
                {
                    "from": [3, 0, 3],
                    "to": [13, 2, 13],
                    "faces": {
                        "north": {"texture": "#side"},
                        "south": {"texture": "#side"},
                        "east": {"texture": "#side"},
                        "west": {"texture": "#side"},
                        "up": {"texture": "#top"},
                        "down": {"texture": "#bottom"},
                    },
                },
                {
                    "from": [3, 2, 3],
                    "to": [13, 5, 5],
                    "faces": {
                        "north": {"texture": "#side"},
                        "south": {"texture": "#side"},
                        "east": {"texture": "#side"},
                        "west": {"texture": "#side"},
                        "up": {"texture": "#top"},
                    },
                },
                {
                    "from": [3, 2, 11],
                    "to": [13, 5, 13],
                    "faces": {
                        "north": {"texture": "#side"},
                        "south": {"texture": "#side"},
                        "east": {"texture": "#side"},
                        "west": {"texture": "#side"},
                        "up": {"texture": "#top"},
                    },
                },
                {
                    "from": [3, 2, 5],
                    "to": [5, 5, 11],
                    "faces": {
                        "east": {"texture": "#side"},
                        "west": {"texture": "#side"},
                        "up": {"texture": "#top"},
                    },
                },
                {
                    "from": [11, 2, 5],
                    "to": [13, 5, 11],
                    "faces": {
                        "east": {"texture": "#side"},
                        "west": {"texture": "#side"},
                        "up": {"texture": "#top"},
                    },
                },
            ],
        },
    )
    write_json(
        ASSETS_DIR / MOD_ID / "models" / "item" / "tile_mortar.json",
        {"parent": f"{MOD_ID}:block/tile_mortar"},
    )
    write_json(
        ASSETS_DIR / MOD_ID / "items" / "tile_mortar.json",
        {"model": {"type": "minecraft:model", "model": f"{MOD_ID}:item/tile_mortar"}},
    )
    make_mortar_textures(ASSETS_DIR / MOD_ID / "textures" / "block")
    counts["textures"] += 3

    # --- 2. Core tool & ingredient items ---
    write_json(
        DATA_DIR / MOD_ID / "horizon" / "item" / "pestle.json",
        {
            "template": "minecraft:stick",
            "max_stack_size": 1,
            "crafting_remainder": f"{MOD_ID}:pestle",
        },
    )
    make_pestle_png(ASSETS_DIR / MOD_ID / "textures" / "item" / "pestle.png")
    write_item_assets("pestle", f"{MOD_ID}:item/pestle")
    counts["items"] += 1
    counts["textures"] += 1

    write_json(
        DATA_DIR / MOD_ID / "horizon" / "item" / "ender_powder.json",
        {
            "template": "minecraft:glowstone_dust",
            "max_stack_size": 16,
        },
    )
    make_powder_png(ASSETS_DIR / MOD_ID / "textures" / "item" / "ender_powder.png", 0x2A9D8F, False, 101)
    write_item_assets("ender_powder", f"{MOD_ID}:item/ender_powder")
    counts["items"] += 1
    counts["textures"] += 1

    # --- 3. Cure foods (bezoar, gallbladder, activated_charcoal) ---
    for idx, (item_id, _name, cures_effect, rgb, dark_rgb) in enumerate(CURES):
        write_json(
            DATA_DIR / MOD_ID / "horizon" / "item" / f"{item_id}.json",
            {
                "template": "minecraft:dried_kelp",
                "max_stack_size": 16,
                "components": {
                    "minecraft:food": {
                        "nutrition": 1,
                        "saturation": 1.0,
                        "can_always_eat": True,
                    },
                    "minecraft:consumable": {
                        "consume_seconds": 0.8,
                        "animation": "eat",
                        "sound": "minecraft:entity.generic.eat",
                        "has_consume_particles": True,
                        "on_consume_effects": [
                            {
                                "type": "minecraft:remove_effects",
                                "effects": cures_effect,
                            }
                        ],
                    },
                },
            },
        )
        make_orb_item_png(
            ASSETS_DIR / MOD_ID / "textures" / "item" / f"{item_id}.png",
            rgb,
            dark_rgb,
            200 + idx * 13,
        )
        write_item_assets(item_id, f"{MOD_ID}:item/{item_id}")
        counts["items"] += 1
        counts["textures"] += 1

    # --- 4. Core crafting recipes (26.4.1 flat ingredient format) ---
    write_json(
        DATA_DIR / MOD_ID / "recipe" / "pestle.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": [" W ", " W ", " o "],
            "key": {
                "W": "minecraft:quartz",
                "o": "minecraft:diamond",
            },
            "result": {"id": f"{MOD_ID}:pestle", "count": 1},
        },
    )
    write_json(
        DATA_DIR / MOD_ID / "recipe" / "tile_mortar.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": [" W ", "WoW", " W "],
            "key": {
                "W": "minecraft:brick",
                "o": "minecraft:stone",
            },
            "result": {"id": f"{MOD_ID}:tile_mortar", "count": 1},
        },
    )
    write_json(
        DATA_DIR / MOD_ID / "recipe" / "ender_powder.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [
                f"{MOD_ID}:pestle",
                "minecraft:ender_pearl",
                f"{MOD_ID}:tile_mortar",
            ],
            "result": {"id": f"{MOD_ID}:ender_powder", "count": 1},
        },
    )
    counts["recipes"] += 3

    # --- 5. OreSight powders, calcinated powders, mob effects, potions, recipes ---
    creative_items: list[str] = [
        f"{MOD_ID}:tile_mortar",
        f"{MOD_ID}:pestle",
        f"{MOD_ID}:ender_powder",
        f"{MOD_ID}:bezoar",
        f"{MOD_ID}:gallbladder",
        f"{MOD_ID}:activated_charcoal",
    ]
    lang: dict[str, str] = {
        f"itemGroup.{MOD_ID}": "PotionsMaster",
        f"block.{MOD_ID}.tile_mortar": "Mortar",
        f"item.{MOD_ID}.pestle": "Pestle",
        f"item.{MOD_ID}.ender_powder": "Ender Powder",
        f"item.{MOD_ID}.bezoar": "Bezoar",
        f"item.{MOD_ID}.gallbladder": "Polar Bear Gall Bladder",
        f"item.{MOD_ID}.activated_charcoal": "Activated Charcoal",
        "bezoar.effect": "Cures Poison",
        "bladder.effect": "Cures Mining Fatigue",
        "charcoal.effect": "Cures Wither",
        "quick.snack": "Fast to eat!",
    }

    for idx, (entry, display, ore_tag, rgb, vanilla_item) in enumerate(ORES):
        base_id = f"{entry}_oresight_powder"
        calc_id = f"calcinated_{entry}_oresight_powder"
        eff_id = f"{entry}_sight"
        pot_id = f"{entry}_sight_potion"

        # Base powder
        write_json(
            DATA_DIR / MOD_ID / "horizon" / "item" / f"{base_id}.json",
            {"template": "minecraft:sugar"},
        )
        make_powder_png(
            ASSETS_DIR / MOD_ID / "textures" / "item" / f"{base_id}.png",
            rgb,
            False,
            300 + idx * 17,
        )
        write_item_assets(base_id, f"{MOD_ID}:item/{base_id}")
        creative_items.append(f"{MOD_ID}:{base_id}")
        counts["items"] += 1
        counts["textures"] += 1

        # Calcinated powder
        write_json(
            DATA_DIR / MOD_ID / "horizon" / "item" / f"{calc_id}.json",
            {"template": "minecraft:glowstone_dust"},
        )
        make_powder_png(
            ASSETS_DIR / MOD_ID / "textures" / "item" / f"{calc_id}.png",
            rgb,
            True,
            500 + idx * 19,
        )
        write_item_assets(calc_id, f"{MOD_ID}:item/{calc_id}")
        creative_items.append(f"{MOD_ID}:{calc_id}")
        counts["items"] += 1
        counts["textures"] += 1

        # Mob effect
        write_json(
            DATA_DIR / MOD_ID / "horizon" / "mob_effect" / f"{eff_id}.json",
            {"category": "beneficial", "color": rgb},
        )
        make_effect_icon_png(
            ASSETS_DIR / MOD_ID / "textures" / "mob_effect" / f"{eff_id}.png",
            rgb,
        )
        counts["mob_effects"] += 1
        counts["textures"] += 1

        # Potion (2500 ticks = 125 seconds, amplifier 0)
        write_json(
            DATA_DIR / MOD_ID / "horizon" / "potion" / f"{pot_id}.json",
            {
                "name": pot_id,
                "effects": [
                    {
                        "id": f"{MOD_ID}:{eff_id}",
                        "duration": ORE_SIGHT_DURATION_TICKS,
                        "amplifier": 0,
                    }
                ],
            },
        )
        counts["potions"] += 1

        # Shapeless ore powder crafting recipe (vanilla ores only in static data/).
        # The 12 cross-mod ATM10A ores (allthemodium/alltheores) are emitted dynamically in
        # mod/src/optional_data.rs via Hooks::data_pack_files only when their owning mod is loaded,
        # avoiding unresolved #c:ores/* warnings in standalone worlds.
        if vanilla_item is not None:
            write_json(
                DATA_DIR / MOD_ID / "recipe" / f"{base_id}.json",
                {
                    "type": "minecraft:crafting_shapeless",
                    "category": "misc",
                    "group": f"{MOD_ID}:ore_powder",
                    "ingredients": [
                        f"{MOD_ID}:pestle",
                        f"{MOD_ID}:tile_mortar",
                        "minecraft:glowstone",
                        f"{MOD_ID}:ender_powder",
                        vanilla_item,
                    ],
                    "result": {"id": f"{MOD_ID}:{base_id}", "count": 1},
                },
            )
            counts["recipes"] += 1

        # Blasting recipe: base powder -> calcinated powder (xp=0.1, cookingtime=100)
        write_json(
            DATA_DIR / MOD_ID / "recipe" / f"{base_id}_blasting.json",
            {
                "type": "minecraft:blasting",
                "category": "misc",
                "ingredient": f"{MOD_ID}:{base_id}",
                "result": {"id": f"{MOD_ID}:{calc_id}", "count": 1},
                "experience": 0.1,
                "cookingtime": 100,
            },
        )
        counts["recipes"] += 1

        # Note: All 66 minecraft:brewing recipes (mundane -> base -> splash -> lingering)
        # are emitted via Hooks::data_pack_files under recipe/minecraft:brewing/ so Horizon's
        # Brewing::load registers them without generic mod-recipe validation errors.

        # English lang keys
        lang[f"item.{MOD_ID}.{base_id}"] = f"{display} OreSight Powder"
        lang[f"item.{MOD_ID}.{calc_id}"] = f"Calcinated {display} OreSight Powder"
        lang[f"effect.{MOD_ID}.{eff_id}"] = f"{display}Sight"
        lang[f"item.minecraft.potion.effect.{pot_id}"] = f"Potion of {display}Sight"
        lang[f"item.minecraft.splash_potion.effect.{pot_id}"] = f"Splash Potion of {display}Sight"
        lang[f"item.minecraft.lingering_potion.effect.{pot_id}"] = f"Lingering Potion of {display}Sight"
        lang[f"item.minecraft.tipped_arrow.effect.{pot_id}"] = f"Arrow of {display}Sight"

    # --- 6. Clean-room block/item texture atlas, creative tab & lang ---
    atlas_sources = [
        {"type": "minecraft:single", "resource": f"{MOD_ID}:block/mortar_side"},
        {"type": "minecraft:single", "resource": f"{MOD_ID}:block/mortar_top"},
        {"type": "minecraft:single", "resource": f"{MOD_ID}:block/mortar_bottom"},
        {"type": "minecraft:single", "resource": f"{MOD_ID}:item/pestle"},
        {"type": "minecraft:single", "resource": f"{MOD_ID}:item/ender_powder"},
    ]
    for item_id, *_ in CURES:
        atlas_sources.append({"type": "minecraft:single", "resource": f"{MOD_ID}:item/{item_id}"})
    for entry, *_ in ORES:
        atlas_sources.append({"type": "minecraft:single", "resource": f"{MOD_ID}:item/{entry}_oresight_powder"})
        atlas_sources.append({"type": "minecraft:single", "resource": f"{MOD_ID}:item/calcinated_{entry}_oresight_powder"})
    write_json(
        ASSETS_DIR / "minecraft" / "atlases" / "blocks.json",
        {"sources": atlas_sources},
    )
    write_json(
        DATA_DIR / MOD_ID / "horizon" / "creative_tab" / "creative_tab.json",
        {
            "title": "PotionsMaster",
            "icon": "minecraft:brewing_stand",
            "items": creative_items,
        },
    )
    write_json(ASSETS_DIR / MOD_ID / "lang" / "en_us.json", lang)

    return counts


def main() -> None:
    counts = build_all()
    print(f"[CLEAN-ROOM ARR] Built PotionsMaster content & procedural assets: {counts}")


if __name__ == "__main__":
    main()
