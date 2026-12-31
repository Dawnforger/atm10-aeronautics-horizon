#!/usr/bin/env python3
"""Generate 100% standalone clean-room assets and MC 26.4.1 data for Productive Bees.

Asset policy: CLEAN_ROOM_ORIGINAL
- ZERO [[jar]] dependencies.
- NEVER opens, reads, traces, or copies any upstream ARR jar!
- Generates crisp deterministic 16x16 pixel art via scaffold/cleanroom_art.py helpers.
- Emits blockstates/, models/, items/*.json, lang/en_us.json covering 100% of all
  108 declared blocks and 73 declared items (181 item defs).
- Keeps sprite count compact (135 block PNGs + 40 item PNGs = 175 total PNGs).
"""
from __future__ import annotations

import json
import re
import shutil
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as art

VANILLA_RES = Path(
    "/home/dawn/.local/share/horizon-launcher/versions/"
    "nightly-2026-12-25-0342a42/.local/horizon-client/26.4.1"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
SRC_DIR = MOD_DIR / "src"
ASSETS_DIR = MOD_DIR / "assets" / "productivebees"
DATA_DIR = MOD_DIR / "data" / "productivebees"
NS = "productivebees"


def argb_i32(rgb: int) -> int:
    val = 0xFF000000 | (rgb & 0xFFFFFF)
    return val - 0x100000000 if val >= 0x80000000 else val


def parse_rust_catalogs() -> tuple[list[str], list[str], list[tuple[str, str]], list[tuple[str, str]], dict[str, tuple[int, int]]]:
    rules_txt = (SRC_DIR / "rules.rs").read_text(encoding="utf-8")
    bees_txt = (SRC_DIR / "bees.rs").read_text(encoding="utf-8")

    woods = ["oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry", "bamboo", "crimson", "warped"]
    dyes = [
        "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
        "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
    ]
    core_blocks = re.findall(r'BlockDef\s*\{\s*path:\s*"([^"]+)",\s*template:\s*"([^"]+)"', rules_txt)
    core_items = re.findall(r'ItemDef\s*\{\s*path:\s*"([^"]+)",\s*template:\s*"([^"]+)"', rules_txt)

    bee_colors: dict[str, tuple[int, int]] = {}
    for m in re.finditer(
        r'BeeSpec\s*\{\s*id:\s*"([^"]+)",[^}]*?primary_color:\s*0x([0-9a-fA-F]+),\s*secondary_color:\s*0x([0-9a-fA-F]+)',
        bees_txt,
    ):
        bee_colors[m.group(1)] = (int(m.group(2), 16), int(m.group(3), 16))
    return woods, dyes, core_blocks, core_items, bee_colors


EXTRA_COMB_COLORS: dict[str, tuple[int, int]] = {
    "amber": (0xFA9310, 0x804F40),
    "bronze": (0xC98C52, 0x804F40),
    "cobalt": (0x2D5BE3, 0x1A2E6E),
    "chocolate": (0x6B3E26, 0x3D2212),
    "quartz": (0xEDE5DD, 0x804F40),
    "bone": (0xC1C1C1, 0x888888),
    "powdery": (0x4EA83E, 0x1E3819),
    "ghostly": (0xEEEEEE, 0x888888),
    "milky": (0xF7F7F7, 0xB8C4CC),
    "allthemodium": (0xF2F24F, 0xD0581F),
}

WOOD_RGB: dict[str, tuple[int, int, int]] = {
    "oak": (166, 132, 84),
    "spruce": (114, 82, 50),
    "birch": (198, 180, 128),
    "jungle": (162, 114, 78),
    "acacia": (176, 98, 56),
    "dark_oak": (76, 52, 32),
    "mangrove": (124, 62, 52),
    "cherry": (224, 172, 178),
    "bamboo": (194, 176, 86),
    "crimson": (136, 54, 82),
    "warped": (52, 134, 128),
}

FACING_Y = {"north": None, "east": 90, "south": 180, "west": 270}


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, separators=(",", ":")) + "\n", encoding="utf-8")


def _draw_hive_end(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = art._block_planks(seed, col)
    px = img.load()
    trim = art._tint(col, 0.72)
    for i in range(16):
        px[i, 0] = trim
        px[i, 15] = trim
        px[0, i] = trim
        px[15, i] = trim
    return img


def _draw_hive_side(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = art._block_planks(seed, col)
    px = img.load()
    band = art._tint(col, 0.68)
    gold = (224, 168, 48, 255)
    for y in (1, 2, 13, 14):
        for x in range(16):
            px[x, y] = band if (y in (1, 14) or x in (0, 15)) else px[x, y]
    for x in (3, 7, 11):
        px[x, 7] = gold
        px[x + 1, 8] = gold
    return img


def _draw_hive_front(seed: bytes, col: tuple[int, int, int], *, honey: bool = False, canvas: bool = False) -> Image.Image:
    base_col = art._tint((226, 218, 198), 0.98)[:3] if canvas else col
    img = _draw_hive_side(seed, base_col)
    px = img.load()
    if canvas:
        # Distinct wood trim frame on canvas hives
        trim = art._tint(col, 0.92)
        trim_dark = art._tint(col, 0.60)
        for i in range(16):
            px[i, 0] = trim_dark
            px[i, 15] = trim_dark
            px[0, i] = trim
            px[15, i] = trim
    # Recessed bee entrance slot
    slot_dark = (34, 24, 14, 255)
    slot_rim = art._tint(base_col, 0.48)
    for x in range(3, 13):
        px[x, 5] = slot_rim
        px[x, 9] = slot_rim
    for y in (6, 7, 8):
        for x in range(3, 13):
            px[x, y] = slot_dark
    # Subtle honeycomb slats above & below
    wax = (232, 178, 52, 255) if honey else art._tint(base_col, 0.80)
    wax_hi = (252, 212, 82, 255)
    for x in (4, 6, 8, 10, 11):
        px[x, 4] = wax
        if honey:
            px[x, 8] = wax_hi if x % 2 == 0 else wax
            px[x, 9] = wax
    if honey:
        # Honey drips
        for x, h in ((5, 11), (8, 12), (10, 10)):
            for y in range(9, h + 1):
                px[x, y] = wax_hi if y == h else wax
    return img


def _draw_petrified_honey(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = art._block_stone(seed, col)
    px = img.load()
    hi = art._tint(col, 1.22, 10)
    lo = art._tint(col, 0.66)
    # Crisp hexagonal fossilized comb pattern
    for y in range(16):
        for x in range(16):
            hx = (x + (2 if (y // 4) % 2 else 0)) % 4
            hy = y % 4
            if (hx == 0 and hy in (0, 1, 2)) or (hy == 3 and hx in (1, 2)):
                px[x, y] = lo
            elif hx == 1 and hy == 0:
                px[x, y] = hi
    return img


def _draw_comb_block(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        row = y // 4
        off = 2 if row % 2 else 0
        for x in range(16):
            cx = (x + off) % 4
            cy = y % 4
            n = (art._noise(seed, x, y) - 0.5) * 0.14
            if cx == 0 or cy == 0:
                px[x, y] = art._tint(col, 0.68 + n)
            elif cx == 1 and cy == 1:
                px[x, y] = art._tint(col, 1.24 + n, 12)
            else:
                px[x, y] = art._tint(col, 0.96 + n)
    return img


def _draw_nest(seed: bytes, col: tuple[int, int, int], is_wood: bool) -> Image.Image:
    img = art._block_log(seed, col) if is_wood else art._block_stone(seed, col)
    px = img.load()
    # Dark round solitary bee burrow + honey/wax flecks
    for y in range(5, 11):
        for x in range(5, 11):
            dist = abs(x - 7.5) + abs(y - 7.5)
            if dist <= 2.3:
                px[x, y] = (28, 18, 12, 255)
            elif dist <= 3.3:
                px[x, y] = art._tint((214, 158, 48), 0.95) if (x + y) % 2 == 0 else art._tint(col, 0.55)
    return img


def _draw_machine_front(seed: bytes, name: str, accent: tuple[int, int, int]) -> Image.Image:
    img = art._block_machine(seed, accent)
    px = img.load()
    hi = art._tint(accent, 1.25, 12)
    mid = art._tint(accent, 0.95)
    if "centrifuge" in name:
        # Spinning rotor cross inside dark housing
        for i in range(5, 11):
            px[i, 7] = hi
            px[i, 8] = mid
            px[7, i] = hi
            px[8, i] = mid
        px[7, 7] = (250, 224, 92, 255)
        px[8, 8] = (250, 224, 92, 255)
    elif "honey_generator" in name:
        # Glowing honey fuel gauge bar
        for y in range(5, 11):
            for x in range(6, 10):
                px[x, y] = (242, 186, 48, 255) if y >= 7 else (255, 226, 102, 255)
    elif "incubator" in name or "breeding" in name:
        # Warm amber glass window
        for y in range(5, 11):
            for x in range(4, 12):
                px[x, y] = hi if (x + y) % 3 == 0 else mid
    return img


def _draw_honeycomb_base() -> Image.Image:
    """Two-layer clean-room honeycomb layer0 (outer wax border, tinted by primary_color)."""
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    rows = [
        "................",
        "................",
        ".....OOOOOO.....",
        "...OOMMMMMMOO...",
        "..OMMHHMMHHMMO..",
        ".OMMM..MM..MMMO.",
        ".OMM..MMMM..MMO.",
        ".OMMM..MM..MMMO.",
        ".OMM..MMMM..MMO.",
        "..OMM..MM..MMO..",
        "..OMMSSMMSSMMO..",
        "...OOSSSSSSOO...",
        ".....OOOOOO.....",
        "................",
        "................",
        "................",
    ]
    pal = {
        "O": (128, 128, 128, 255),
        "M": (222, 222, 222, 255),
        "H": (255, 255, 255, 255),
        "S": (176, 176, 176, 255),
    }
    return art._draw_pixels(img, rows, pal)


def _draw_honeycomb_fill() -> Image.Image:
    """Two-layer clean-room honeycomb layer1 (inner cells, tinted by secondary_color)."""
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    rows = [
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....HH..HH.....",
        "....MM....MM....",
        ".....SS..SS.....",
        "....HH....HH....",
        ".....MM..MM.....",
        ".....SS..SS.....",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]
    pal = {
        "H": (255, 255, 255, 255),
        "M": (224, 224, 224, 255),
        "S": (174, 174, 174, 255),
    }
    return art._draw_pixels(img, rows, pal)


def _draw_bee_cage(sturdy: bool) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    col = (142, 162, 184) if sturdy else (196, 148, 72)
    pal = {
        "O": art._outline(col),
        "M": art._tint(col, 1.0),
        "H": art._tint(col, 1.3, 12),
        "G": (186, 228, 242, 195),
        "B": (244, 206, 62, 255),
        "K": (44, 34, 22, 255),
    }
    rows = [
        "................",
        "......OOOO......",
        ".....OHHHHO.....",
        "....OOMMMMOO....",
        "...OOGGGGGGOO...",
        "...OGGBBGGGBO...",
        "...OGGKBGGKBO...",
        "...OGGGBBBGGO...",
        "...OOGGGGGGOO...",
        "...OMMMMMMMMO...",
        "...OOMMMMMMOO...",
        "....OOMMMMOO....",
        ".....OOOOOO.....",
        "................",
        "................",
        "................",
    ]
    return art._draw_pixels(img, rows, pal)


def _draw_upgrade_card(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    img = art._item_sprite(seed, "plate", col)
    px = img.load()
    # Gold corner pins + crisp central diamond emblem
    gold = (242, 206, 68, 255)
    hi = art._tint(col, 1.42, 24)
    for cx, cy in ((3, 4), (12, 4), (3, 11), (12, 11)):
        px[cx, cy] = gold
    for dx, dy in ((0, -2), (-1, -1), (0, -1), (1, -1), (-2, 0), (-1, 0), (0, 0), (1, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (0, 2)):
        px[8 + dx, 7 + dy] = hi if (dx <= 0 and dy <= 0) else art._tint(col, 0.9)
    return img


def generate_block_assets(
    woods: list[str],
    dyes: list[str],
    core_blocks: list[tuple[str, str]],
) -> tuple[int, list[str]]:
    tex_dir = ASSETS_DIR / "textures" / "block"
    bs_dir = ASSETS_DIR / "blockstates"
    mb_dir = ASSETS_DIR / "models" / "block"
    mi_dir = ASSETS_DIR / "models" / "item"
    it_dir = ASSETS_DIR / "items"
    png_count = 0
    block_ids: list[str] = []

    def save_btex(rel: str, img: Image.Image) -> str:
        nonlocal png_count
        art.save_png(img, tex_dir / f"{rel}.png")
        png_count += 1
        return f"{NS}:block/{rel}"

    # Shared canvas end & honey-filled canvas front
    canvas_end = save_btex("hive/canvas_end", _draw_hive_end(art._hash_bytes("pb:canvas_end"), (218, 208, 186)))
    canvas_front_honey = save_btex(
        "hive/canvas_front_honey",
        _draw_hive_front(art._hash_bytes("pb:canvas_front_honey"), (208, 184, 132), honey=True, canvas=True),
    )

    # 1. Vanilla-wood & Canvas Advanced Beehives and Expansion Boxes
    for w in woods:
        col = WOOD_RGB[w]
        w_end = save_btex(f"hive/{w}_end", _draw_hive_end(art._hash_bytes(f"pb:hive_end:{w}"), col))
        w_side = save_btex(f"hive/{w}_side", _draw_hive_side(art._hash_bytes(f"pb:hive_side:{w}"), col))
        w_front = save_btex(f"hive/{w}_front", _draw_hive_front(art._hash_bytes(f"pb:hive_front:{w}"), col, honey=False))
        w_front_h = save_btex(f"hive/{w}_front_honey", _draw_hive_front(art._hash_bytes(f"pb:hive_fh:{w}"), col, honey=True))
        c_side = save_btex(f"hive/{w}_canvas_side", _draw_hive_side(art._hash_bytes(f"pb:c_side:{w}"), art._shift_hue(col, 0.0, -0.35, 0.25)))
        c_front = save_btex(f"hive/{w}_canvas_front", _draw_hive_front(art._hash_bytes(f"pb:c_front:{w}"), col, honey=False, canvas=True))

        # Models for normal hive + honey variant + expansion box + canvas equivalents
        for name, m_end, m_side, m_front, m_front_h in [
            (f"advanced_{w}_beehive", w_end, w_side, w_front, w_front_h),
            (f"advanced_{w}_canvas_beehive", canvas_end, c_side, c_front, canvas_front_honey),
        ]:
            block_ids.append(name)
            write_json(mb_dir / f"{name}.json", {
                "parent": "minecraft:block/orientable_with_bottom",
                "textures": {"top": m_end, "bottom": m_end, "side": m_side, "front": m_front, "particle": m_side},
            })
            write_json(mb_dir / f"{name}_honey.json", {
                "parent": "minecraft:block/orientable_with_bottom",
                "textures": {"top": m_end, "bottom": m_end, "side": m_side, "front": m_front_h, "particle": m_side},
            })
            variants = {}
            for facing, y in FACING_Y.items():
                for hl in range(6):
                    entry: dict[str, object] = {"model": f"{NS}:block/{name}_honey" if hl == 5 else f"{NS}:block/{name}"}
                    if y is not None:
                        entry["y"] = y
                    variants[f"facing={facing},honey_level={hl}"] = entry
            write_json(bs_dir / f"{name}.json", {"variants": variants})
            write_json(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}"})
            write_json(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}})

        for name, m_end, m_side in [
            (f"expansion_box_{w}", w_end, w_side),
            (f"expansion_box_{w}_canvas", canvas_end, c_side),
        ]:
            block_ids.append(name)
            write_json(mb_dir / f"{name}.json", {
                "parent": "minecraft:block/cube_column",
                "textures": {"end": m_end, "side": m_side},
            })
            write_json(bs_dir / f"{name}.json", {"variants": {"": {"model": f"{NS}:block/{name}"}}})
            write_json(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}"})
            write_json(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}})

    # 2. Dyed petrified honey blocks
    for d in dyes:
        name = f"{d}_petrified_honey"
        block_ids.append(name)
        col = art.COLOR_PALETTE[d]
        tex = save_btex(name, _draw_petrified_honey(art._hash_bytes(f"pb:{name}"), col))
        write_json(mb_dir / f"{name}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
        write_json(bs_dir / f"{name}.json", {"variants": {"": {"model": f"{NS}:block/{name}"}}})
        write_json(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}"})
        write_json(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}})

    # Shared machine housing side/top textures
    mach_side = save_btex("machine_side", art._block_metal(art._hash_bytes("pb:machine_side"), (126, 132, 142)))
    mach_top = save_btex("machine_top", art._block_metal(art._hash_bytes("pb:machine_top"), (148, 154, 162)))
    feeder_top = save_btex("feeder_top", art._block_planks(art._hash_bytes("pb:feeder_top"), (174, 134, 68)))

    machine_accents = {
        "centrifuge": (218, 174, 68),
        "powered_centrifuge": (214, 72, 54),
        "heated_centrifuge": (238, 128, 42),
        "breeding_chamber": (224, 108, 156),
        "incubator": (238, 198, 68),
        "honey_generator": (242, 178, 38),
        "bottler": (88, 186, 224),
        "catcher": (146, 118, 72),
        "gene_indexer": (92, 192, 148),
        "cryo_stasis": (118, 212, 242),
    }

    # 3. Core blocks
    for path, tmpl in core_blocks:
        block_ids.append(path)
        seed = art._hash_bytes(f"pb:blk:{path}")
        if path in machine_accents:
            front = save_btex(path, _draw_machine_front(seed, path, machine_accents[path]))
            write_json(mb_dir / f"{path}.json", {
                "parent": "minecraft:block/cube_bottom_top",
                "textures": {"bottom": mach_top, "top": mach_top, "side": front},
            })
            write_json(bs_dir / f"{path}.json", {"variants": {"": {"model": f"{NS}:block/{path}"}}})
        elif path == "feeder":
            front = save_btex(path, art._block_planks(seed, (162, 122, 62)))
            write_json(mb_dir / f"{path}.json", {
                "parent": "minecraft:block/slab",
                "textures": {"bottom": feeder_top, "top": feeder_top, "side": front},
            })
            write_json(mb_dir / f"{path}_top.json", {
                "parent": "minecraft:block/slab_top",
                "textures": {"bottom": feeder_top, "top": feeder_top, "side": front},
            })
            write_json(mb_dir / f"{path}_double.json", {
                "parent": "minecraft:block/cube_column",
                "textures": {"end": feeder_top, "side": front},
            })
            write_json(bs_dir / f"{path}.json", {
                "variants": {
                    "type=bottom": {"model": f"{NS}:block/{path}"},
                    "type=top": {"model": f"{NS}:block/{path}_top"},
                    "type=double": {"model": f"{NS}:block/{path}_double"},
                }
            })
        elif path == "dragon_egg_hive":
            tex = save_btex(path, _draw_hive_front(seed, (64, 48, 86), honey=True))
            write_json(mb_dir / f"{path}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            write_json(bs_dir / f"{path}.json", {"variants": {"": {"model": f"{NS}:block/{path}"}}})
        elif path == "bamboo_hive":
            tex = save_btex(path, _draw_hive_front(seed, (186, 174, 78), honey=False))
            write_json(mb_dir / f"{path}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            write_json(bs_dir / f"{path}.json", {
                "variants": {
                    "axis=y": {"model": f"{NS}:block/{path}"},
                    "axis=z": {"model": f"{NS}:block/{path}", "x": 90},
                    "axis=x": {"model": f"{NS}:block/{path}", "x": 90, "y": 90},
                }
            })
        elif path == "amber":
            tex = save_btex(path, art._block_glass(seed, (238, 152, 34)))
            write_json(mb_dir / f"{path}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            write_json(bs_dir / f"{path}.json", {"variants": {"": {"model": f"{NS}:block/{path}"}}})
        elif path == "jar_oak":
            tex = save_btex(path, art._block_glass(seed, (198, 224, 232)))
            write_json(mb_dir / f"{path}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            write_json(bs_dir / f"{path}.json", {"variants": {"": {"model": f"{NS}:block/{path}"}}})
        elif path == "wax_block":
            tex = save_btex(path, _draw_comb_block(seed, (232, 212, 134)))
            write_json(mb_dir / f"{path}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            write_json(bs_dir / f"{path}.json", {"variants": {"": {"model": f"{NS}:block/{path}"}}})
        elif path == "petrified_honey":
            tex = save_btex(path, _draw_petrified_honey(seed, (214, 162, 68)))
            write_json(mb_dir / f"{path}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            write_json(bs_dir / f"{path}.json", {"variants": {"": {"model": f"{NS}:block/{path}"}}})
        elif path == "inactive_dragon_egg":
            tex = save_btex(path, art._block_stone(seed, (52, 42, 62)))
            write_json(mb_dir / f"{path}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            write_json(bs_dir / f"{path}.json", {"variants": {"": {"model": f"{NS}:block/{path}"}}})
        elif path == "quartz_netherrack":
            tex = save_btex(path, art._block_ore(seed, (236, 228, 220)))
            write_json(mb_dir / f"{path}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            write_json(bs_dir / f"{path}.json", {"variants": {"": {"model": f"{NS}:block/{path}"}}})
        elif path.startswith("comb_"):
            ckey = path.removeprefix("comb_")
            rgb = EXTRA_COMB_COLORS.get(ckey, (0xE8B430, 0x804F40))[0]
            col = ((rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255)
            tex = save_btex(path, _draw_comb_block(seed, col))
            write_json(mb_dir / f"{path}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            write_json(bs_dir / f"{path}.json", {"variants": {"": {"model": f"{NS}:block/{path}"}}})
        elif path.endswith("_nest"):
            is_wood = path.endswith("_wood_nest")
            nest_colors = {
                "oak_wood_nest": (122, 92, 54),
                "spruce_wood_nest": (82, 58, 36),
                "birch_wood_nest": (206, 200, 186),
                "jungle_wood_nest": (118, 86, 52),
                "acacia_wood_nest": (122, 112, 102),
                "dark_oak_wood_nest": (68, 48, 32),
                "cherry_wood_nest": (92, 54, 62),
                "mangrove_wood_nest": (96, 56, 48),
                "stone_nest": (132, 134, 136),
                "coarse_dirt_nest": (118, 84, 56),
                "sand_nest": (218, 204, 156),
                "snow_nest": (236, 242, 246),
                "gravel_nest": (134, 130, 128),
                "sugar_cane_nest": (136, 174, 82),
                "slimy_nest": (108, 198, 92),
                "glowstone_nest": (236, 194, 88),
                "soul_sand_nest": (84, 64, 52),
                "nether_quartz_nest": (152, 62, 58),
                "nether_brick_nest": (64, 34, 38),
                "nether_gold_nest": (146, 72, 52),
                "end_stone_nest": (214, 212, 156),
                "obsidian_nest": (42, 32, 56),
                "bumble_bee_nest": (206, 178, 72),
                "sugarbag_nest": (166, 126, 62),
                "crimson_bee_nest": (126, 48, 76),
                "warped_bee_nest": (48, 124, 118),
            }
            col = nest_colors.get(path, art.pick_base_color(NS, path))
            tex = save_btex(path, _draw_nest(seed, col, is_wood))
            write_json(mb_dir / f"{path}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            if tmpl in ("minecraft:oak_log", "minecraft:spruce_log", "minecraft:birch_log", "minecraft:jungle_log", "minecraft:acacia_log", "minecraft:dark_oak_log", "minecraft:cherry_log", "minecraft:mangrove_log", "minecraft:bamboo_block", "minecraft:hay_block"):
                write_json(bs_dir / f"{path}.json", {
                    "variants": {
                        "axis=y": {"model": f"{NS}:block/{path}"},
                        "axis=z": {"model": f"{NS}:block/{path}", "x": 90},
                        "axis=x": {"model": f"{NS}:block/{path}", "x": 90, "y": 90},
                    }
                })
            elif tmpl == "minecraft:beehive":
                variants = {}
                for facing, y in FACING_Y.items():
                    for hl in range(6):
                        entry = {"model": f"{NS}:block/{path}"}
                        if y is not None:
                            entry["y"] = y
                        variants[f"facing={facing},honey_level={hl}"] = entry
                write_json(bs_dir / f"{path}.json", {"variants": variants})
            else:
                write_json(bs_dir / f"{path}.json", {"variants": {"": {"model": f"{NS}:block/{path}"}}})
        else:
            raise SystemExit(f"[ERROR] Unhandled core block: {path}")

        write_json(mi_dir / f"{path}.json", {"parent": f"{NS}:block/{path}"})
        write_json(it_dir / f"{path}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{path}"}})

    _ = mach_side  # reserved for future side-face variants
    return png_count, block_ids


def generate_item_assets(core_items: list[tuple[str, str]], bee_colors: dict[str, tuple[int, int]]) -> tuple[int, list[str]]:
    tex_dir = ASSETS_DIR / "textures" / "item"
    mi_dir = ASSETS_DIR / "models" / "item"
    it_dir = ASSETS_DIR / "items"
    png_count = 0
    item_ids: list[str] = []

    def save_itex(name: str, img: Image.Image) -> str:
        nonlocal png_count
        art.save_png(img, tex_dir / f"{name}.png")
        png_count += 1
        return f"{NS}:item/{name}"

    # Two shared grayscale honeycomb layers reused by all 35 honeycombs via constant ARGB tints
    comb_l0 = save_itex("honeycomb_base", _draw_honeycomb_base())
    comb_l1 = save_itex("honeycomb_fill", _draw_honeycomb_fill())
    write_json(mi_dir / "configurable_honeycomb.json", {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": comb_l0, "layer1": comb_l1},
    })

    for path, _ in core_items:
        item_ids.append(path)
        seed = art._hash_bytes(f"pb:itm:{path}")
        if path == "configurable_honeycomb":
            write_json(it_dir / f"{path}.json", {
                "model": {
                    "type": "minecraft:model",
                    "model": f"{NS}:item/configurable_honeycomb",
                    "tints": [
                        {"type": "minecraft:constant", "value": argb_i32(0xF2B705)},
                        {"type": "minecraft:constant", "value": argb_i32(0x804F40)},
                    ],
                }
            })
        elif path.startswith("honeycomb_"):
            key = path[len("honeycomb_"):]
            prim, sec = bee_colors.get(key) or EXTRA_COMB_COLORS.get(key) or (0xF2B705, 0x804F40)
            write_json(it_dir / f"{path}.json", {
                "model": {
                    "type": "minecraft:model",
                    "model": f"{NS}:item/configurable_honeycomb",
                    "tints": [
                        {"type": "minecraft:constant", "value": argb_i32(prim)},
                        {"type": "minecraft:constant", "value": argb_i32(sec)},
                    ],
                }
            })
        elif path == "bee_cage":
            tex = save_itex(path, _draw_bee_cage(sturdy=False))
            write_json(mi_dir / f"{path}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": tex}})
            write_json(it_dir / f"{path}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{path}"}})
        elif path == "sturdy_bee_cage":
            tex = save_itex(path, _draw_bee_cage(sturdy=True))
            write_json(mi_dir / f"{path}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": tex}})
            write_json(it_dir / f"{path}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{path}"}})
        elif path.startswith("upgrade_"):
            col = art.pick_base_color(NS, path)
            tex = save_itex(path, _draw_upgrade_card(seed, col))
            write_json(mi_dir / f"{path}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": tex}})
            write_json(it_dir / f"{path}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{path}"}})
        else:
            cat_overrides = {
                "honey_treat": "food",
                "treat_on_a_stick": "rod",
                "bee_bomb": "orb",
                "bee_bomb_angry": "orb",
                "nest_locator": "gear",
                "gene": "book",
                "gene_bottle": "bottle",
                "wax": "comb",
                "honey_bucket": "bottle",
                "milk_bottle": "bottle",
                "draconic_dust": "dust",
                "draconic_chunk": "raw_ore",
                "obsidian_shard": "gem",
                "wither_skull_chip": "nugget",
                "stone_chip": "nugget",
                "wood_chip": "rod",
                "sugarbag_honeycomb": "comb",
                "bee_nest_diamond_helmet": "helmet",
            }
            col_overrides = {
                "honey_treat": (236, 178, 52),
                "bee_bomb_angry": (212, 58, 48),
                "wax": (236, 218, 138),
                "honey_bucket": (238, 168, 34),
                "milk_bottle": (240, 242, 246),
                "draconic_dust": (194, 72, 232),
                "draconic_chunk": (92, 42, 132),
                "obsidian_shard": (58, 42, 78),
                "sugarbag_honeycomb": (222, 164, 48),
                "bee_nest_diamond_helmet": (92, 218, 210),
            }
            cat = cat_overrides.get(path)
            col = col_overrides.get(path)
            img = art.make_texture(NS, path, is_block=False, category=cat, color=col)
            tex = save_itex(path, img)
            write_json(mi_dir / f"{path}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": tex}})
            write_json(it_dir / f"{path}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{path}"}})

    return png_count, item_ids


def generate_loot_tables(all_blocks: list[tuple[str, str]]) -> int:
    lt_dir = DATA_DIR / "loot_table" / "blocks"
    lt_dir.mkdir(parents=True, exist_ok=True)
    expected: set[Path] = set()
    for path, _ in all_blocks:
        out = lt_dir / f"{path}.json"
        write_json(out, {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{path}"}],
                    "rolls": 1,
                }
            ],
            "random_sequence": f"{NS}:blocks/{path}",
        })
        expected.add(out)
    for existing in lt_dir.glob("*.json"):
        if existing not in expected:
            existing.unlink()
    return len(expected)


def shaped(pattern: list[str], key: dict[str, str], result_id: str, count: int = 1) -> dict[str, object]:
    res: dict[str, object] = {"id": result_id}
    if count != 1:
        res["count"] = count
    return {"type": "minecraft:crafting_shaped", "pattern": pattern, "key": key, "result": res}


def shapeless(ingredients: list[str], result_id: str, count: int = 1) -> dict[str, object]:
    res: dict[str, object] = {"id": result_id}
    if count != 1:
        res["count"] = count
    return {"type": "minecraft:crafting_shapeless", "ingredients": ingredients, "result": res}


def generate_recipes(woods: list[str], dyes: list[str]) -> dict[str, dict[str, object]]:
    recipes: dict[str, dict[str, object]] = {}
    for w in woods:
        planks = f"minecraft:{w}_planks"
        slab = f"minecraft:{w}_slab"
        hive_id = f"{NS}:advanced_{w}_beehive"
        exp_id = f"{NS}:expansion_box_{w}"
        recipes[f"hives/advanced_{w}_beehive"] = shaped(["PPP", "HCH", "SPS"], {"P": planks, "H": "minecraft:honeycomb", "C": "minecraft:beehive", "S": slab}, hive_id)
        recipes[f"expansion_boxes/expansion_box_{w}"] = shaped(["PPP", "PHP", "PPP"], {"P": planks, "H": "minecraft:honeycomb"}, exp_id)
        recipes[f"hives/advanced_{w}_canvas_beehive"] = shaped(["PPP", "PHP", "PPP"], {"P": "minecraft:paper", "H": hive_id}, f"{NS}:advanced_{w}_canvas_beehive")
        recipes[f"expansion_boxes/expansion_box_{w}_canvas"] = shaped(["PPP", "PHP", "PPP"], {"P": "minecraft:paper", "H": exp_id}, f"{NS}:expansion_box_{w}_canvas")
    for d in dyes:
        recipes[f"petrified_honey/{d}_petrified_honey"] = shaped(["HHH", "HDH", "HHH"], {"H": f"{NS}:petrified_honey", "D": f"minecraft:{d}_dye"}, f"{NS}:{d}_petrified_honey", 8)

    recipes["bamboo_hive"] = shaped(["BBB", "BHB", "BBB"], {"B": "minecraft:bamboo", "H": "minecraft:honeycomb"}, f"{NS}:bamboo_hive")
    recipes["dragon_egg_hive"] = shaped(["ECE", "EBE", "EDE"], {"E": "minecraft:end_stone", "C": "minecraft:dragon_egg", "B": f"{NS}:advanced_oak_beehive", "D": f"{NS}:draconic_chunk"}, f"{NS}:dragon_egg_hive")
    recipes["centrifuge"] = shaped(["I I", "IGI", "III"], {"I": "minecraft:iron_ingot", "G": "minecraft:grindstone"}, f"{NS}:centrifuge")
    recipes["powered_centrifuge"] = shaped(["RIR", "ICI", "RIR"], {"R": "minecraft:redstone", "I": "minecraft:iron_ingot", "C": f"{NS}:centrifuge"}, f"{NS}:powered_centrifuge")
    recipes["heated_centrifuge"] = shaped(["III", "UDU", "CGC"], {"I": "minecraft:iron_ingot", "C": "minecraft:copper_block", "D": f"{NS}:inactive_dragon_egg", "U": f"{NS}:upgrade_time", "G": f"{NS}:powered_centrifuge"}, f"{NS}:heated_centrifuge")
    recipes["breeding_chamber"] = shaped(["IRI", "IUI", "III"], {"I": "minecraft:iron_ingot", "R": "minecraft:rose_bush", "U": f"{NS}:upgrade_child"}, f"{NS}:breeding_chamber")
    recipes["incubator"] = shaped(["IDI", "IHI", "III"], {"I": "minecraft:iron_ingot", "D": "minecraft:daylight_detector", "H": "minecraft:hay_block"}, f"{NS}:incubator")
    recipes["honey_generator"] = shaped(["IHI", "IFI", "III"], {"I": "minecraft:iron_ingot", "H": f"{NS}:honey_bucket", "F": "minecraft:furnace"}, f"{NS}:honey_generator")
    recipes["bottler"] = shaped(["I I", "IGI", "III"], {"I": "minecraft:iron_ingot", "G": "minecraft:glass_bottle"}, f"{NS}:bottler")
    recipes["catcher"] = shaped(["III", "WCW", "WWW"], {"I": "minecraft:iron_bars", "W": "#minecraft:planks", "C": f"{NS}:bee_cage"}, f"{NS}:catcher")
    recipes["feeder"] = shaped(["SSS", "S S"], {"S": "minecraft:oak_slab"}, f"{NS}:feeder", 3)
    recipes["gene_indexer"] = shaped(["IRI", "IBI", "III"], {"I": "minecraft:iron_ingot", "R": "minecraft:redstone_block", "B": "minecraft:bookshelf"}, f"{NS}:gene_indexer")
    recipes["cryo_stasis"] = shaped(["IPI", "ICI", "III"], {"I": "minecraft:iron_ingot", "P": "minecraft:packed_ice", "C": f"{NS}:sturdy_bee_cage"}, f"{NS}:cryo_stasis")
    recipes["bee_cage"] = shaped([" H ", "HWH", " H "], {"H": "minecraft:honeycomb", "W": "#minecraft:planks"}, f"{NS}:bee_cage", 4)
    recipes["sturdy_bee_cage"] = shaped(["IHI", "GCG", "IHI"], {"I": "minecraft:iron_ingot", "H": "minecraft:honeycomb", "G": "minecraft:glass", "C": f"{NS}:bee_cage"}, f"{NS}:sturdy_bee_cage")
    recipes["honey_treat"] = shapeless(["minecraft:honeycomb", "minecraft:honey_bottle"], f"{NS}:honey_treat")
    recipes["treat_on_a_stick"] = shaped(["F  ", " T "], {"F": "minecraft:fishing_rod", "T": f"{NS}:honey_treat"}, f"{NS}:treat_on_a_stick")
    recipes["bee_bomb"] = shaped(["GCP"], {"G": "minecraft:glass_bottle", "C": f"{NS}:bee_cage", "P": "minecraft:gunpowder"}, f"{NS}:bee_bomb")
    recipes["bee_bomb_angry"] = shapeless([f"{NS}:bee_bomb", "minecraft:redstone"], f"{NS}:bee_bomb_angry")
    recipes["nest_locator"] = shaped(["GIG", "GNG", "GGG"], {"G": "minecraft:gold_nugget", "I": "minecraft:iron_bars", "N": "minecraft:note_block"}, f"{NS}:nest_locator")
    recipes["wax_block"] = shaped(["WW", "WW"], {"W": f"{NS}:wax"}, f"{NS}:wax_block")
    recipes["wax_from_block"] = shapeless([f"{NS}:wax_block"], f"{NS}:wax", 4)
    recipes["petrified_honey"] = shaped(["HH", "HH"], {"H": "minecraft:honey_block"}, f"{NS}:petrified_honey", 4)
    recipes["draconic_chunk"] = shaped(["DDD", "DOD", "DDD"], {"D": f"{NS}:draconic_dust", "O": "minecraft:obsidian"}, f"{NS}:draconic_chunk")
    recipes["bee_nest_diamond_helmet"] = shapeless(["minecraft:diamond_helmet", "minecraft:beehive"], f"{NS}:bee_nest_diamond_helmet")

    for comb in ("powdery", "ghostly", "milky"):
        recipes[f"comb_block/{comb}_comb_to_block"] = shaped(["CC", "CC"], {"C": f"{NS}:honeycomb_{comb}"}, f"{NS}:comb_{comb}")
        recipes[f"comb_block/{comb}_block_to_comb"] = shapeless([f"{NS}:comb_{comb}"], f"{NS}:honeycomb_{comb}", 4)

    recipes["upgrades/upgrade_base"] = shaped(["HWH", "WPW", "HWH"], {"H": "minecraft:honeycomb", "W": f"{NS}:wax", "P": "minecraft:paper"}, f"{NS}:upgrade_base")
    recipes["upgrades/upgrade_productivity"] = shaped(["CHC", "HBP", "CHC"], {"C": "minecraft:honeycomb_block", "H": "minecraft:honey_bottle", "B": f"{NS}:upgrade_base", "P": "minecraft:copper_ingot"}, f"{NS}:upgrade_productivity")
    recipes["upgrades/upgrade_productivity_2"] = shaped([" G ", "UBU", " G "], {"G": "minecraft:gold_block", "U": f"{NS}:upgrade_productivity", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_productivity_2")
    recipes["upgrades/upgrade_productivity_3"] = shaped([" D ", "UBU", " D "], {"D": "minecraft:diamond_block", "U": f"{NS}:upgrade_productivity_2", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_productivity_3")
    recipes["upgrades/upgrade_productivity_4"] = shaped([" N ", "UBU", " N "], {"N": "minecraft:netherite_ingot", "U": f"{NS}:upgrade_productivity_3", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_productivity_4")
    recipes["upgrades/upgrade_time"] = shaped(["RCR", "CBC", "RCR"], {"R": "minecraft:redstone", "C": "minecraft:sugar", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_time")
    recipes["upgrades/upgrade_time_2"] = shaped([" G ", "UBU", " G "], {"G": "minecraft:clock", "U": f"{NS}:upgrade_time", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_time_2")
    recipes["upgrades/upgrade_simulator"] = shaped(["EPE", "PBP", "EPE"], {"E": "minecraft:ender_pearl", "P": "minecraft:amethyst_shard", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_simulator")
    recipes["upgrades/upgrade_block"] = shaped(["HHH", "HBH", "HHH"], {"H": "minecraft:honeycomb_block", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_block")
    recipes["upgrades/upgrade_range"] = shaped(["PPP", "PBP", "PPP"], {"P": "minecraft:piston", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_range")
    recipes["upgrades/upgrade_child"] = shaped(["EEE", "EBE", "EEE"], {"E": "minecraft:egg", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_child")
    recipes["upgrades/upgrade_adult"] = shaped(["GGG", "GBG", "GGG"], {"G": "minecraft:golden_carrot", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_adult")
    recipes["upgrades/upgrade_stability"] = shaped(["OOO", "OBO", "OOO"], {"O": "minecraft:obsidian", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_stability")
    recipes["upgrades/upgrade_gene_sampler"] = shaped(["III", "SBS", "III"], {"I": "minecraft:iron_ingot", "S": "minecraft:shears", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_gene_sampler")
    recipes["upgrades/upgrade_anti_teleport"] = shaped(["CCC", "CBC", "CCC"], {"C": "minecraft:chorus_fruit", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_anti_teleport")
    recipes["upgrades/upgrade_entity_filter"] = shaped(["NNN", "NBN", "NNN"], {"N": "minecraft:paper", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_entity_filter")
    recipes["upgrades/upgrade_pollen_sieve"] = shaped(["FFF", "FBF", "FFF"], {"F": "minecraft:string", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_pollen_sieve")
    recipes["upgrades/upgrade_biome"] = shaped(["CCC", "CBC", "CCC"], {"C": "minecraft:compass", "B": f"{NS}:upgrade_base"}, f"{NS}:upgrade_biome")

    rec_dir = DATA_DIR / "recipe"
    expected: set[Path] = set()
    for rel, obj in recipes.items():
        out = rec_dir / f"{rel}.json"
        write_json(out, obj)
        expected.add(out)
    for existing in rec_dir.rglob("*.json"):
        if existing not in expected:
            existing.unlink()
    return recipes


def generate_tags(woods: list[str], dyes: list[str], core_blocks: list[tuple[str, str]], core_items: list[tuple[str, str]]) -> int:
    tags_dir = DATA_DIR / "tags"
    hives = [f"{NS}:advanced_{w}_beehive" for w in woods] + [f"{NS}:advanced_{w}_canvas_beehive" for w in woods]
    boxes = [f"{NS}:expansion_box_{w}" for w in woods] + [f"{NS}:expansion_box_{w}_canvas" for w in woods]
    nests = [f"{NS}:{p}" for p, _ in core_blocks if p.endswith("_nest")]
    petrified = [f"{NS}:petrified_honey"] + [f"{NS}:{d}_petrified_honey" for d in dyes]
    upgrades = [f"{NS}:{p}" for p, _ in core_items if p.startswith("upgrade_")]
    combs = [f"{NS}:{p}" for p, _ in core_items if p.startswith("honeycomb_")]
    tag_files = {
        "block/advanced_beehives.json": {"values": hives + [f"{NS}:dragon_egg_hive", f"{NS}:bamboo_hive"]},
        "block/canvas_beehives.json": {"values": [f"{NS}:advanced_{w}_canvas_beehive" for w in woods]},
        "block/expansion_boxes.json": {"values": boxes},
        "block/canvas_expansion_boxes.json": {"values": [f"{NS}:expansion_box_{w}_canvas" for w in woods]},
        "block/solitary_nests.json": {"values": nests},
        "block/petrified_honey.json": {"values": petrified},
        "item/upgrades.json": {"values": upgrades},
        "item/honeycombs.json": {"values": combs},
    }
    for rel, body in tag_files.items():
        write_json(tags_dir / rel, body)
    return len(tag_files)


def verify_all(all_blocks: list[tuple[str, str]], core_items: list[tuple[str, str]], recipes: dict[str, dict[str, object]]) -> None:
    vanilla_bs_dir = VANILLA_RES / "assets" / "minecraft" / "blockstates"
    mismatches = []
    for path, tmpl in all_blocks:
        tname = tmpl.split(":", 1)[1]
        tbs = json.loads((vanilla_bs_dir / f"{tname}.json").read_text(encoding="utf-8"))
        expected_keys = set((tbs.get("variants") or {}).keys())
        bs = json.loads((ASSETS_DIR / "blockstates" / f"{path}.json").read_text(encoding="utf-8"))
        actual_keys = set((bs.get("variants") or {}).keys())
        if actual_keys != expected_keys:
            mismatches.append((path, tmpl, sorted(expected_keys)[:3], sorted(actual_keys)[:3]))
    if mismatches:
        raise SystemExit(f"[BLOCKSTATE MISMATCH] {len(mismatches)} mismatch(es): {mismatches[:5]}")

    vanilla_items = {f"minecraft:{p.stem}" for p in (VANILLA_RES / "assets" / "minecraft" / "items").glob("*.json")}
    pb_items = {f"{NS}:{p}" for p, _ in all_blocks} | {f"{NS}:{p}" for p, _ in core_items}
    known_items = vanilla_items | pb_items
    bad_refs = []
    for rname, robj in recipes.items():
        res_id = str((robj.get("result") or {}).get("id", ""))  # type: ignore[union-attr]
        if res_id not in known_items:
            bad_refs.append((rname, "result", res_id))
        refs = (robj.get("key") or {}).values() if robj.get("type") == "minecraft:crafting_shaped" else (robj.get("ingredients") or [])  # type: ignore[union-attr]
        for ref in refs:
            if isinstance(ref, str) and not ref.startswith("#") and ref not in known_items:
                bad_refs.append((rname, "ingredient", ref))
    if bad_refs:
        raise SystemExit(f"[RECIPE ERROR] Invalid item refs: {bad_refs[:10]}")

    # Verify every model texture ref exists locally
    missing_tex = []
    for mp in (ASSETS_DIR / "models").rglob("*.json"):
        mj = json.loads(mp.read_text(encoding="utf-8"))
        for tk, tv in (mj.get("textures") or {}).items():
            if isinstance(tv, str) and tv.startswith(f"{NS}:"):
                trel = ASSETS_DIR / "textures" / (tv.split(":", 1)[1] + ".png")
                if not trel.is_file():
                    missing_tex.append((str(mp), tk, tv))
    if missing_tex:
        raise SystemExit(f"[MISSING TEXTURE] {missing_tex[:10]}")


def main() -> None:
    woods, dyes, core_blocks, core_items, bee_colors = parse_rust_catalogs()
    all_blocks: list[tuple[str, str]] = []
    for w in woods:
        all_blocks.append((f"advanced_{w}_beehive", "minecraft:beehive"))
        all_blocks.append((f"advanced_{w}_canvas_beehive", "minecraft:beehive"))
        all_blocks.append((f"expansion_box_{w}", "minecraft:oak_planks"))
        all_blocks.append((f"expansion_box_{w}_canvas", "minecraft:oak_planks"))
    for d in dyes:
        all_blocks.append((f"{d}_petrified_honey", "minecraft:stone"))
    all_blocks.extend(core_blocks)

    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    b_pngs, block_ids = generate_block_assets(woods, dyes, core_blocks)
    i_pngs, item_ids = generate_item_assets(core_items, bee_colors)
    art.write_lang(MOD_DIR, NS, block_ids, item_ids, tab_title="Productive Bees")
    n_lt = generate_loot_tables(all_blocks)
    recipes = generate_recipes(woods, dyes)
    n_tags = generate_tags(woods, dyes, core_blocks, core_items)
    verify_all(all_blocks, core_items, recipes)

    print(
        f"[CLEAN_ROOM_ORIGINAL OK] blocks={len(all_blocks)} items={len(core_items)} "
        f"block_pngs={b_pngs} item_pngs={i_pngs} total_pngs={b_pngs + i_pngs} "
        f"loot_tables={n_lt} recipes={len(recipes)} tags={n_tags} (0 [[jar]], 0 upstream ARR)"
    )


if __name__ == "__main__":
    main()
