#!/usr/bin/env python3
"""Generate 100% clean-room mod/assets and mod/data for ATM: Compat (`atmcompat`).

Asset policy: ARR_USE_JAR
- NEVER extracts or copies textures, models, sounds, or lang files from the upstream jar.
- Procedurally generates minimal tier-colored 16x16 PNG textures (stdlib struct + zlib),
  clean-room Horizon 26.4.1 block/item declarations, blockstates, models, lang, loot table,
  creative tab, and pickaxe mineable tag strictly under the owned `atmcompat` namespace.
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "atmcompat"
ASSET_POLICY = "ARR_USE_JAR"


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write a clean-room RGBA PNG using only Python stdlib (no PIL, no jar assets)."""
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter byte: None
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r, g, b, a))

    def chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def make_capacitor_pixels(body: tuple[int, int, int], accent: tuple[int, int, int], glint: bool) -> list[tuple[int, int, int, int]]:
    """Clean-room 16x16 capacitor plate icon."""
    px = [(0, 0, 0, 0)] * (16 * 16)
    dark = (max(body[0] - 55, 0), max(body[1] - 55, 0), max(body[2] - 55, 0), 255)
    for y in range(16):
        for x in range(16):
            # Copper-like bottom/top pins
            if (x in (5, 6, 9, 10) and y in (1, 2, 13, 14)):
                px[y * 16 + x] = (180, 185, 195, 255)
            # Main cylindrical plate
            elif 3 <= x <= 12 and 3 <= y <= 12:
                if x in (3, 12) or y in (3, 12):
                    px[y * 16 + x] = dark
                elif y in (6, 9) or (x == 7 and 5 <= y <= 10) or (x == 8 and 5 <= y <= 10):
                    px[y * 16 + x] = (*accent, 255)
                elif glint and (x + y) % 5 == 0:
                    px[y * 16 + x] = (255, 235, 255, 255)
                else:
                    px[y * 16 + x] = (*body, 255)
    return px


def make_grinding_ball_pixels(body: tuple[int, int, int], highlight: tuple[int, int, int]) -> list[tuple[int, int, int, int]]:
    """Clean-room 16x16 shaded sphere icon."""
    px = [(0, 0, 0, 0)] * (16 * 16)
    cx, cy = 7.5, 7.5
    for y in range(16):
        for x in range(16):
            dx, dy = x - cx, y - cy
            d2 = dx * dx + dy * dy
            if d2 <= 30.0:
                if d2 >= 22.0:
                    shade = 0.58
                    px[y * 16 + x] = (
                        int(body[0] * shade),
                        int(body[1] * shade),
                        int(body[2] * shade),
                        255,
                    )
                elif (x - 5.5) ** 2 + (y - 5.2) ** 2 <= 4.0:
                    px[y * 16 + x] = (*highlight, 255)
                else:
                    t = 1.0 - (d2 / 30.0) * 0.28
                    px[y * 16 + x] = (
                        min(int(body[0] * t), 255),
                        min(int(body[1] * t), 255),
                        min(int(body[2] * t), 255),
                        255,
                    )
    return px


def make_jar_frame_pixels() -> list[tuple[int, int, int, int]]:
    """Clean-room 16x16 translucent violet-framed jar face texture."""
    px = [(0, 0, 0, 0)] * (16 * 16)
    for y in range(16):
        for x in range(16):
            border = x in (0, 1, 14, 15) or y in (0, 1, 14, 15)
            rim = y in (0, 15)
            if rim:
                px[y * 16 + x] = (126, 48, 178, 255)
            elif border:
                px[y * 16 + x] = (164, 72, 224, 255)
            elif (x + y) % 7 == 0:
                px[y * 16 + x] = (228, 200, 255, 90)
            else:
                px[y * 16 + x] = (210, 180, 240, 48)
    return px


def make_jar_source_pixels() -> list[tuple[int, int, int, int]]:
    """Clean-room 16x16 glowing arcane source liquid texture."""
    px = []
    for y in range(16):
        for x in range(16):
            wave = ((x * 3 + y * 5) % 4) * 10
            px.append((min(170 + wave, 255), min(75 + wave, 220), 255, 225))
    return px


def clean_generated() -> None:
    for sub in (MOD_DIR / "assets", MOD_DIR / "data"):
        if sub.exists():
            shutil.rmtree(sub)


def generate_data() -> dict[str, int]:
    counts = {"blocks": 0, "items": 0, "creative_tabs": 0, "loot_tables": 0, "tags": 0}

    # Block: Unobtainium Source Jar (fill property 0..=11 matching AllTheModiumSourceJarTile)
    write_json(
        MOD_DIR / "data" / NS / "horizon" / "block" / "allthemodium_source_jar.json",
        {
            "template": "minecraft:glass",
            "item": True,
            "state_properties": {
                "fill": {
                    "type": "enum",
                    "values": [str(i) for i in range(12)],
                }
            },
            "default_state": {
                "fill": "0",
            },
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:glass",
                "requires_tool": False,
                "occludes": False,
            },
            "shapes": {
                "default": [[0.125, 0.0, 0.125, 0.875, 0.9375, 0.875]],
            },
            "collision_shapes": {
                "default": [[0.125, 0.0, 0.125, 0.875, 0.9375, 0.875]],
            },
            "components": {
                "minecraft:rarity": "epic",
            },
        },
    )
    counts["blocks"] += 1

    # Items: 3 Capacitors (exact rarity + glint from EnderIOItems)
    capacitors = [
        ("allthemodium_capacitor", "rare", False),
        ("vibranium_capacitor", "epic", False),
        ("unobtainium_capacitor", "epic", True),
    ]
    for item_id, rarity, glint in capacitors:
        decl: dict[str, object] = {
            "template": "minecraft:iron_ingot",
            "rarity": rarity,
        }
        if glint:
            decl["components"] = {"minecraft:enchantment_glint_override": True}
        write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json",
            decl,
        )
        counts["items"] += 1

    # Items: 3 Grinding Balls (upstream EnderIOItems uses registerSimpleItem -> common rarity)
    grinding_balls = [
        ("allthemodium_grinding_ball", "common"),
        ("vibranium_grinding_ball", "common"),
        ("unobtainium_grinding_ball", "common"),
    ]
    for item_id, rarity in grinding_balls:
        write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json",
            {
                "template": "minecraft:clay_ball",
                "rarity": rarity,
            },
        )
        counts["items"] += 1

    # Creative tab
    write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "compat.json",
        {
            "title": "ATM: Compat",
            "icon": {
                "id": f"{NS}:unobtainium_capacitor",
                "components": {"minecraft:enchantment_glint_override": True},
            },
            "items": [
                f"{NS}:allthemodium_source_jar",
                f"{NS}:allthemodium_capacitor",
                f"{NS}:vibranium_capacitor",
                f"{NS}:unobtainium_capacitor",
                f"{NS}:allthemodium_grinding_ball",
                f"{NS}:vibranium_grinding_ball",
                f"{NS}:unobtainium_grinding_ball",
            ],
        },
    )
    counts["creative_tabs"] += 1

    # Block loot table (Horizon 26.4.1 self-drop preserving custom name and Source component
    # returned by SourceJarPart::block_entity_collect_components).
    write_json(
        MOD_DIR / "data" / NS / "loot_table" / "blocks" / "allthemodium_source_jar.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": f"{NS}:allthemodium_source_jar",
                            "modifier": {
                                "type": "minecraft:copy_components",
                                "source": "block_entity",
                                "include": [
                                    "minecraft:custom_name",
                                    f"{NS}:source_contents",
                                ],
                            },
                        }
                    ],
                }
            ],
            "random_sequence": f"{NS}:blocks/allthemodium_source_jar",
        },
    )
    counts["loot_tables"] += 1

    # Pickaxe mineable tag (vanilla tag append allowed by Horizon fence)
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {
            "values": [
                {"id": f"{NS}:allthemodium_source_jar", "required": False},
            ]
        },
    )
    counts["tags"] += 1

    return counts


def generate_assets() -> dict[str, int]:
    counts = {"textures": 0, "models": 0, "blockstates": 0, "items": 0, "lang": 0}

    # Clean-room procedural textures
    write_png_rgba(MOD_DIR / "assets" / NS / "textures" / "block" / "source_jar_frame.png", 16, 16, make_jar_frame_pixels())
    write_png_rgba(MOD_DIR / "assets" / NS / "textures" / "block" / "source_jar_source.png", 16, 16, make_jar_source_pixels())
    counts["textures"] += 2

    cap_palettes = {
        "allthemodium_capacitor": ((235, 178, 42), (255, 232, 130), False),
        "vibranium_capacitor": ((38, 198, 178), (150, 250, 235), False),
        "unobtainium_capacitor": ((168, 72, 224), (240, 165, 255), True),
    }
    for item_id, (body, accent, glint) in cap_palettes.items():
        write_png_rgba(
            MOD_DIR / "assets" / NS / "textures" / "item" / f"{item_id}.png",
            16,
            16,
            make_capacitor_pixels(body, accent, glint),
        )
        counts["textures"] += 1

    ball_palettes = {
        "allthemodium_grinding_ball": ((235, 178, 42), (255, 245, 195)),
        "vibranium_grinding_ball": ((38, 198, 178), (200, 255, 248)),
        "unobtainium_grinding_ball": ((168, 72, 224), (248, 212, 255)),
    }
    for item_id, (body, highlight) in ball_palettes.items():
        write_png_rgba(
            MOD_DIR / "assets" / NS / "textures" / "item" / f"{item_id}.png",
            16,
            16,
            make_grinding_ball_pixels(body, highlight),
        )
        counts["textures"] += 1

    # Source Jar block models for fill=0..=11
    variants: dict[str, dict[str, str]] = {}
    for fill in range(12):
        elements = [
            {
                "from": [2, 0, 2],
                "to": [14, 15, 14],
                "faces": {
                    side: {"texture": "#frame"}
                    for side in ("north", "south", "east", "west", "up", "down")
                },
            }
        ]
        if fill > 0:
            top_y = min(1 + fill, 14)
            elements.append(
                {
                    "from": [3, 1, 3],
                    "to": [13, top_y, 13],
                    "faces": {
                        side: {"texture": "#source"}
                        for side in ("north", "south", "east", "west", "up", "down")
                    },
                }
            )
        write_json(
            MOD_DIR / "assets" / NS / "models" / "block" / f"source_jar_fill_{fill}.json",
            {
                "textures": {
                    "frame": f"{NS}:block/source_jar_frame",
                    "source": f"{NS}:block/source_jar_source",
                    "particle": f"{NS}:block/source_jar_frame",
                },
                "elements": elements,
            },
        )
        variants[f"fill={fill}"] = {"model": f"{NS}:block/source_jar_fill_{fill}"}
        counts["models"] += 1

    write_json(
        MOD_DIR / "assets" / NS / "blockstates" / "allthemodium_source_jar.json",
        {"variants": variants},
    )
    counts["blockstates"] += 1

    # Horizon 26.4.1 item model definitions
    write_json(
        MOD_DIR / "assets" / NS / "items" / "allthemodium_source_jar.json",
        {"model": {"type": "minecraft:model", "model": f"{NS}:block/source_jar_fill_0"}},
    )
    counts["items"] += 1

    for item_id in list(cap_palettes) + list(ball_palettes):
        write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{item_id}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{item_id}"},
            },
        )
        counts["models"] += 1
        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{item_id}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{item_id}"}},
        )
        counts["items"] += 1

    # Clean-room en_us lang file (matching upstream display names, authored fresh)
    write_json(
        MOD_DIR / "assets" / NS / "lang" / "en_us.json",
        {
            f"block.{NS}.allthemodium_source_jar": "Unobtainium Source Jar",
            f"item.{NS}.allthemodium_capacitor": "Modial Capacitor",
            f"item.{NS}.vibranium_capacitor": "Vibranic Capacitor",
            f"item.{NS}.unobtainium_capacitor": "Unobtained Capacitor",
            f"item.{NS}.allthemodium_grinding_ball": "Modium Grinding Ball",
            f"item.{NS}.vibranium_grinding_ball": "Vibranium Grinding Ball",
            f"item.{NS}.unobtainium_grinding_ball": "Unobtainium Grinding Ball",
        },
    )
    counts["lang"] += 1

    # Atlas definition registering all owned textures into minecraft:blocks
    atlas_resources = [
        f"{NS}:block/source_jar_frame",
        f"{NS}:block/source_jar_source",
        *[f"{NS}:item/{item_id}" for item_id in cap_palettes],
        *[f"{NS}:item/{item_id}" for item_id in ball_palettes],
    ]
    write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "single", "resource": res}
                for res in atlas_resources
            ]
        },
    )
    counts["atlas"] = 1

    return counts


def main() -> None:
    clean_generated()
    data_counts = generate_data()
    asset_counts = generate_assets()
    print(f"[{ASSET_POLICY}] clean-room content generated: data={data_counts} assets={asset_counts}")


if __name__ == "__main__":
    main()
