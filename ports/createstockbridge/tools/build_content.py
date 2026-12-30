#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Create Stock Bridge from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT License, tom5454).
Note: Upstream block models use `neoforge:composite` referencing `create:` and `ae2:`
textures that are absent standalone; this script replaces them with clean-room
procedural 16x16 PNG textures and standard vanilla JSON block/item definitions so
Horizon 26.4.1 renders `createstockbridge:ae_bridge` and
`createstockbridge:request_pattern` cleanly without broken references.
"""
from __future__ import annotations

import json
import shutil
import struct
import sys
import zipfile
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/createstockbridge-1.21.1-0.2.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["createstockbridge"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"


def write_png_rgba(path: Path, width: int, height: int, pixels: list[list[tuple[int, int, int, int]]]) -> None:
    """Write an RGBA PNG using only the Python standard library."""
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


def make_cleanroom_textures() -> int:
    """Generate clean-room 16x16 AE-teal / Create-brass bridge textures."""
    tex_dir = MOD_DIR / "assets" / "createstockbridge" / "textures"
    # Palette: Create brass casing + AE2 interface teal/quartz accents
    brass_dark = (118, 86, 40, 255)
    brass_mid = (182, 141, 70, 255)
    brass_hi = (224, 189, 108, 255)
    slate_dark = (52, 58, 68, 255)
    slate_mid = (78, 88, 104, 255)
    ae_teal = (62, 178, 214, 255)
    ae_glow = (145, 232, 255, 255)
    red_dim = (110, 42, 42, 255)
    red_hi = (242, 92, 68, 255)
    clear = (0, 0, 0, 0)

    def frame_grid(border: tuple[int, int, int, int], inner: tuple[int, int, int, int], fill: tuple[int, int, int, int]):
        g = [[fill for _ in range(16)] for _ in range(16)]
        for i in range(16):
            g[0][i] = g[15][i] = g[i][0] = g[i][15] = border
        for i in range(1, 15):
            g[1][i] = g[14][i] = g[i][1] = g[i][14] = inner
        return g

    # Bottom: AE2 interface plate style
    bottom = frame_grid(slate_dark, slate_mid, (124, 134, 148, 255))
    for y in range(5, 11):
        for x in range(5, 11):
            bottom[y][x] = ae_teal if (x in (5, 10) or y in (5, 10)) else slate_dark
    bottom[7][7] = bottom[7][8] = bottom[8][7] = bottom[8][8] = ae_glow
    write_png_rgba(tex_dir / "block" / "ae_bridge_bottom.png", 16, 16, bottom)

    # Side: bottom half AE interface, top half Create brass collar with link stripe
    side = frame_grid(brass_dark, brass_mid, (118, 128, 142, 255))
    for y in range(8, 15):
        for x in range(1, 15):
            side[y][x] = slate_mid if (x in (1, 14) or y == 14) else (130, 142, 158, 255)
    for x in range(4, 12):
        side[10][x] = ae_teal
        side[11][x] = ae_glow if x in (7, 8) else ae_teal
    for y in range(2, 7):
        for x in range(2, 14):
            side[y][x] = brass_hi if y == 2 else brass_mid
    for x in (3, 12):
        side[4][x] = side[5][x] = brass_dark
    for x in (6, 7, 8, 9):
        side[7][x] = brass_dark
    write_png_rgba(tex_dir / "block" / "ae_bridge_side.png", 16, 16, side)

    # Top (unpowered & powered): brass plate with stock link socket & bulb indicator
    for name, bulb_col, bulb_hi in (
        ("ae_bridge_top.png", red_dim, ae_teal),
        ("ae_bridge_top_powered.png", red_hi, ae_glow),
    ):
        top = frame_grid(brass_dark, brass_hi, brass_mid)
        for y in range(4, 12):
            for x in range(4, 12):
                top[y][x] = slate_dark
        for y in range(5, 11):
            for x in range(5, 11):
                top[y][x] = bulb_hi if (x in (5, 10) or y in (5, 10)) else slate_mid
        for y in range(6, 10):
            for x in range(6, 10):
                top[y][x] = bulb_col
        for corner in ((2, 2), (2, 13), (13, 2), (13, 13)):
            top[corner[0]][corner[1]] = brass_dark
        write_png_rgba(tex_dir / "block" / name, 16, 16, top)

    # Item: request_pattern (virtual AE request pattern card)
    item = [[clear for _ in range(16)] for _ in range(16)]
    for y in range(3, 13):
        for x in range(2, 14):
            if y in (3, 12) or x in (2, 13):
                item[y][x] = slate_dark
            elif y in (4, 11) or x in (3, 12):
                item[y][x] = brass_mid if y < 8 else slate_mid
            else:
                item[y][x] = (224, 238, 246, 255)
    # Teal arrow/link glyph in center
    for x in range(5, 11):
        item[7][x] = ae_teal
        item[8][x] = ae_glow if x in (8, 9) else ae_teal
    item[6][9] = item[9][9] = ae_teal
    item[6][5] = item[9][5] = brass_hi
    write_png_rgba(tex_dir / "item" / "request_pattern.png", 16, 16, item)
    return 5


def write_models_and_blockstates() -> None:
    """Write Horizon 26.4.1 standard block/item models and definitions."""
    base_dir = MOD_DIR / "assets" / "createstockbridge"
    # Unpowered & powered block models (standard vanilla elements, no neoforge:composite)
    for model_name, top_tex in (
        ("ae_bridge", "createstockbridge:block/ae_bridge_top"),
        ("ae_bridge_powered", "createstockbridge:block/ae_bridge_top_powered"),
    ):
        cc.write_json(
            base_dir / "models" / "block" / f"{model_name}.json",
            {
                "parent": "minecraft:block/block",
                "textures": {
                    "top": top_tex,
                    "side": "createstockbridge:block/ae_bridge_side",
                    "bottom": "createstockbridge:block/ae_bridge_bottom",
                    "particle": "createstockbridge:block/ae_bridge_side",
                },
                "elements": [
                    {
                        "from": [0, 0, 0],
                        "to": [16, 13, 16],
                        "faces": {
                            "down": {"texture": "#bottom", "cullface": "down"},
                            "up": {"texture": "#top"},
                            "north": {"texture": "#side", "cullface": "north"},
                            "south": {"texture": "#side", "cullface": "south"},
                            "west": {"texture": "#side", "cullface": "west"},
                            "east": {"texture": "#side", "cullface": "east"},
                        },
                    },
                    {
                        "from": [2, 13, 2],
                        "to": [14, 16, 14],
                        "faces": {
                            "up": {"texture": "#top"},
                            "north": {"texture": "#side"},
                            "south": {"texture": "#side"},
                            "west": {"texture": "#side"},
                            "east": {"texture": "#side"},
                        },
                    },
                ],
            },
        )

    # Remove unused neoforge edit model if extracted
    edit_model = base_dir / "models" / "block" / "ae_bridge_edit.json"
    if edit_model.exists():
        edit_model.unlink()

    # Blockstate: matches minecraft:iron_block template (no missing facing/open/lit properties).
    # Upstream uses `powered=false`/`powered=true`; `ae_bridge_powered.json` is retained for future
    # redstone state wiring.
    cc.write_json(
        base_dir / "blockstates" / "ae_bridge.json",
        {
            "variants": {
                "": {"model": "createstockbridge:block/ae_bridge"},
            }
        },
    )

    # Explicit block atlas entries (Horizon 26.4.1 / vanilla atlas source format).
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": "createstockbridge:block/ae_bridge_bottom"},
                {"type": "minecraft:single", "resource": "createstockbridge:block/ae_bridge_side"},
                {"type": "minecraft:single", "resource": "createstockbridge:block/ae_bridge_top"},
                {"type": "minecraft:single", "resource": "createstockbridge:block/ae_bridge_top_powered"},
            ]
        },
    )

    # Item models + Horizon 26.4.1 item definitions
    cc.write_json(
        base_dir / "models" / "item" / "ae_bridge.json",
        {"parent": "createstockbridge:block/ae_bridge"},
    )
    cc.write_json(
        base_dir / "models" / "item" / "request_pattern.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": "createstockbridge:item/request_pattern"},
        },
    )
    cc.write_item_definition(MOD_DIR, "createstockbridge", "ae_bridge", "createstockbridge:block/ae_bridge")
    cc.write_item_definition(MOD_DIR, "createstockbridge", "request_pattern", "createstockbridge:item/request_pattern")


def write_horizon_registries() -> None:
    """Declare createstockbridge's block, item, and creative tab for Horizon 26.4.1."""
    hz = MOD_DIR / "data" / "createstockbridge" / "horizon"
    cc.write_json(
        hz / "block" / "ae_bridge.json",
        {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:iron_block",
                "requires_tool": True,
                "occludes": False,
            },
        },
    )
    cc.write_json(
        hz / "item" / "request_pattern.json",
        {
            "template": "minecraft:paper",
            "max_stack_size": 1,
        },
    )
    cc.write_json(
        hz / "creative_tab" / "createstockbridge.json",
        {
            "title": "itemGroup.createstockbridge.createstockbridge",
            "icon": "createstockbridge:ae_bridge",
            "items": [
                "createstockbridge:ae_bridge",
                "createstockbridge:request_pattern",
            ],
        },
    )


def write_loot_table_26() -> None:
    """Write Horizon 26.4.1 block loot table (int rolls, nested condition:{type})."""
    cc.write_json(
        MOD_DIR / "data" / "createstockbridge" / "loot_table" / "blocks" / "ae_bridge.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {
                        "type": "minecraft:survives_explosion",
                    },
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": "createstockbridge:ae_bridge",
                        }
                    ],
                }
            ],
            "random_sequence": "createstockbridge:blocks/ae_bridge",
        },
    )


def remove_cross_mod_static_data() -> None:
    """Remove static recipe/advancement referencing unported ae2:/create: items.

    These are emitted conditionally at runtime via `Hooks::data_pack_files` only when
    both `ae2` and `create` are loaded, keeping standalone runs at 0 invalid data errors.
    """
    for rel in (
        "data/createstockbridge/recipe/ae_bridge.json",
        "data/createstockbridge/advancement/recipes/misc/ae_bridge.json",
    ):
        p = MOD_DIR / rel
        if p.exists():
            p.unlink()
    # Prune now-empty parent directories cleanly
    for sub in (
        MOD_DIR / "data" / "createstockbridge" / "recipe",
        MOD_DIR / "data" / "createstockbridge" / "advancement" / "recipes" / "misc",
        MOD_DIR / "data" / "createstockbridge" / "advancement" / "recipes",
        MOD_DIR / "data" / "createstockbridge" / "advancement",
    ):
        if sub.is_dir() and not any(sub.iterdir()):
            sub.rmdir()


def extract_minecraft_tags() -> int:
    """Extract minecraft block tags (mineable/pickaxe, needs_iron_tool) from jar."""
    copied = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in z.namelist():
            if name.startswith("data/minecraft/tags/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, obj)
                copied += 1
    return copied


def patch_lang() -> None:
    """Add creative tab key while keeping all upstream en_us keys intact."""
    lang_path = MOD_DIR / "assets" / "createstockbridge" / "lang" / "en_us.json"
    if not lang_path.exists():
        return
    data = json.loads(lang_path.read_text(encoding="utf-8"))
    data.setdefault("itemGroup.createstockbridge.createstockbridge", "Create Stock Bridge")
    cc.write_json(lang_path, data)


def main() -> None:
    if ASSET_POLICY != "PERMISSIVE_EXTRACT":
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}.")
        return

    # Clean generated subtrees for reproducible builds
    for sub in (MOD_DIR / "assets", MOD_DIR / "data"):
        if sub.exists():
            shutil.rmtree(sub)

    counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        NAMESPACES,
        available_namespaces={"minecraft", "createstockbridge", "ae2", "create", "c"},
        convert_loot=False,
    )
    remove_cross_mod_static_data()
    write_loot_table_26()
    mc_tags = extract_minecraft_tags()
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    tex_count = make_cleanroom_textures()
    write_models_and_blockstates()
    write_horizon_registries()
    patch_lang()
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Bundle NOTICE inside mod/ so MIT attribution ships inside the .hmod archive.
    port_notice = PORT_DIR / "NOTICE"
    if port_notice.is_file():
        shutil.copy2(port_notice, MOD_DIR / "NOTICE")
    print(
        f"[PERMISSIVE] data={counts} mc_tags={mc_tags} extracted_assets={assets} "
        f"cleanroom_textures={tex_count} notice={'yes' if port_notice.is_file() else 'no'}"
    )


if __name__ == "__main__":
    main()
