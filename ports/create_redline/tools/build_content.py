#!/usr/bin/env python3
"""Generate clean-room textures, models, blockstates, MC 26.4.1 items/*.json, atlas,
lang, Horizon block/item/creative_tab definitions, loot tables, tags, and recipes
for Create: Redline (create_redline).

Zero Create ARR assets are copied; every texture is procedurally generated.
The 3x3 Steam Redliner housing + dual-stage rotor geometry is adapted from
Dawnforger's MIT-licensed tools/gen_turbine_models.py.
"""
import json
import math
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
MOD = ROOT / "mod"
ASSETS = MOD / "assets" / "create_redline"
MC_ATLAS = MOD / "assets" / "minecraft" / "atlases"
DATA = MOD / "data" / "create_redline"
C_DATA = MOD / "data" / "c"

TIERS = {
    "allthemodium": {
        "label": "Allthemodium",
        "hi": (255, 224, 102, 255),
        "mid": (235, 174, 42, 255),
        "lo": (166, 104, 16, 255),
        "dark": (102, 60, 8, 255),
        "map_color": 30,
    },
    "vibranium": {
        "label": "Vibranium",
        "hi": (122, 255, 206, 255),
        "mid": (46, 214, 152, 255),
        "lo": (19, 135, 96, 255),
        "dark": (10, 74, 54, 255),
        "map_color": 33,
    },
    "unobtainium": {
        "label": "Unobtainium",
        "hi": (224, 156, 255, 255),
        "mid": (176, 78, 245, 255),
        "lo": (104, 34, 166, 255),
        "dark": (56, 16, 94, 255),
        "map_color": 24,
    },
}


def wjson(path: Path, obj) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


# ---------------------------------------------------------------------------
# Clean-room procedural textures (16x16 PNGs)
# ---------------------------------------------------------------------------

def make_metal_plate(path: Path, hi, mid, lo, dark, rivets=True) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    img = Image.new("RGBA", (16, 16), mid)
    px = img.load()
    for y in range(16):
        for x in range(16):
            # Subtle brushed metallic diagonal sheen
            noise = ((x * 13 + y * 29) ^ (x * 7)) & 7
            if x == 0 or y == 0:
                px[x, y] = hi
            elif x == 15 or y == 15:
                px[x, y] = dark
            elif x == 1 or y == 1:
                px[x, y] = hi if noise > 2 else mid
            elif x == 14 or y == 14:
                px[x, y] = lo
            elif (x + y) % 5 == 0 and noise < 4:
                px[x, y] = hi
            elif noise == 0:
                px[x, y] = lo
            else:
                px[x, y] = mid
    if rivets:
        for rx, ry in [(2, 2), (13, 2), (2, 13), (13, 13)]:
            px[rx, ry] = dark
            if rx + 1 < 15:
                px[rx + 1, ry] = hi
    img.save(path)


def make_shaft_side(path: Path, hi, mid, lo, dark) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    img = Image.new("RGBA", (16, 16), mid)
    px = img.load()
    for y in range(16):
        for x in range(16):
            if x < 6 or x > 9:
                px[x, y] = mid if (x + y) % 4 else lo
            elif x == 6:
                px[x, y] = hi
            elif x == 9:
                px[x, y] = dark
            else:
                px[x, y] = hi if y % 4 == 0 else (lo if y % 4 == 2 else mid)
            if y in (0, 15):
                px[x, y] = dark
    img.save(path)


def make_shaft_end(path: Path, hi, mid, lo, dark) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    img = Image.new("RGBA", (16, 16), dark)
    px = img.load()
    for y in range(16):
        for x in range(16):
            if 5 <= x <= 10 and 5 <= y <= 10:
                if x == 5 or y == 5:
                    px[x, y] = hi
                elif x == 10 or y == 10:
                    px[x, y] = dark
                elif (x + y) % 2 == 0:
                    px[x, y] = mid
                else:
                    px[x, y] = lo
            else:
                px[x, y] = mid
    img.save(path)


def make_gearbox(path: Path, hi, mid, lo, dark, with_hole=True) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    img = Image.new("RGBA", (16, 16), lo)
    px = img.load()
    for y in range(16):
        for x in range(16):
            edge = x in (0, 15) or y in (0, 15)
            inner = x in (1, 14) or y in (1, 14)
            diag = abs(x - y) <= 0 or abs(x + y - 15) <= 0
            if edge:
                px[x, y] = dark
            elif inner:
                px[x, y] = hi if (x < 14 and y < 14) else lo
            elif diag and 3 <= x <= 12 and 3 <= y <= 12:
                px[x, y] = hi
            else:
                px[x, y] = mid if ((x ^ y) & 3) != 0 else lo
    for rx, ry in [(2, 2), (13, 2), (2, 13), (13, 13)]:
        px[rx, ry] = dark
    if with_hole:
        for y in range(5, 11):
            for x in range(5, 11):
                if x in (5, 10) or y in (5, 10):
                    px[x, y] = dark
                else:
                    px[x, y] = (34, 34, 42, 255)
    img.save(path)


def make_cog_face(path: Path, hi, mid, lo, dark) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    img = Image.new("RGBA", (16, 16), mid)
    px = img.load()
    for y in range(16):
        for x in range(16):
            dx = x - 7.5
            dy = y - 7.5
            r = math.hypot(dx, dy)
            if r > 6.8:
                px[x, y] = dark
            elif r > 4.2:
                px[x, y] = hi if dx + dy < 0 else lo
            elif r > 2.2:
                px[x, y] = mid if (x + y) % 2 == 0 else lo
            else:
                px[x, y] = dark
    img.save(path)


def make_sheet_item(path: Path, hi, mid, lo, dark) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.polygon([(3, 11), (6, 4), (13, 4), (11, 12)], fill=mid, outline=dark)
    d.line([(6, 5), (12, 5)], fill=hi)
    d.line([(4, 10), (6, 5)], fill=hi)
    d.line([(5, 11), (10, 11)], fill=lo)
    d.line([(7, 8), (11, 6)], fill=hi)
    img.save(path)


def make_logo(path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    img = Image.new("RGBA", (64, 64), (24, 22, 30, 255))
    d = ImageDraw.Draw(img)
    d.ellipse([6, 6, 58, 58], fill=(176, 78, 245, 255), outline=(255, 224, 102, 255), width=3)
    d.ellipse([18, 18, 46, 46], fill=(46, 214, 152, 255), outline=(16, 16, 22, 255), width=2)
    d.ellipse([26, 26, 38, 38], fill=(24, 22, 30, 255))
    img.save(path)


# ---------------------------------------------------------------------------
# Steam Redliner 3x3 housing + dual-stage rotor model geometry (adapted MIT)
# ---------------------------------------------------------------------------

def splits(lo, hi):
    cuts = [lo] + [c for c in range(-16, 49, 16) if lo < c < hi] + [hi]
    return list(zip(cuts, cuts[1:]))


def local(lo, hi):
    base = math.floor(lo / 16) * 16
    return lo - base, hi - base


def face_uvs(f, t):
    (x1, x2), (y1, y2), (z1, z2) = local(f[0], t[0]), local(f[1], t[1]), local(f[2], t[2])
    return {
        "north": [16 - x2, 16 - y2, 16 - x1, 16 - y1],
        "south": [x1, 16 - y2, x2, 16 - y1],
        "west": [z1, 16 - y2, z2, 16 - y1],
        "east": [16 - z2, 16 - y2, 16 - z1, 16 - y1],
        "up": [x1, z1, x2, z2],
        "down": [x1, 16 - z2, x2, 16 - z1],
    }


def tbox(frm, to, tex, rotation=None, faces_tex=None, split=True):
    ranges = [splits(frm[i], to[i]) if split else [(frm[i], to[i])] for i in range(3)]
    out = []
    for xr in ranges[0]:
        for yr in ranges[1]:
            for zr in ranges[2]:
                f, t = [xr[0], yr[0], zr[0]], [xr[1], yr[1], zr[1]]
                uvs = face_uvs(f, t)
                el = {
                    "from": f,
                    "to": t,
                    "faces": {
                        d: {"uv": uv, "texture": "#" + (faces_tex or {}).get(d, tex)}
                        for d, uv in uvs.items()
                    },
                }
                if rotation:
                    el["rotation"] = rotation
                out.append(el)
    return out


def blade_stage(y0, y1, half_len, angles, width=4):
    e = []
    lo, hi = 8 - half_len, 8 + half_len
    for along, angle in angles:
        rot = {"origin": [8, (y0 + y1) / 2, 8], "axis": "y", "angle": angle} if angle else None
        if along == "x":
            e += tbox([lo, y0, 8 - width / 2], [hi, y1, 8 + width / 2], "blade", rot)
        else:
            e += tbox([8 - width / 2, y0, lo], [8 + width / 2, y1, hi], "blade", rot)
    return e


def turbine_housing():
    e = []
    e += tbox([-16, 0, -16], [32, 2, 32], "plate")
    e += tbox([-16, 2, -16], [32, 16, -12], "copper")
    e += tbox([-16, 2, 28], [32, 16, 32], "copper")
    e += tbox([-16, 2, -12], [-12, 16, 28], "copper")
    e += tbox([28, 2, -12], [32, 16, 28], "copper")
    e += tbox([-12, 13, -12], [28, 16, -8], "brass")
    e += tbox([-12, 13, 24], [28, 16, 28], "brass")
    e += tbox([-12, 13, -8], [-8, 16, 24], "brass")
    e += tbox([24, 13, -8], [28, 16, 24], "brass")
    for x, z in [(-15, -15), (27, -15), (-15, 27), (27, 27)]:
        e += tbox([x, 16, z], [x + 4, 17, z + 4], "brass_block")
    e += tbox([-12, 2, 7], [28, 3, 9], "plate")
    e += tbox([7, 2, -12], [9, 3, 28], "plate")
    e += tbox([4, 2, 4], [12, 4, 12], "brass_block", split=False)
    return e


def turbine_rotor():
    e = []
    e += blade_stage(10, 12, 18, [("x", 0), ("z", 0), ("x", 45), ("z", 45)])
    e += blade_stage(6, 8, 16, [("x", 22.5), ("x", -22.5), ("z", 22.5), ("z", -22.5)])
    e += tbox([5, 4, 5], [11, 13, 11], "brass_block", split=False)
    e += tbox([6, 13, 6], [10, 14, 10], "brass_block", split=False)
    e += tbox([6, 14, 6], [10, 16, 10], "axis", faces_tex={"up": "axis_top", "down": "axis_top"}, split=False)
    return e


# ---------------------------------------------------------------------------
# Block/item model JSON helpers
# ---------------------------------------------------------------------------

def shaft_model(tex_side, tex_end):
    return {
        "textures": {"side": tex_side, "end": tex_end, "particle": tex_side},
        "elements": [
            {
                "from": [6, 0, 6],
                "to": [10, 16, 10],
                "faces": {
                    "north": {"uv": [6, 0, 10, 16], "texture": "#side"},
                    "south": {"uv": [6, 0, 10, 16], "texture": "#side"},
                    "west": {"uv": [6, 0, 10, 16], "texture": "#side"},
                    "east": {"uv": [6, 0, 10, 16], "texture": "#side"},
                    "up": {"uv": [5, 5, 11, 11], "texture": "#end"},
                    "down": {"uv": [5, 5, 11, 11], "texture": "#end"},
                },
            }
        ],
    }


def cog_model(tex_face, tex_side, tex_end, large=False):
    r = 16 if large else 12
    lo = 8 - r // 2
    hi = 8 + r // 2
    elems = [
        {
            "from": [6, 0, 6],
            "to": [10, 16, 10],
            "faces": {
                "north": {"uv": [6, 0, 10, 16], "texture": "#side"},
                "south": {"uv": [6, 0, 10, 16], "texture": "#side"},
                "west": {"uv": [6, 0, 10, 16], "texture": "#side"},
                "east": {"uv": [6, 0, 10, 16], "texture": "#side"},
                "up": {"uv": [5, 5, 11, 11], "texture": "#end"},
                "down": {"uv": [5, 5, 11, 11], "texture": "#end"},
            },
        },
        {
            "from": [lo, 6, lo],
            "to": [hi, 10, hi],
            "faces": {
                "north": {"uv": [0, 6, 16, 10], "texture": "#face"},
                "south": {"uv": [0, 6, 16, 10], "texture": "#face"},
                "west": {"uv": [0, 6, 16, 10], "texture": "#face"},
                "east": {"uv": [0, 6, 16, 10], "texture": "#face"},
                "up": {"uv": [0, 0, 16, 16], "texture": "#face"},
                "down": {"uv": [0, 0, 16, 16], "texture": "#face"},
            },
        },
    ]
    # Add diagonal teeth wheel for visual distinction from plain blocks
    elems.append(
        {
            "from": [lo, 6, lo],
            "to": [hi, 10, hi],
            "rotation": {"origin": [8, 8, 8], "axis": "y", "angle": 45},
            "faces": {
                "north": {"uv": [0, 6, 16, 10], "texture": "#face"},
                "south": {"uv": [0, 6, 16, 10], "texture": "#face"},
                "west": {"uv": [0, 6, 16, 10], "texture": "#face"},
                "east": {"uv": [0, 6, 16, 10], "texture": "#face"},
                "up": {"uv": [0, 0, 16, 16], "texture": "#face"},
                "down": {"uv": [0, 0, 16, 16], "texture": "#face"},
            },
        }
    )
    return {
        "textures": {"face": tex_face, "side": tex_side, "end": tex_end, "particle": tex_face},
        "elements": elems,
    }


def gearbox_model(tex_open, tex_closed):
    return {
        "textures": {"open": tex_open, "closed": tex_closed, "particle": tex_open},
        "elements": [
            {
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "faces": {
                    "north": {"texture": "#open"},
                    "south": {"texture": "#open"},
                    "west": {"texture": "#open"},
                    "east": {"texture": "#open"},
                    "up": {"texture": "#closed"},
                    "down": {"texture": "#closed"},
                },
            }
        ],
    }


def item_pointer(model_ref: str) -> dict:
    return {"model": {"type": "minecraft:model", "model": model_ref}}


def axis_blockstate(model_ref: str) -> dict:
    return {
        "variants": {
            "axis=y": {"model": model_ref},
            "axis=x": {"model": model_ref, "x": 90, "y": 90},
            "axis=z": {"model": model_ref, "x": 90},
        }
    }


def main() -> None:
    tex_dir = ASSETS / "textures"
    atlas_sources = []

    def add_sprite(rel: str) -> str:
        res = f"create_redline:{rel}"
        atlas_sources.append({"type": "single", "resource": res})
        return res

    # Clean-room Steam Redliner housing textures
    make_metal_plate(tex_dir / "block" / "turbine_plate.png", (120, 124, 134, 255), (76, 80, 90, 255), (52, 55, 64, 255), (30, 32, 38, 255))
    make_metal_plate(tex_dir / "block" / "turbine_copper.png", (232, 148, 108, 255), (196, 106, 68, 255), (144, 72, 44, 255), (90, 40, 22, 255))
    make_metal_plate(tex_dir / "block" / "turbine_brass.png", (250, 224, 130, 255), (218, 178, 78, 255), (168, 128, 44, 255), (108, 78, 20, 255))
    make_metal_plate(tex_dir / "block" / "turbine_brass_block.png", (255, 232, 146, 255), (228, 188, 86, 255), (176, 136, 48, 255), (112, 82, 24, 255), rivets=False)
    make_shaft_side(tex_dir / "block" / "turbine_axis.png", (200, 204, 212, 255), (138, 144, 154, 255), (92, 96, 106, 255), (54, 58, 66, 255))
    make_shaft_end(tex_dir / "block" / "turbine_axis_top.png", (200, 204, 212, 255), (138, 144, 154, 255), (92, 96, 106, 255), (54, 58, 66, 255))
    make_logo(ASSETS / "icon.png")

    for s in [
        "block/turbine_plate",
        "block/turbine_copper",
        "block/turbine_brass",
        "block/turbine_brass_block",
        "block/turbine_axis",
        "block/turbine_axis_top",
    ]:
        add_sprite(s)

    base_turbine_tex = {
        "plate": "create_redline:block/turbine_plate",
        "copper": "create_redline:block/turbine_copper",
        "brass": "create_redline:block/turbine_brass",
        "brass_block": "create_redline:block/turbine_brass_block",
        "axis": "create_redline:block/turbine_axis",
        "axis_top": "create_redline:block/turbine_axis_top",
        "particle": "create_redline:block/turbine_copper",
    }

    wjson(
        ASSETS / "models" / "block" / "steam_redliner" / "housing.json",
        {"textures": {**base_turbine_tex, "blade": base_turbine_tex["plate"]}, "ambientocclusion": False, "elements": turbine_housing()},
    )
    wjson(
        ASSETS / "models" / "block" / "steam_redliner" / "rotor_base.json",
        {"textures": {**base_turbine_tex, "blade": base_turbine_tex["plate"]}, "ambientocclusion": False, "elements": turbine_rotor()},
    )
    wjson(
        ASSETS / "models" / "block" / "steam_redliner" / "structure.json",
        {"textures": {"particle": base_turbine_tex["particle"]}},
    )

    item_display = {
        "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.3, 0.3, 0.3]},
        "ground": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.15, 0.15, 0.15]},
        "fixed": {"rotation": [90, 0, 0], "translation": [0, 0, 0], "scale": [0.3, 0.3, 0.3]},
        "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.2, 0.2, 0.2]},
        "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, 0, 0], "scale": [0.2, 0.2, 0.2]},
        "firstperson_lefthand": {"rotation": [0, 225, 0], "translation": [0, 0, 0], "scale": [0.2, 0.2, 0.2]},
    }
    wjson(
        ASSETS / "models" / "item" / "steam_redliner.json",
        {
            "textures": {**base_turbine_tex, "blade": "create_redline:block/allthemodium_plate"},
            "ambientocclusion": False,
            "display": item_display,
            "elements": turbine_housing() + turbine_rotor(),
        },
    )
    wjson(ASSETS / "items" / "steam_redliner.json", item_pointer("create_redline:item/steam_redliner"))

    wjson(
        ASSETS / "blockstates" / "steam_redliner.json",
        {
            "variants": {
                "facing=up": {"model": "create_redline:block/steam_redliner/housing"},
                "facing=down": {"model": "create_redline:block/steam_redliner/housing", "x": 180},
                "facing=north": {"model": "create_redline:block/steam_redliner/housing", "x": 90},
                "facing=south": {"model": "create_redline:block/steam_redliner/housing", "x": 90, "y": 180},
                "facing=east": {"model": "create_redline:block/steam_redliner/housing", "x": 90, "y": 90},
                "facing=west": {"model": "create_redline:block/steam_redliner/housing", "x": 90, "y": 270},
            }
        },
    )
    wjson(
        ASSETS / "blockstates" / "steam_redliner_structure.json",
        {"variants": {"": {"model": "create_redline:block/steam_redliner/structure"}}},
    )

    # Horizon block definitions for Steam Redliner
    wjson(
        DATA / "horizon" / "block" / "steam_redliner.json",
        {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 4.0,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:copper_block",
                "requires_tool": True,
                "occludes": False,
            },
            "state_properties": {
                "facing": {"type": "enum", "values": ["up", "north", "south", "east", "west"]},
                "rotor": {"type": "enum", "values": ["base", "allthemodium", "vibranium", "unobtainium"]},
                "running": {"type": "boolean"},
            },
            "default_state": {"facing": "north", "rotor": "base", "running": "false"},
        },
    )
    wjson(
        DATA / "horizon" / "block" / "steam_redliner_structure.json",
        {
            "template": "minecraft:glass",
            "item": False,
            "properties": {
                "hardness": 4.0,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:copper_block",
                "requires_tool": False,
                "occludes": False,
                "render_shape": "INVISIBLE",
            },
            "state_properties": {
                "facing": {"type": "enum", "values": ["up", "down", "north", "south", "east", "west"]},
            },
            "default_state": {"facing": "north"},
        },
    )

    lang = {
        "itemGroup.create_redline.main": "Create: Redline",
        "block.create_redline.steam_redliner": "Steam Redliner",
        "block.create_redline.steam_redliner_structure": "Steam Redliner Structure",
        "create_redline.turbine.one_per_boiler": "Only one Steam Redliner may attach to a boiler.",
    }
    creative_items = ["create_redline:steam_redliner"]

    glow_light_map = {"0": 0, "1": 3, "2": 5, "3": 8, "4": 10, "5": 13, "6": 15}
    plate_tag_all = []

    for tier, info in TIERS.items():
        hi, mid, lo, dark = info["hi"], info["mid"], info["lo"], info["dark"]
        label = info["label"]

        make_metal_plate(tex_dir / "block" / f"{tier}_plate.png", hi, mid, lo, dark)
        make_shaft_side(tex_dir / "block" / f"{tier}_shaft_side.png", hi, mid, lo, dark)
        make_shaft_end(tex_dir / "block" / f"{tier}_shaft_end.png", hi, mid, lo, dark)
        make_cog_face(tex_dir / "block" / f"{tier}_cog.png", hi, mid, lo, dark)
        make_gearbox(tex_dir / "block" / f"{tier}_gearbox_open.png", hi, mid, lo, dark, with_hole=True)
        make_gearbox(tex_dir / "block" / f"{tier}_gearbox_closed.png", hi, mid, lo, dark, with_hole=False)
        make_sheet_item(tex_dir / "item" / f"{tier}_sheet.png", hi, mid, lo, dark)

        t_plate = add_sprite(f"block/{tier}_plate")
        t_shaft_side = add_sprite(f"block/{tier}_shaft_side")
        t_shaft_end = add_sprite(f"block/{tier}_shaft_end")
        t_cog = add_sprite(f"block/{tier}_cog")
        t_gb_open = add_sprite(f"block/{tier}_gearbox_open")
        t_gb_closed = add_sprite(f"block/{tier}_gearbox_closed")
        t_sheet = add_sprite(f"item/{tier}_sheet")

        # Tiered rotor model
        wjson(
            ASSETS / "models" / "block" / "steam_redliner" / f"rotor_{tier}.json",
            {"textures": {**base_turbine_tex, "blade": t_plate}, "ambientocclusion": False, "elements": turbine_rotor()},
        )

        # Sheet item
        wjson(DATA / "horizon" / "item" / f"{tier}_sheet.json", {"template": "minecraft:iron_ingot", "max_stack_size": 64})
        wjson(ASSETS / "models" / "item" / f"{tier}_sheet.json", {"parent": "minecraft:item/generated", "textures": {"layer0": t_sheet}})
        wjson(ASSETS / "items" / f"{tier}_sheet.json", item_pointer(f"create_redline:item/{tier}_sheet"))
        lang[f"item.create_redline.{tier}_sheet"] = f"{label} Sheet"
        creative_items.append(f"create_redline:{tier}_sheet")

        # C:plates tags
        sheet_id = f"create_redline:{tier}_sheet"
        plate_tag_all.append(sheet_id)
        wjson(C_DATA / "tags" / "item" / "plates" / f"{tier}.json", {"replace": False, "values": [sheet_id]})

        # 4 transmission blocks per tier
        parts = [
            ("shaft", f"{label} Shaft", shaft_model(t_shaft_side, t_shaft_end)),
            ("cogwheel", f"{label} Cogwheel", cog_model(t_cog, t_shaft_side, t_shaft_end, large=False)),
            ("large_cogwheel", f"{label} Large Cogwheel", cog_model(t_cog, t_shaft_side, t_shaft_end, large=True)),
            ("gearbox", f"{label} Gearbox", gearbox_model(t_gb_open, t_gb_closed)),
        ]
        for part_id, part_label, model_json in parts:
            full_id = f"{tier}_{part_id}"
            lang[f"block.create_redline.{full_id}"] = part_label
            creative_items.append(f"create_redline:{full_id}")
            model_ref = f"create_redline:block/{full_id}"
            wjson(ASSETS / "models" / "block" / f"{full_id}.json", model_json)
            wjson(ASSETS / "models" / "item" / f"{full_id}.json", {"parent": model_ref})
            wjson(ASSETS / "items" / f"{full_id}.json", item_pointer(f"create_redline:item/{full_id}"))
            wjson(ASSETS / "blockstates" / f"{full_id}.json", axis_blockstate(model_ref))

            # Horizon block definition with axis + glow (0..=6) emitting real block light
            wjson(
                DATA / "horizon" / "block" / f"{full_id}.json",
                {
                    "template": "minecraft:iron_block",
                    "item": True,
                    "properties": {
                        "hardness": 3.0,
                        "explosion_resistance": 6.0,
                        "sounds": "minecraft:netherite_block",
                        "requires_tool": True,
                        "occludes": False,
                        "map_color": info["map_color"],
                    },
                    "state_properties": {
                        "axis": {"type": "enum", "values": ["x", "y", "z"]},
                        "glow": {"type": "enum", "values": ["0", "1", "2", "3", "4", "5", "6"]},
                    },
                    "default_state": {"axis": "y", "glow": "0"},
                    "state_light": {
                        "properties": ["glow"],
                        "values": glow_light_map,
                    },
                },
            )

            # Loot table dropping self (matching Horizon 26.4.1 / createpropulsion format)
            wjson(
                DATA / "loot_table" / "blocks" / f"{full_id}.json",
                {
                    "type": "minecraft:block",
                    "pools": [
                        {
                            "rolls": 1,
                            "entries": [{"type": "minecraft:item", "name": f"create_redline:{full_id}"}],
                            "condition": {"type": "minecraft:survives_explosion"},
                        }
                    ],
                },
            )

    # Steam Redliner loot table
    wjson(
        DATA / "loot_table" / "blocks" / "steam_redliner.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [{"type": "minecraft:item", "name": "create_redline:steam_redliner"}],
                    "condition": {"type": "minecraft:survives_explosion"},
                }
            ],
        },
    )

    # mineable/pickaxe tag so requires_tool: true drops properly with any pickaxe
    mineable_blocks = [
        f"create_redline:{t}_{p}"
        for t in TIERS
        for p in ("shaft", "cogwheel", "large_cogwheel", "gearbox")
    ] + ["create_redline:steam_redliner"]
    wjson(
        MOD / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": mineable_blocks},
    )

    # Combined c:plates tag
    wjson(C_DATA / "tags" / "item" / "plates.json", {"replace": False, "values": plate_tag_all})

    # Clean-room crafting recipes using vanilla/self-contained fallback-safe ingredients
    # (avoids hard failure in standalone atm10a-test where allthemodium/create aren't installed;
    # in atm10a-live, c:ingots/* and allthemodium:* are present via tags/recipes).
    tier_base_ingot = {
        "allthemodium": "minecraft:gold_ingot",
        "vibranium": "minecraft:emerald",
        "unobtainium": "minecraft:netherite_ingot",
    }
    prev_tier = {
        "allthemodium": None,
        "vibranium": "allthemodium",
        "unobtainium": "vibranium",
    }
    for tier, prev in prev_tier.items():
        ingot = tier_base_ingot[tier]
        sheet = f"create_redline:{tier}_sheet"
        shaft = f"create_redline:{tier}_shaft"
        cog = f"create_redline:{tier}_cogwheel"
        lcog = f"create_redline:{tier}_large_cogwheel"
        gb = f"create_redline:{tier}_gearbox"

        wjson(
            DATA / "recipe" / f"{tier}_sheet.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [ingot, "minecraft:iron_ingot"],
                "result": {"id": sheet, "count": 2},
            },
        )
        shaft_base = "minecraft:iron_ingot" if prev is None else f"create_redline:{prev}_shaft"
        wjson(
            DATA / "recipe" / f"{tier}_shaft.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "pattern": ["S", "B", "S"],
                "key": {"S": sheet, "B": shaft_base},
                "result": {"id": shaft, "count": 2},
            },
        )
        cog_base = "minecraft:oak_planks" if prev is None else f"create_redline:{prev}_cogwheel"
        wjson(
            DATA / "recipe" / f"{tier}_cogwheel.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [cog_base, shaft, sheet],
                "result": {"id": cog, "count": 1},
            },
        )
        lcog_base = "minecraft:oak_planks" if prev is None else f"create_redline:{prev}_large_cogwheel"
        wjson(
            DATA / "recipe" / f"{tier}_large_cogwheel.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [lcog_base, shaft, sheet, sheet],
                "result": {"id": lcog, "count": 1},
            },
        )
        gb_base = "minecraft:iron_block" if prev is None else f"create_redline:{prev}_gearbox"
        wjson(
            DATA / "recipe" / f"{tier}_gearbox.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "pattern": [" S ", "SGS", " S "],
                "key": {"S": shaft, "G": gb_base},
                "result": {"id": gb, "count": 1},
            },
        )
        wjson(
            DATA / "recipe" / f"steam_redliner_{tier}.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "pattern": ["CCC", "CLC", "CCC"],
                "key": {"C": "minecraft:copper_block", "L": lcog},
                "result": {"id": "create_redline:steam_redliner", "count": 1},
            },
        )

    # Creative tab, lang, atlas
    wjson(
        DATA / "horizon" / "creative_tab" / "main.json",
        {
            "title": "itemGroup.create_redline.main",
            "icon": "create_redline:unobtainium_cogwheel",
            "items": creative_items,
        },
    )
    wjson(ASSETS / "lang" / "en_us.json", lang)
    wjson(MC_ATLAS / "blocks.json", {"sources": atlas_sources})
    print(f"OK: generated Create: Redline assets/data ({len(creative_items)} creative items, {len(atlas_sources)} sprites)")


if __name__ == "__main__":
    main()
