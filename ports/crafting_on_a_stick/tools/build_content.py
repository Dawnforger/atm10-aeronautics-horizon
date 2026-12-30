#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data definitions, recipes, and procedural assets
for Crafting On A Stick.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/ or .hmod.
- Generates 100% clean-room 26.4.1 item definitions (`data/crafting_on_a_stick/horizon/item/*.json`),
  creative tab (`data/crafting_on_a_stick/horizon/creative_tab/crafting_on_a_stick.json`),
  18 crafting/uncrafting recipes (`data/crafting_on_a_stick/recipe/*.json`),
  9 clean-room procedural 16x16 PNG icons (`assets/crafting_on_a_stick/textures/item/*.png`),
  9 handheld_rod item models (`assets/crafting_on_a_stick/models/item/*.json`),
  9 26.4.1 item model selectors (`assets/crafting_on_a_stick/items/*.json`),
  atlas sprite registrations (`assets/minecraft/atlases/blocks.json`),
  and a clean-room `assets/crafting_on_a_stick/lang/en_us.json`.
- Emits NO files into shared compat namespaces (e.g. `data/curios/`).
- Optional `--wire-jar` invokes `cargo-horizon-mod horizon-mod use-jar` to record the player's
  local jar as a client-only `[[jar]]` layer (`take = ["assets/crafting_on_a_stick"]`).
"""
from __future__ import annotations

import argparse
import shutil
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/crafting_on_a_stick-1.21.0.6.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "crafting_on_a_stick"

# Clean-room table of the 9 items matching ATM10A Crafting On A Stick 1.21.0.6.
# Format: (path, vanilla_block, display_name, icon_palette)
# icon_palette: (head_main, head_accent, head_detail, cracks)
ITEMS = [
    ("crafting_table", "minecraft:crafting_table", "Crafting Table on a Stick", ((176, 122, 68), (118, 72, 34), (214, 178, 122), 0)),
    ("loom", "minecraft:loom", "Loom on a Stick", ((186, 146, 98), (124, 92, 58), (230, 224, 210), 0)),
    ("grindstone", "minecraft:grindstone", "Grindstone on a Stick", ((142, 142, 146), (112, 82, 46), (186, 186, 192), 0)),
    ("cartography_table", "minecraft:cartography_table", "Cartography Table on a Stick", ((104, 72, 44), (222, 206, 166), (78, 134, 168), 0)),
    ("stonecutter", "minecraft:stonecutter", "Stonecutter on a Stick", ((136, 136, 140), (196, 202, 210), (92, 92, 96), 0)),
    ("smithing_table", "minecraft:smithing_table", "Smithing Table on a Stick", ((66, 68, 78), (116, 62, 44), (168, 174, 188), 0)),
    ("anvil", "minecraft:anvil", "Anvil on a Stick", ((84, 84, 88), (124, 124, 130), (50, 50, 54), 0)),
    ("chipped_anvil", "minecraft:chipped_anvil", "Chipped Anvil on a Stick", ((80, 80, 84), (118, 118, 124), (42, 42, 46), 1)),
    ("damaged_anvil", "minecraft:damaged_anvil", "Damaged Anvil on a Stick", ((72, 72, 76), (108, 108, 112), (32, 32, 36), 2)),
]


def clean_generated_dirs() -> None:
    for sub in (MOD_DIR / "data", MOD_DIR / "assets"):
        if sub.exists():
            shutil.rmtree(sub)
        sub.mkdir(parents=True, exist_ok=True)


def _png_chunk(tag: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(tag + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)


def write_procedural_stick_png(path: Path, head_main: tuple[int, int, int], head_accent: tuple[int, int, int], head_detail: tuple[int, int, int], cracks: int) -> None:
    """Write a clean-room 16x16 RGBA PNG depicting a diagonal wooden stick with a tiny workstation head."""
    w, h = 16, 16
    px = [[(0, 0, 0, 0) for _ in range(w)] for _ in range(h)]

    def set_px(x: int, y: int, rgb: tuple[int, int, int]) -> None:
        if 0 <= x < w and 0 <= y < h:
            px[y][x] = (rgb[0], rgb[1], rgb[2], 255)

    wood_dark = (92, 60, 28)
    wood_mid = (138, 94, 46)
    wood_light = (176, 126, 68)
    outline = (28, 22, 18)

    # Diagonal wooden handle from bottom-left (2, 13) to center (8, 7).
    for i in range(7):
        x = 2 + i
        y = 13 - i
        set_px(x, y, wood_mid)
        if i % 2 == 0:
            set_px(x - 1, y, wood_light)
            set_px(x, y + 1, wood_dark)
        else:
            set_px(x - 1, y, outline)
            set_px(x, y + 1, outline)
    set_px(1, 14, outline)
    set_px(2, 14, outline)
    set_px(1, 13, outline)

    # Miniature 7x7 workstation head in the upper-right (x: 7..13, y: 2..8).
    for y in range(2, 9):
        for x in range(7, 14):
            if y in (2, 8) or x in (7, 13):
                set_px(x, y, outline)
            elif y == 3:
                set_px(x, y, head_accent)
            elif (x == 9 and y in (5, 6)) or (x == 11 and y in (5, 6)):
                set_px(x, y, head_detail)
            else:
                set_px(x, y, head_main)

    # Subtle top-edge highlight on head.
    for x in range(8, 13):
        set_px(x, 3, head_accent)
    # Crossbar detail line.
    for x in range(8, 13):
        set_px(x, 4, head_detail)

    # Optional diagonal wear cracks for chipped/damaged anvil variants.
    if cracks >= 1:
        set_px(10, 4, outline)
        set_px(10, 5, outline)
        set_px(11, 6, outline)
    if cracks >= 2:
        set_px(9, 6, outline)
        set_px(9, 7, outline)
        set_px(12, 4, outline)
        set_px(12, 5, outline)

    raw = bytearray()
    for y in range(h):
        raw.append(0)  # PNG filter type 0 (None)
        for x in range(w):
            r, g, b, a = px[y][x]
            raw.extend((r, g, b, a))

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + _png_chunk(b"IHDR", ihdr) + _png_chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + _png_chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def generate_items_and_recipes() -> None:
    lang: dict[str, str] = {
        f"itemGroup.{NS}.{NS}": "Crafting On A Stick",
        f"{NS}.key.open_curios": "Open Portable Workstation",
        f"{NS}.config.store_items": "Store Crafting Grid Items",
        f"{NS}.config.wheel_type": "Quick-Open Wheel Layout",
    }

    for item_path, vanilla_block, display_name, palette in ITEMS:
        lang[f"item.{NS}.{item_path}"] = display_name

        # 1) Horizon 26.4.1 item declaration (stack size 1, template minecraft:stick).
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_path}.json",
            {
                "template": "minecraft:stick",
                "max_stack_size": 1,
            },
        )

        # 2) Shaped recipe (26.4.1 string ingredient format): " #" / "| "
        cc.write_json(
            MOD_DIR / "data" / NS / "recipe" / f"{item_path}.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "pattern": [" #", "| "],
                "key": {
                    "|": "minecraft:stick",
                    "#": vanilla_block,
                },
                "result": {
                    "id": f"{NS}:{item_path}",
                    "count": 1,
                },
            },
        )

        # 3) Shapeless uncraft recipe back to the vanilla workstation block.
        cc.write_json(
            MOD_DIR / "data" / NS / "recipe" / f"uncraft_{item_path}.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [f"{NS}:{item_path}"],
                "result": {
                    "id": vanilla_block,
                    "count": 1,
                },
            },
        )

        # 4) Clean-room procedural 16x16 texture, handheld_rod model (matching upstream), and 26.4.1 item selector.
        write_procedural_stick_png(
            MOD_DIR / "assets" / NS / "textures" / "item" / f"{item_path}.png",
            palette[0],
            palette[1],
            palette[2],
            palette[3],
        )
        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{item_path}.json",
            {
                "parent": "minecraft:item/handheld_rod",
                "textures": {
                    "layer0": f"{NS}:item/{item_path}",
                },
            },
        )
        cc.write_item_definition(MOD_DIR, NS, item_path, f"{NS}:item/{item_path}")

    # Register all 9 item sprites in the blocks atlas so Horizon 0342a42 never logs missing textures.
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {
                    "type": "minecraft:single",
                    "resource": f"{NS}:item/{item_path}",
                }
                for item_path, _, _, _ in ITEMS
            ],
        },
    )

    # Creative tab holding all 9 sticks (Horizon 0342a42 has no hook to inject into vanilla tabs).
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": f"itemGroup.{NS}.{NS}",
            "icon": f"{NS}:crafting_table",
            "items": [f"{NS}:{item_path}" for item_path, _, _, _ in ITEMS],
        },
    )

    # Clean-room English lang entries (not copied from upstream jar).
    cc.write_json(MOD_DIR / "assets" / NS / "lang" / "en_us.json", lang)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--wire-jar",
        action="store_true",
        help="Invoke cargo-horizon-mod use-jar to register client-only [[jar]] layer for assets/crafting_on_a_stick",
    )
    args = parser.parse_args()

    clean_generated_dirs()
    generate_items_and_recipes()

    if args.wire_jar:
        manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
        if "[[jar]]" not in manifest:
            cc.stage_use_jar(
                MOD_DIR,
                JAR_PATH,
                take_prefixes=[f"assets/{NS}"],
            )
            print(f"[ARR_USE_JAR] Wired [[jar]] passive layer for assets/{NS}")
        else:
            print("[ARR_USE_JAR] [[jar]] already present in horizon-mod.toml")

    print(
        f"[ARR_USE_JAR] Generated {len(ITEMS)} items, {len(ITEMS) * 2} recipes, "
        f"1 creative tab, {len(ITEMS)} procedural icons/handheld_rod models/selectors, "
        f"blocks.json atlas, and clean-room en_us.json (0 upstream assets copied)."
    )


if __name__ == "__main__":
    main()
