#!/usr/bin/env python3
"""Generate 100% clean-room mod/data and procedural mod/assets for ME Requester.

Asset policy: COPY_ASSETS
- Upstream `merequester-neoforge-1.21.1-1.5.0.jar` is LGPL-3.0-only with no ARR asset restriction.
- Legally inlined upstream textures, models, and locales live under `mod/assets/merequester/`;
  no `[[jar]]` section is used in `mod/horizon-mod.toml`.
- Preserves existing inlined upstream assets while regenerating Horizon 26.4.1 data/overrides,
  self-drop loot table, and the `minecraft:mineable/pickaxe` block tag.
- Foreign-namespace items/tags/recipes (ae2, ae2wtlib) are intentionally omitted so
  no cross-mod namespace collisions or broken recipe refs occur.
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "merequester"


def write_json(path: Path, obj: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def write_png(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write an RGBA PNG using only Python stdlib."""
    assert len(pixels) == width * height
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter byte: None
        for x in range(width):
            r, g, b, a = pixels[y * width + x]
            raw.extend((r, g, b, a))

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def make_requester_texture(active: bool) -> list[tuple[int, int, int, int]]:
    """Clean-room procedural metallic casing texture with status indicator bars."""
    pixels: list[tuple[int, int, int, int]] = []
    border = (62, 70, 82, 255)
    trim = (98, 110, 126, 255)
    face = (164, 174, 186, 255)
    recess = (38, 44, 54, 255)
    accent = (72, 224, 198, 255) if active else (58, 124, 168, 255)
    led = (240, 208, 72, 255) if active else (72, 168, 108, 255)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                pixels.append(border)
            elif x in (1, 14) or y in (1, 14):
                pixels.append(trim)
            elif 3 <= x <= 12 and 3 <= y <= 12:
                if y in (4, 6, 8, 10, 12) and 4 <= x <= 11:
                    if x == 4:
                        pixels.append(led if (y % 4 == 0 or active) else accent)
                    elif x <= 9:
                        pixels.append(accent)
                    else:
                        pixels.append(recess)
                else:
                    pixels.append(recess)
            else:
                pixels.append(face)
    return pixels


def make_terminal_texture(wireless: bool) -> list[tuple[int, int, int, int]]:
    """Clean-room procedural terminal item icon texture (16x16 RGBA)."""
    transparent = (0, 0, 0, 0)
    frame = (70, 78, 92, 255)
    screen = (26, 40, 56, 255)
    glow = (96, 232, 212, 255) if not wireless else (188, 130, 255, 255)
    antenna = (196, 206, 220, 255)
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            if wireless and x in (7, 8) and 1 <= y <= 3:
                pixels.append(antenna)
            elif wireless and y == 1 and x in (5, 10):
                pixels.append(glow)
            elif 3 <= x <= 12 and 4 <= y <= 13:
                if x in (3, 12) or y in (4, 13):
                    pixels.append(frame)
                elif y in (6, 8, 10) and 5 <= x <= 10:
                    pixels.append(glow)
                else:
                    pixels.append(screen)
            else:
                pixels.append(transparent)
    return pixels


def generate_data() -> None:
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)

    # Horizon 26.4.1 block declaration (AEBaseBlock.metalProps equivalent, sounds = real block id)
    write_json(
        data_dir / NS / "horizon" / "block" / "requester.json",
        {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 2.2,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:iron_block",
                "requires_tool": False,
            },
            "state_properties": {
                "active": {"type": "boolean"},
                "facing": {
                    "type": "enum",
                    "values": ["north", "east", "south", "west", "up", "down"],
                },
                "spin": {
                    "type": "enum",
                    "values": ["0", "1", "2", "3"],
                },
            },
            "default_state": {
                "active": "false",
                "facing": "north",
                "spin": "0",
            },
        },
    )

    # Horizon 26.4.1 item declarations
    write_json(
        data_dir / NS / "horizon" / "item" / "requester_terminal.json",
        {"template": "minecraft:iron_ingot"},
    )
    write_json(
        data_dir / NS / "horizon" / "item" / "wireless_requester_terminal.json",
        {"template": "minecraft:iron_ingot", "max_stack_size": 1},
    )

    # Self-drop block loot table (MC 26.4.1 schema: singular condition object, integer rolls)
    write_json(
        data_dir / NS / "loot_table" / "blocks" / "requester.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:requester"}],
                    "rolls": 1,
                }
            ],
            "random_sequence": f"{NS}:blocks/requester",
        },
    )

    # Mineable with pickaxe tag
    write_json(
        data_dir / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": [f"{NS}:requester"]},
    )


def generate_assets() -> None:
    assets_dir = MOD_DIR / "assets"
    assets_dir.mkdir(parents=True, exist_ok=True)

    ns_assets = assets_dir / NS

    # Clean-room procedural icon only for requester_terminal (upstream part/requester_terminal.png
    # is a 44-pixel display overlay requiring ae2:item/display_base and not in vanilla atlases).
    # Inlined LGPL-3.0 textures for block/requester, animated block/requester_active (+ .mcmeta),
    # and item/wireless_requester_terminal live under mod/assets/merequester/ (no [[jar]]).
    write_png(ns_assets / "textures" / "item" / "requester_terminal.png", 16, 16, make_terminal_texture(False))

    # Clean-room block models using real [[jar]] face textures + vanilla iron_block housing
    # (zero ae2:* texture dependencies, preserves animated requester_active.png + .mcmeta).
    write_json(
        ns_assets / "models" / "block" / "requester.json",
        {
            "parent": "minecraft:block/orientable",
            "textures": {
                "front": f"{NS}:block/requester",
                "side": "minecraft:block/iron_block",
                "top": "minecraft:block/iron_block",
            },
        },
    )
    write_json(
        ns_assets / "models" / "block" / "requester_active.json",
        {
            "parent": "minecraft:block/orientable",
            "textures": {
                "front": f"{NS}:block/requester_active",
                "side": "minecraft:block/iron_block",
                "top": "minecraft:block/iron_block",
            },
        },
    )

    # Clean-room blockstate covering all (active, facing, spin) combinations
    variants: dict[str, dict[str, object]] = {}
    rot_y = {"north": 0, "east": 90, "south": 180, "west": 270}
    for active in (False, True):
        model = f"{NS}:block/requester_active" if active else f"{NS}:block/requester"
        a_str = "true" if active else "false"
        for facing in ("north", "east", "south", "west", "up", "down"):
            for spin in ("0", "1", "2", "3"):
                key = f"active={a_str},facing={facing},spin={spin}"
                entry: dict[str, object] = {"model": model}
                if facing in rot_y and rot_y[facing] != 0:
                    entry["y"] = rot_y[facing]
                elif facing == "up":
                    entry["x"] = 270
                elif facing == "down":
                    entry["x"] = 90
                variants[key] = entry
    write_json(ns_assets / "blockstates" / "requester.json", {"variants": variants})

    # Item models + 26.4.1 client item definitions
    write_json(
        ns_assets / "models" / "item" / "requester.json",
        {"parent": f"{NS}:block/requester"},
    )
    write_json(
        ns_assets / "models" / "item" / "requester_terminal.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": f"{NS}:item/requester_terminal"},
        },
    )
    write_json(
        ns_assets / "models" / "item" / "wireless_requester_terminal.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": f"{NS}:item/wireless_requester_terminal"},
        },
    )
    for item_name in ("requester", "requester_terminal", "wireless_requester_terminal"):
        write_json(
            ns_assets / "items" / f"{item_name}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{item_name}"}},
        )

    # Explicitly register jar-layered block textures in the MC 26.4.1 blocks atlas so Horizon
    # resolves them without falling back to the missing texture sprite.
    write_json(
        assets_dir / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": f"{NS}:block/requester"},
                {"type": "minecraft:single", "resource": f"{NS}:block/requester_active"},
            ]
        },
    )

    # Preserve merged upstream LGPL-3.0 en_us.json if already present
    en_us_path = ns_assets / "lang" / "en_us.json"
    if not en_us_path.exists():
        write_json(
            en_us_path,
            {
                "itemGroup.merequester.tab": "ME Requester",
                "block.merequester.requester": "ME Requester",
                "item.merequester.requester_terminal": "ME Requester Terminal",
                "item.merequester.wireless_requester_terminal": "Wireless ME Requester Terminal",
            },
        )


def main() -> None:
    generate_data()
    generate_assets()
    print("[COPY_ASSETS] Generated Horizon 26.4.1 data/ and overrides (inlined LGPL-3.0 assets preserved; no [[jar]]).")


if __name__ == "__main__":
    main()
