#!/usr/bin/env python3
"""Generate 100% clean-room Horizon 26.4.1 data and procedural assets for Silent Gear Metalworks.

Asset policy: ARR_USE_JAR
- NEVER copies textures, models, sounds, lang files, or data files from the upstream jar.
- Emits ONLY `sgearmetalworks` namespace files plus standard `c` and `minecraft` tags.
- All PNG textures are procedurally synthesized with Python stdlib (`struct` + `zlib`).
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "sgearmetalworks"

# Exact ARGB colors matching SGearMetalworksRegistrator bytecode (7 core metals)
# and Silent Gems material definitions (21 gems).
MOLTEN_FLUIDS: list[tuple[str, str, int, str]] = [
    # (path, display_name, argb_u32, kind)
    ("molten_crimson_iron", "Molten Crimson Iron", 0xFFF0466E, "metal"),
    ("molten_crimson_steel", "Molten Crimson Steel", 0xFFD9143B, "metal"),
    ("molten_blaze_gold", "Molten Blaze Gold", 0xFFD94708, "metal"),
    ("molten_azure_silver", "Molten Azure Silver", 0xFFCFA0F3, "metal"),
    ("molten_azure_electrum", "Molten Azure Electrum", 0xFF0C21DD, "metal"),
    ("molten_tyrian_steel", "Molten Tyrian Steel", 0xFFAE107E, "metal"),
    ("molten_uru_metal", "Molten Uru Metal", 0xFF0B2037, "metal"),
    ("molten_alexandrite", "Molten Alexandrite", 0xFFAB37E5, "gem"),
    ("molten_ammolite", "Molten Ammolite", 0xFFDB2BFF, "gem"),
    ("molten_aquamarine", "Molten Aquamarine", 0xFF6EE9F4, "gem"),
    ("molten_black_diamond", "Molten Black Diamond", 0xFF5F524C, "gem"),
    ("molten_carnelian", "Molten Carnelian", 0xFFE04D1D, "gem"),
    ("molten_citrine", "Molten Citrine", 0xFFC78B03, "gem"),
    ("molten_garnet", "Molten Garnet", 0xFF970000, "gem"),
    ("molten_heliodor", "Molten Heliodor", 0xFFE6C51D, "gem"),
    ("molten_iolite", "Molten Iolite", 0xFF7543F5, "gem"),
    ("molten_kyanite", "Molten Kyanite", 0xFF41C4F3, "gem"),
    ("molten_moldavite", "Molten Moldavite", 0xFFA6D923, "gem"),
    ("molten_opal", "Molten Opal", 0xFFDDFFE4, "gem"),
    ("molten_pearl", "Molten Pearl", 0xFFD3CBBF, "gem"),
    ("molten_peridot", "Molten Peridot", 0xFF29DB18, "gem"),
    ("molten_rose_quartz", "Molten Rose Quartz", 0xFFFF4EAB, "gem"),
    ("molten_ruby", "Molten Ruby", 0xFFE61D1D, "gem"),
    ("molten_sapphire", "Molten Sapphire", 0xFF1D60E5, "gem"),
    ("molten_tanzanite", "Molten Tanzanite", 0xFF3D00B9, "gem"),
    ("molten_topaz", "Molten Topaz", 0xFFE6711D, "gem"),
    ("molten_turquoise", "Molten Turquoise", 0xFF3DF4BD, "gem"),
    ("molten_white_diamond", "Molten White Diamond", 0xFFD5C1D2, "gem"),
]

CASTS: list[tuple[str, str]] = [
    ("sword_cast", "Sword Cast"),
    ("katana_cast", "Katana Cast"),
    ("machete_cast", "Machete Cast"),
    ("spear_cast", "Spear Cast"),
    ("trident_cast", "Trident Cast"),
    ("knife_cast", "Knife Cast"),
    ("dagger_cast", "Dagger Cast"),
    ("pickaxe_cast", "Pickaxe Cast"),
    ("shovel_cast", "Shovel Cast"),
    ("axe_cast", "Axe Cast"),
    ("paxel_cast", "Paxel Cast"),
    ("hammer_cast", "Hammer Cast"),
    ("excavator_cast", "Excavator Cast"),
    ("hoe_cast", "Hoe Cast"),
    ("mattock_cast", "Mattock Cast"),
    ("prospector_hammer_cast", "Prospector Hammer Cast"),
    ("saw_cast", "Saw Cast"),
    ("sickle_cast", "Sickle Cast"),
    ("shears_cast", "Shears Cast"),
    ("fishing_rod_cast", "Fishing Rod Cast"),
    ("bow_cast", "Bow Cast"),
    ("crossbow_cast", "Crossbow Cast"),
    ("slingshot_cast", "Slingshot Cast"),
    ("arrow_cast", "Arrow Cast"),
    ("ring_cast", "Ring Cast"),
    ("bracelet_cast", "Bracelet Cast"),
    ("necklace_cast", "Necklace Cast"),
    ("helmet_cast", "Helmet Cast"),
    ("chestplate_cast", "Chestplate Cast"),
    ("leggings_cast", "Leggings Cast"),
    ("boots_cast", "Boots Cast"),
    ("shield_cast", "Shield Cast"),
    ("tool_rod_cast", "Tool Rod Cast"),
    ("tip_cast", "Tip Cast"),
]

BLUEPRINT_OVERRIDES = [
    "silentgear:rod_blueprint",
    "silentgear:pickaxe_blueprint",
    "silentgear:axe_blueprint",
    "silentgear:shovel_blueprint",
    "silentgear:sword_blueprint",
    "silentgear:sickle_blueprint",
    "silentgear:saw_blueprint",
    "silentgear:knife_blueprint",
    "silentgear:katana_blueprint",
    "silentgear:hoe_blueprint",
    "silentgear:bow_blueprint",
    "silentgear:crossbow_blueprint",
    "silentgear:shield_blueprint",
    "silentgear:helmet_blueprint",
    "silentgear:chestplate_blueprint",
    "silentgear:leggings_blueprint",
    "silentgear:boots_blueprint",
    "silentgear:bracelet_blueprint",
    "silentgear:necklace_blueprint",
    "silentgear:ring_blueprint",
    "silentgear:shears_blueprint",
    "silentgear:tip_blueprint",
    "silentgear:arrow_blueprint",
    "silentgear:machete_blueprint",
    "silentgear:trident_blueprint",
    "silentgear:spear_blueprint",
    "silentgear:dagger_blueprint",
    "silentgear:fishing_rod_blueprint",
    "silentgear:mattock_blueprint",
    "silentgear:slingshot_blueprint",
    "silentgear:mace_blueprint",
    "silentgear:hammer_blueprint",
    "silentgear:paxel_blueprint",
    "silentgear:excavator_blueprint",
    "silentgear:prospector_hammer_blueprint",
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png(path: Path, width: int, height: int, rgba_rows: list[bytes]) -> None:
    """Write a minimal RGBA PNG using Python stdlib only."""
    def chunk(tag: bytes, payload: bytes) -> bytes:
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", zlib.crc32(tag + payload) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    raw = b"".join(b"\x00" + row for row in rgba_rows)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def make_grid(w: int = 16, h: int = 16) -> list[list[tuple[int, int, int, int]]]:
    return [[(0, 0, 0, 0) for _ in range(w)] for _ in range(h)]


def save_grid(path: Path, grid: list[list[tuple[int, int, int, int]]]) -> None:
    h = len(grid)
    w = len(grid[0])
    rows = [bytes(c for px in row for c in px) for row in grid]
    write_png(path, w, h, rows)


def gen_uru_metal_block(path: Path) -> None:
    """Clean-room 16x16 dark navy-teal forged metallic block."""
    g = make_grid()
    for y in range(16):
        for x in range(16):
            border = x in (0, 15) or y in (0, 15)
            bevel = x in (1, 14) or y in (1, 14)
            diag = ((x + y) % 5 == 0)
            vein = ((x * 3 + y * 5) % 11 == 0) and not border
            if border:
                g[y][x] = (10, 22, 38, 255)
            elif bevel:
                g[y][x] = (28, 72, 92, 255) if (x < 8 or y < 8) else (12, 34, 54, 255)
            elif vein:
                g[y][x] = (18, 102, 76, 255)
            elif diag:
                g[y][x] = (22, 50, 74, 255)
            else:
                g[y][x] = (14, 34, 58, 255)
    save_grid(path, g)


def gen_uru_metal_ingot(path: Path) -> None:
    """Clean-room 16x16 dark navy-teal ingot with specular ridge."""
    g = make_grid()
    for y in range(5, 12):
        for x in range(2, 14):
            if (y == 5 and (x < 4 or x > 11)) or (y == 11 and (x < 3 or x > 12)):
                continue
            if y == 5 or x == 2:
                g[y][x] = (46, 118, 112, 255)
            elif y == 11 or x == 13 or (y == 10 and x > 10):
                g[y][x] = (8, 18, 32, 255)
            elif y == 6 and 4 <= x <= 10:
                g[y][x] = (42, 128, 96, 255)
            elif y in (7, 8):
                g[y][x] = (18, 46, 74, 255)
            else:
                g[y][x] = (12, 32, 55, 255)
    save_grid(path, g)


def gen_uru_metal_nugget(path: Path) -> None:
    """Clean-room 16x16 dark navy-teal nugget."""
    g = make_grid()
    mask = [
        (6, 5), (7, 5), (8, 5),
        (5, 6), (6, 6), (7, 6), (8, 6), (9, 6),
        (5, 7), (6, 7), (7, 7), (8, 7), (9, 7), (10, 7),
        (5, 8), (6, 8), (7, 8), (8, 8), (9, 8), (10, 8),
        (6, 9), (7, 9), (8, 9), (9, 9),
    ]
    for x, y in mask:
        if (x, y) in ((6, 6), (7, 6), (6, 7)):
            g[y][x] = (46, 128, 98, 255)
        elif y == 9 or x == 10:
            g[y][x] = (8, 18, 32, 255)
        else:
            g[y][x] = (15, 38, 64, 255)
    save_grid(path, g)


def gen_molten_sprites(still_path: Path, flow_path: Path) -> None:
    """Clean-room grayscale molten fluid sprites (tinted by each fluid's exact ARGB color)."""
    # 4-frame vertical strip (16x64) for subtle molten shimmer.
    frames = 4
    still_rows: list[bytes] = []
    flow_rows: list[bytes] = []
    for f in range(frames):
        for y in range(16):
            s_row = bytearray()
            fl_row = bytearray()
            for x in range(16):
                # Smooth rippled value in 175..255 so dark/bright tints stay vibrant.
                wave = ((x * 7 + y * 5 + f * 4) % 16)
                swirl = ((x * 3 - y * 4 + f * 3) % 16)
                v = 195 + int(45 * (0.5 + 0.5 * ((wave - 8) / 8.0) * ((swirl - 8) / 8.0)))
                v = max(175, min(255, v))
                s_row.extend((v, v, v, 255))

                fv = 185 + ((x * 5 + (y + f * 4) * 9) % 70)
                fv = max(175, min(255, fv))
                fl_row.extend((fv, fv, fv, 255))
            still_rows.append(bytes(s_row))
            flow_rows.append(bytes(fl_row))

    write_png(still_path, 16, 16 * frames, still_rows)
    write_png(flow_path, 16, 16 * frames, flow_rows)
    write_json(still_path.with_suffix(".png.mcmeta"), {"animation": {"frametime": 6, "interpolate": True}})
    write_json(flow_path.with_suffix(".png.mcmeta"), {"animation": {"frametime": 4, "interpolate": True}})


def cast_cavity_pixels(cast_id: str) -> set[tuple[int, int]]:
    """Return a clean-room recognizable 16x16 silhouette inside the steel cast plate (3..12)."""
    pts: set[tuple[int, int]] = set()
    if any(k in cast_id for k in ("sword", "katana", "machete", "knife", "dagger", "spear")):
        for i in range(4, 12):
            pts.add((i, 15 - i))
            pts.add((i + 1 if i < 11 else i, 15 - i))
        if "sword" in cast_id or "machete" in cast_id:
            pts.update([(4, 9), (6, 11)])
    elif "pickaxe" in cast_id or "prospector" in cast_id:
        for x in range(4, 12):
            pts.add((x, 5))
        pts.update([(3, 6), (4, 6), (11, 6), (12, 6), (7, 6), (8, 6)])
    elif "axe" in cast_id or "paxel" in cast_id:
        for y in range(4, 10):
            pts.update([(6, y), (7, y), (8, y)])
        for y in range(5, 9):
            pts.update([(9, y), (10, y)])
    elif "hammer" in cast_id or "mattock" in cast_id:
        for y in range(4, 9):
            for x in range(4, 12):
                pts.add((x, y))
    elif "shovel" in cast_id or "excavator" in cast_id:
        for y in range(4, 11):
            for x in range(6, 10):
                pts.add((x, y))
        pts.update([(7, 11), (8, 11)])
    elif "hoe" in cast_id or "sickle" in cast_id or "saw" in cast_id:
        for x in range(4, 12):
            pts.add((x, 5))
            if x > 7:
                pts.add((x, 6))
                pts.add((x, 7))
    elif any(k in cast_id for k in ("helmet", "chestplate", "leggings", "boots", "shield")):
        for y in range(4, 12):
            for x in range(4, 12):
                if "helmet" in cast_id and y >= 9 and 6 <= x <= 9:
                    continue
                if "leggings" in cast_id and y >= 7 and x in (7, 8):
                    continue
                if "boots" in cast_id and y < 7:
                    continue
                if "boots" in cast_id and x in (7, 8) and y < 10:
                    continue
                pts.add((x, y))
    elif any(k in cast_id for k in ("ring", "bracelet", "necklace")):
        for y in range(5, 11):
            for x in range(5, 11):
                if y in (5, 10) or x in (5, 10):
                    pts.add((x, y))
    elif any(k in cast_id for k in ("bow", "crossbow", "slingshot", "fishing")):
        for i in range(4, 12):
            pts.add((5 + (i % 2), i))
        pts.update([(7, 4), (8, 5), (9, 7), (8, 10), (7, 11)])
    elif "trident" in cast_id:
        for y in range(4, 10):
            pts.update([(5, y), (8, y), (11, y)])
        for x in range(5, 12):
            pts.add((x, 9))
    elif "arrow" in cast_id or "tip" in cast_id:
        for y in range(4, 11):
            span = max(0, (y - 4) // 2)
            for x in range(8 - span, 8 + span + 1):
                pts.add((x, y))
    elif "shears" in cast_id:
        for i in range(4, 11):
            pts.add((i, i))
            pts.add((15 - i, i))
    else:  # tool_rod_cast
        for y in range(4, 12):
            pts.update([(7, y), (8, y)])
    return {(x, y) for (x, y) in pts if 3 <= x <= 12 and 3 <= y <= 12}


def gen_cast_texture(path: Path, cast_id: str) -> None:
    """Clean-room steel-gray casting mold with recessed cavity silhouette."""
    g = make_grid()
    cavity = cast_cavity_pixels(cast_id)
    for y in range(2, 14):
        for x in range(2, 14):
            if (x, y) in ((2, 2), (13, 2), (2, 13), (13, 13)):
                continue
            if (x, y) in cavity:
                g[y][x] = (36, 40, 46, 255)
            elif (x - 1, y) in cavity or (x, y - 1) in cavity:
                g[y][x] = (64, 72, 82, 255)
            elif x == 2 or y == 2:
                g[y][x] = (158, 168, 180, 255)
            elif x == 13 or y == 13:
                g[y][x] = (62, 68, 76, 255)
            else:
                g[y][x] = (114, 122, 134, 255)
    save_grid(path, g)


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    # Clean previously generated content so reruns are strictly idempotent.
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    # 1. Horizon registry declarations (only under sgearmetalworks namespace!)
    write_json(
        MOD_DIR / "data" / NS / "horizon" / "block" / "uru_metal_block.json",
        {
            "template": "minecraft:netherite_block",
            "item": True,
            "properties": {
                "hardness": 50.0,
                "explosion_resistance": 1200.0,
                "sounds": "minecraft:netherite_block",
                "requires_tool": True,
                "occludes": True,
            },
        },
    )

    for item_id in ["uru_metal_ingot", "uru_metal_nugget"] + [c[0] for c in CASTS]:
        write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json",
            {"template": "minecraft:iron_ingot"},
        )

    for f_path, _f_name, f_color, _f_kind in MOLTEN_FLUIDS:
        write_json(
            MOD_DIR / "data" / NS / "horizon" / "fluid" / f"{f_path}.json",
            {
                "sprite": f"{NS}:block/molten_metal_still",
                "tint": f_color,
                "light_level": 15,
                "world": {
                    "tick_delay": 30,
                    "drop_off": 2,
                    "slope_find_distance": 4,
                    "source_conversion": False,
                    "bucket": True,
                },
            },
        )

    tab_items = [
        f"{NS}:uru_metal_block",
        f"{NS}:uru_metal_ingot",
        f"{NS}:uru_metal_nugget",
    ] + [f"{NS}:{c[0]}" for c in CASTS] + [f"{NS}:{f[0]}_bucket" for f in MOLTEN_FLUIDS]

    write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "sgearmetalworks.json",
        {
            "title": "itemGroup.sgearmetalworks.sgearmetalworks",
            "icon": f"{NS}:uru_metal_ingot",
            "items": tab_items,
        },
    )

    # 2. Loot table for uru_metal_block (Horizon 26.4.1)
    write_json(
        MOD_DIR / "data" / NS / "loot_table" / "blocks" / "uru_metal_block.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "bonus_rolls": 0.0,
                    "conditions": [{"condition": "minecraft:survives_explosion"}],
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:uru_metal_block"}],
                    "rolls": 1.0,
                }
            ],
            "random_sequence": f"{NS}:blocks/uru_metal_block",
        },
    )

    # 3. Clean-room Horizon 26.4.1 crafting recipes for Uru Metal conversions
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "uru_metal_block_from_ingot.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:uru_metal_ingot"] * 9,
            "result": {"count": 1, "id": f"{NS}:uru_metal_block"},
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "uru_metal_ingot_from_block.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:uru_metal_block"],
            "result": {"count": 9, "id": f"{NS}:uru_metal_ingot"},
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "uru_metal_ingot_from_nugget.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:uru_metal_nugget"] * 9,
            "result": {"count": 1, "id": f"{NS}:uru_metal_ingot"},
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "uru_metal_nugget_from_ingot.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:uru_metal_ingot"],
            "result": {"count": 9, "id": f"{NS}:uru_metal_nugget"},
        },
    )

    # 4. Tags (sgearmetalworks, c, minecraft ONLY — zero foreign mod namespaces!)
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "casts.json",
        {"values": [f"{NS}:{c[0]}" for c in CASTS]},
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "damage_type" / "uru_metal_negate_damage.json",
        {"values": ["minecraft:sting"]},
    )
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"values": [f"{NS}:uru_metal_block"]},
    )
    write_json(MOD_DIR / "data" / "c" / "tags" / "item" / "casts.json", {"values": [f"#{NS}:casts"]})
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "blueprint_override.json",
        {"values": BLUEPRINT_OVERRIDES},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "block" / "storage_blocks.json",
        {"values": ["#c:storage_blocks/uru_metal"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "block" / "storage_blocks" / "uru_metal.json",
        {"values": [f"{NS}:uru_metal_block"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "storage_blocks.json",
        {"values": ["#c:storage_blocks/uru_metal"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "storage_blocks" / "uru_metal.json",
        {"values": [f"{NS}:uru_metal_block"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "ingots.json",
        {"values": ["#c:ingots/uru_metal"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "ingots" / "uru_metal.json",
        {"values": [f"{NS}:uru_metal_ingot"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "nuggets.json",
        {"values": ["#c:nuggets/uru_metal"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "nuggets" / "uru_metal.json",
        {"values": [f"{NS}:uru_metal_nugget"]},
    )
    for f_path, _f_name, _f_color, _f_kind in MOLTEN_FLUIDS:
        write_json(
            MOD_DIR / "data" / "c" / "tags" / "fluid" / f"{f_path}.json",
            {"values": [f"{NS}:{f_path}"]},
        )

    # 5. Clean-room procedural assets under mod/assets/sgearmetalworks/
    gen_uru_metal_block(MOD_DIR / "assets" / NS / "textures" / "block" / "uru_metal_block.png")
    gen_uru_metal_ingot(MOD_DIR / "assets" / NS / "textures" / "item" / "uru_metal_ingot.png")
    gen_uru_metal_nugget(MOD_DIR / "assets" / NS / "textures" / "item" / "uru_metal_nugget.png")
    gen_molten_sprites(
        MOD_DIR / "assets" / NS / "textures" / "block" / "molten_metal_still.png",
        MOD_DIR / "assets" / NS / "textures" / "block" / "molten_metal_flow.png",
    )
    for cast_id, _cast_name in CASTS:
        gen_cast_texture(MOD_DIR / "assets" / NS / "textures" / "item" / f"{cast_id}.png", cast_id)

    # Blockstate + block model for uru_metal_block
    write_json(
        MOD_DIR / "assets" / NS / "blockstates" / "uru_metal_block.json",
        {"variants": {"": {"model": f"{NS}:block/uru_metal_block"}}},
    )
    write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "uru_metal_block.json",
        {
            "parent": "minecraft:block/cube_all",
            "textures": {"all": f"{NS}:block/uru_metal_block"},
        },
    )
    write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "uru_metal_block.json",
        {"parent": f"{NS}:block/uru_metal_block"},
    )
    write_json(
        MOD_DIR / "assets" / NS / "items" / "uru_metal_block.json",
        {"model": {"type": "minecraft:model", "model": f"{NS}:item/uru_metal_block"}},
    )

    # Item models + 26.4.1 item definitions for ingot, nugget, and 34 casts
    for item_id in ["uru_metal_ingot", "uru_metal_nugget"] + [c[0] for c in CASTS]:
        write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{item_id}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{item_id}"},
            },
        )
        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{item_id}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{item_id}"}},
        )

    # Horizon 26.4.1 fluid container definitions for all 28 molten buckets
    for f_path, _f_name, _f_color, _f_kind in MOLTEN_FLUIDS:
        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{f_path}_bucket.json",
            {
                "model": {
                    "type": "neoforge:fluid_container",
                    "fluid": f"{NS}:{f_path}",
                    "textures": {
                        "base": "minecraft:item/bucket",
                        "fluid": "neoforge:item/mask/bucket_fluid",
                        "cover": "neoforge:item/mask/bucket_fluid_cover",
                    },
                }
            },
        )

    # Clean-room English localization
    lang: dict[str, str] = {
        f"itemGroup.{NS}.{NS}": "Silent Gear Metalworks",
        f"block.{NS}.uru_metal_block": "Uru Metal Block",
        f"item.{NS}.uru_metal_ingot": "Uru Metal Ingot",
        f"item.{NS}.uru_metal_nugget": "Uru Metal Nugget",
        f"tooltip.{NS}.blueprint": "All metal and gem tool parts require casting in a foundry from Productive Metalworks",
    }
    for cast_id, cast_name in CASTS:
        lang[f"item.{NS}.{cast_id}"] = cast_name
    for f_path, f_name, _f_color, _f_kind in MOLTEN_FLUIDS:
        lang[f"block.{NS}.{f_path}"] = f_name
        lang[f"fluid_type.{NS}.{f_path}"] = f_name
        lang[f"item.{NS}.{f_path}_bucket"] = f"Bucket of {f_name}"
    write_json(MOD_DIR / "assets" / NS / "lang" / "en_us.json", lang)

    print(
        f"[CLEAN-ROOM] Generated 1 block, {len(MOLTEN_FLUIDS)} fluids/buckets, "
        f"{len(CASTS)} casts, 2 uru items, 4 crafting recipes, 1 loot table, "
        f"tags ({NS}/c/minecraft), and procedural PNG assets."
    )


if __name__ == "__main__":
    main()
