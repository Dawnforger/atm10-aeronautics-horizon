#!/usr/bin/env python3
"""100% Clean-room original asset generator for refurbished_furniture.

NEVER opens, reads, traces, or copies any upstream JAR file!
Uses only scaffold/cleanroom_art.py and our own declared Horizon block/item IDs.
Produces compact, shared-material 16x16 pixel art textures (~72 block sprites
+ 23 item icons) and recognizable vanilla-format 3D furniture element models.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
sys.path.insert(0, str(ROOT / "scaffold"))
import cleanroom_art as ca  # noqa: E402

NS = "refurbished_furniture"
PORT_DIR = ROOT / "ports" / NS
MOD_DIR = PORT_DIR / "mod"
ASSETS = MOD_DIR / "assets" / NS

WOODS = [
    "oak", "spruce", "birch", "jungle", "acacia",
    "dark_oak", "mangrove", "cherry", "crimson", "warped",
]
COLORS = [
    "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
]
STONES = ["stone", "granite", "diorite", "andesite", "deepslate"]
HEDGES = [
    "oak", "spruce", "birch", "jungle", "acacia",
    "dark_oak", "mangrove", "cherry", "azalea",
]

EXTRA_PALETTE = {
    "granite": (152, 108, 92),
    "diorite": (208, 206, 206),
    "andesite": (136, 138, 138),
    "deepslate": (76, 78, 86),
    "stone": (132, 132, 132),
    "azalea": (98, 144, 62),
    "light": (228, 230, 232),
    "dark": (62, 64, 72),
}


def rgb_for(name: str) -> tuple[int, int, int]:
    if name in EXTRA_PALETTE:
        return EXTRA_PALETTE[name]
    if name in ca.COLOR_PALETTE:
        return ca.COLOR_PALETTE[name]
    return ca.pick_base_color(NS, name)


def _panel(base: tuple[int, int, int], trim: tuple[int, int, int], accent: tuple[int, int, int] | None = None, handle: bool = False) -> Image.Image:
    im = Image.new("RGBA", (16, 16), (*base, 255))
    d = ImageDraw.Draw(im)
    # Outer bevel
    d.rectangle([0, 0, 15, 15], outline=(*trim, 255))
    d.line([1, 1, 14, 1], fill=ca._tint(base, 1.15))
    d.line([1, 1, 1, 14], fill=ca._tint(base, 1.12))
    d.line([1, 14, 14, 14], fill=ca._tint(base, 0.82))
    d.line([14, 1, 14, 14], fill=ca._tint(base, 0.82))
    # Subtle grain/speckle
    for y in range(2, 14):
        for x in range(2, 14):
            n = ca._noise(b"rf-panel", x, y)
            if n > 0.72:
                im.putpixel((x, y), ca._tint(base, 1.05))
            elif n < 0.22:
                im.putpixel((x, y), ca._tint(base, 0.94))
    if accent is not None:
        d.rectangle([3, 3, 12, 12], outline=(*accent, 255))
    if handle:
        d.rectangle([10, 6, 11, 9], fill=(212, 218, 224, 255))
        d.rectangle([10, 9, 11, 9], fill=(120, 126, 134, 255))
    return im


def _stove_top(base: tuple[int, int, int]) -> Image.Image:
    im = _panel(base, ca._tint(base, 0.65)[:3])
    d = ImageDraw.Draw(im)
    for cx, cy in [(4, 4), (11, 4), (4, 11), (11, 11)]:
        d.rectangle([cx - 2, cy - 2, cx + 2, cy + 2], fill=(38, 40, 44, 255))
        d.rectangle([cx - 1, cy - 1, cx + 1, cy + 1], fill=(74, 76, 82, 255))
        im.putpixel((cx, cy), (218, 92, 46, 255))
    return im


def _generator_front(base: tuple[int, int, int]) -> Image.Image:
    im = _panel(base, ca._tint(base, 0.62)[:3])
    d = ImageDraw.Draw(im)
    # Louvers
    for y in (5, 7, 9, 11):
        d.line([3, y, 12, y], fill=(42, 44, 48, 255))
    # Indicator lights
    d.rectangle([3, 2, 4, 3], fill=(72, 220, 108, 255))
    d.rectangle([6, 2, 7, 3], fill=(238, 198, 56, 255))
    return im


def _screen(bg: tuple[int, int, int], fg: tuple[int, int, int], glow: bool) -> Image.Image:
    im = Image.new("RGBA", (16, 16), (44, 46, 52, 255))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 15, 15], outline=(28, 30, 34, 255))
    d.rectangle([2, 2, 13, 12], fill=(*bg, 255))
    if glow:
        d.line([3, 4, 11, 4], fill=(*fg, 255))
        d.line([3, 6, 9, 6], fill=ca._tint(fg, 0.85))
        d.line([3, 8, 12, 8], fill=ca._tint(fg, 0.72))
        d.rectangle([10, 10, 12, 11], fill=(242, 246, 250, 255))
    # Power LED
    led = (72, 228, 112, 255) if glow else (164, 52, 48, 255)
    d.rectangle([12, 14, 13, 14], fill=led)
    return im


def _workbench_top() -> Image.Image:
    im = ca._block_planks(ca._hash_bytes("rf:wb_top"), (174, 132, 84))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 15, 15], outline=(92, 62, 34, 255))
    # Blueprint / grid lines
    d.rectangle([3, 3, 12, 11], fill=(216, 224, 232, 255), outline=(92, 124, 168, 255))
    d.line([5, 6, 10, 6], fill=(92, 124, 168, 255))
    d.line([5, 9, 9, 9], fill=(92, 124, 168, 255))
    # Small hammer/tool
    d.line([11, 12, 13, 14], fill=(138, 144, 152, 255))
    return im


def _trampoline_mat() -> Image.Image:
    im = Image.new("RGBA", (16, 16), (34, 36, 42, 255))
    d = ImageDraw.Draw(im)
    for i in range(2, 14, 2):
        d.line([i, 1, i, 14], fill=(48, 52, 60, 255))
        d.line([1, i, 14, i], fill=(48, 52, 60, 255))
    d.rectangle([0, 0, 15, 15], outline=(24, 26, 30, 255))
    # White center ring
    d.rectangle([6, 6, 9, 9], outline=(228, 230, 234, 255))
    return im


def _glass_jar() -> Image.Image:
    im = ca._block_glass(ca._hash_bytes("rf:jar"), (198, 232, 244))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 15, 15], outline=(162, 204, 222, 220))
    return im


def _countertop(base: tuple[int, int, int]) -> Image.Image:
    im = Image.new("RGBA", (16, 16), (*base, 255))
    for y in range(16):
        for x in range(16):
            n = ca._noise(b"rf-quartz", x, y)
            if n > 0.80:
                im.putpixel((x, y), ca._tint(base, 0.86))
            elif n < 0.16:
                im.putpixel((x, y), ca._tint(base, 1.07))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 15, 15], outline=ca._tint(base, 0.78))
    return im


def _door_mat() -> Image.Image:
    im = ca._block_wool(ca._hash_bytes("rf:doormat"), (156, 114, 72))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 15, 15], outline=(92, 62, 38, 255))
    d.rectangle([2, 2, 13, 13], outline=(196, 156, 104, 255))
    return im


def _glow_shade(base: tuple[int, int, int]) -> Image.Image:
    im = Image.new("RGBA", (16, 16), (*base, 255))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 15, 15], outline=ca._tint(base, 0.78))
    d.rectangle([3, 3, 12, 12], fill=(255, 246, 206, 255))
    return im


def _post_box_front() -> Image.Image:
    im = _panel((56, 78, 156), (32, 46, 98), accent=(232, 196, 84))
    d = ImageDraw.Draw(im)
    d.rectangle([3, 4, 12, 6], fill=(22, 26, 36, 255))  # mail slot
    d.rectangle([4, 9, 11, 12], fill=(238, 232, 212, 255))  # badge
    return im


def _recycle_bin() -> Image.Image:
    im = _panel((62, 128, 72), (36, 78, 44))
    d = ImageDraw.Draw(im)
    d.rectangle([5, 5, 10, 10], outline=(232, 244, 232, 255))
    return im


def _doorbell() -> Image.Image:
    im = _panel((196, 200, 206), (112, 116, 124))
    d = ImageDraw.Draw(im)
    d.rectangle([6, 6, 9, 9], fill=(238, 198, 56, 255))
    return im


def _frying_pan() -> Image.Image:
    im = Image.new("RGBA", (16, 16), (48, 50, 56, 255))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 15, 15], outline=(28, 30, 34, 255))
    d.rectangle([3, 3, 12, 12], fill=(64, 66, 74, 255))
    return im


def _plate() -> Image.Image:
    im = Image.new("RGBA", (16, 16), (238, 240, 242, 255))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 15, 15], outline=(196, 200, 206, 255))
    d.rectangle([3, 3, 12, 12], outline=(172, 192, 216, 255))
    return im


def _crate_slats() -> Image.Image:
    im = ca._block_planks(ca._hash_bytes("rf:crate"), (166, 126, 76))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 15, 15], outline=(86, 58, 30, 255))
    d.line([0, 0, 15, 15], fill=(98, 68, 36, 255))
    d.line([15, 0, 0, 15], fill=(98, 68, 36, 255))
    return im


def generate_shared_block_textures() -> int:
    tdir = ASSETS / "textures" / "block"
    tdir.mkdir(parents=True, exist_ok=True)
    count = 0

    def emit(name: str, im: Image.Image) -> None:
        nonlocal count
        ca.save_png(im, tdir / f"{name}.png")
        count += 1

    for w in WOODS:
        emit(f"wood_{w}", ca._block_planks(ca._hash_bytes(f"rf:wood:{w}"), rgb_for(w)))
    for h in HEDGES:
        emit(f"hedge_{h}", ca._block_leaves(ca._hash_bytes(f"rf:hedge:{h}"), rgb_for(h)))
    for s in STONES:
        emit(f"stone_{s}", ca._block_stone(ca._hash_bytes(f"rf:stone:{s}"), rgb_for(s)))
    for c in COLORS:
        emit(f"fabric_{c}", ca._block_wool(ca._hash_bytes(f"rf:fabric:{c}"), rgb_for(c)))

    emit("ceramic_white", _countertop((238, 240, 242)))
    emit("metal_light", _panel((216, 220, 224), (146, 150, 156)))
    emit("metal_dark", _panel((66, 68, 76), (36, 38, 44)))
    emit("metal_chrome", _panel((196, 204, 212), (124, 132, 140)))
    emit("appliance_front_light", _panel((228, 232, 236), (156, 160, 166), handle=True))
    emit("appliance_front_dark", _panel((58, 60, 68), (32, 34, 40), handle=True))
    emit("stove_top_light", _stove_top((224, 226, 230)))
    emit("stove_top_dark", _stove_top((62, 64, 72)))
    emit("generator_front_light", _generator_front((212, 216, 220)))
    emit("generator_front_dark", _generator_front((72, 74, 82)))
    emit("countertop_light", _countertop((232, 230, 224)))
    emit("countertop_dark", _countertop((84, 86, 94)))
    emit("screen_tv", _screen((28, 62, 118), (112, 204, 238), True))
    emit("screen_computer", _screen((24, 84, 78), (118, 238, 178), True))
    emit("screen_off", _screen((28, 32, 38), (48, 52, 58), False))
    emit("workbench_top", _workbench_top())
    emit("trampoline_mat", _trampoline_mat())
    emit("glass_jar", _glass_jar())
    emit("door_mat_weave", _door_mat())
    emit("lamp_shade_glow", _glow_shade((246, 224, 152)))
    emit("post_box_front", _post_box_front())
    emit("recycle_bin_side", _recycle_bin())
    emit("doorbell_front", _doorbell())
    emit("frying_pan_surface", _frying_pan())
    emit("plate_ceramic", _plate())
    emit("crate_slats", _crate_slats())
    return count


def el(x1: float, y1: float, z1: float, x2: float, y2: float, z2: float, faces: dict[str, str] | str) -> dict:
    if isinstance(faces, str):
        fdict = {d: {"texture": faces} for d in ("north", "south", "east", "west", "up", "down")}
    else:
        fdict = {d: {"texture": t} for d, t in faces.items()}
    return {"from": [x1, y1, z1], "to": [x2, y2, z2], "faces": fdict}


def make_model(parent: str | None, textures: dict[str, str], elements: list[dict] | None = None) -> dict:
    m: dict = {"textures": textures}
    if parent:
        m["parent"] = parent
    if elements is not None:
        m["elements"] = elements
    return m


def _cube_all_faces(tex: str) -> dict[str, str]:
    return {d: tex for d in ("north", "south", "east", "west", "up", "down")}


def build_furniture_model(kind: str, primary: str, finish: str | None = None) -> dict:
    """Build recognizable vanilla-format element model referencing shared clean-room textures."""
    p = f"{NS}:block/{primary}"
    chrome = f"{NS}:block/metal_chrome"
    ceramic = f"{NS}:block/ceramic_white"
    ct_top = f"{NS}:block/countertop_light"
    dark_m = f"{NS}:block/metal_dark"
    light_m = f"{NS}:block/metal_light"

    if kind == "chair":
        return make_model("minecraft:block/block", {"main": p, "particle": p}, [
            el(2, 0, 2, 4, 8, 4, "#main"),
            el(12, 0, 2, 14, 8, 4, "#main"),
            el(2, 0, 12, 4, 8, 14, "#main"),
            el(12, 0, 12, 14, 8, 14, "#main"),
            el(2, 8, 2, 14, 10, 14, "#main"),
            el(2, 10, 12, 14, 16, 14, "#main"),
        ])
    if kind == "stool":
        return make_model("minecraft:block/block", {"main": p, "leg": dark_m, "particle": p}, [
            el(4, 0, 4, 6, 7, 6, "#leg"),
            el(10, 0, 4, 12, 7, 6, "#leg"),
            el(4, 0, 10, 6, 7, 12, "#leg"),
            el(10, 0, 10, 12, 7, 12, "#leg"),
            el(3, 7, 3, 13, 10, 13, "#main"),
        ])
    if kind == "sofa":
        return make_model("minecraft:block/block", {"main": p, "leg": dark_m, "particle": p}, [
            el(0, 0, 0, 16, 3, 16, "#leg"),
            el(0, 3, 2, 16, 8, 16, "#main"),
            el(0, 8, 11, 16, 16, 16, "#main"),
            el(0, 8, 2, 2, 12, 11, "#main"),
            el(14, 8, 2, 16, 12, 11, "#main"),
        ])
    if kind == "table":
        return make_model("minecraft:block/block", {"main": p, "particle": p}, [
            el(1, 0, 1, 3, 14, 3, "#main"),
            el(13, 0, 1, 15, 14, 3, "#main"),
            el(1, 0, 13, 3, 14, 15, "#main"),
            el(13, 0, 13, 15, 14, 15, "#main"),
            el(0, 14, 0, 16, 16, 16, "#main"),
        ])
    if kind == "desk":
        return make_model("minecraft:block/block", {"main": p, "handle": chrome, "particle": p}, [
            el(1, 0, 1, 3, 14, 15, "#main"),
            el(11, 0, 1, 15, 14, 15, "#main"),
            el(12, 9, 0.5, 14, 11, 1, "#handle"),
            el(0, 14, 0, 16, 16, 16, "#main"),
        ])
    if kind in ("drawer", "kitchen_drawer", "kitchen_cabinetry", "storage_cabinet", "kitchen_storage_cabinet"):
        top = ct_top if "kitchen" in kind else p
        front = f"{NS}:block/appliance_front_light" if primary.startswith("metal_") else p
        return make_model("minecraft:block/block", {"main": p, "top": top, "front": front, "handle": chrome, "particle": p}, [
            el(0, 0, 1, 16, 14, 16, {"north": "#front", "south": "#main", "east": "#main", "west": "#main", "up": "#top", "down": "#main"}),
            el(0, 14, 0, 16, 16, 16, "#top"),
            el(6, 9, 0.5, 10, 11, 1, "#handle"),
        ])
    if kind == "crate":
        return make_model("minecraft:block/cube_all", {"all": f"{NS}:block/crate_slats", "particle": p})
    if kind == "kitchen_sink":
        return make_model("minecraft:block/block", {"main": p, "top": ct_top, "bowl": ceramic, "faucet": chrome, "particle": p}, [
            el(0, 0, 1, 16, 14, 16, "#main"),
            el(0, 14, 0, 16, 16, 4, "#top"),
            el(0, 14, 12, 16, 16, 16, "#top"),
            el(0, 14, 4, 3, 16, 12, "#top"),
            el(13, 14, 4, 16, 16, 12, "#top"),
            el(3, 12, 4, 13, 14, 12, "#bowl"),
            el(7, 16, 13, 9, 20, 15, "#faucet"),
            el(7, 19, 10, 9, 20, 13, "#faucet"),
        ])
    if kind == "basin":
        return make_model("minecraft:block/block", {"main": p, "bowl": ceramic, "faucet": chrome, "particle": p}, [
            el(5, 0, 5, 11, 10, 11, "#main"),
            el(2, 10, 2, 14, 15, 14, {"north": "#main", "south": "#main", "east": "#main", "west": "#main", "up": "#bowl", "down": "#main"}),
            el(7, 15, 11, 9, 18, 13, "#faucet"),
            el(7, 17, 9, 9, 18, 11, "#faucet"),
        ])
    if kind == "bath":
        return make_model("minecraft:block/block", {"main": p, "bowl": ceramic, "faucet": chrome, "particle": p}, [
            el(0, 0, 0, 16, 3, 16, "#main"),
            el(0, 3, 0, 16, 12, 2, "#main"),
            el(0, 3, 14, 16, 12, 16, "#main"),
            el(0, 3, 2, 2, 12, 14, "#main"),
            el(14, 3, 2, 16, 12, 14, "#main"),
            el(2, 3, 2, 14, 4, 14, "#bowl"),
            el(7, 12, 13, 9, 16, 15, "#faucet"),
        ])
    if kind == "toilet":
        return make_model("minecraft:block/block", {"main": p, "bowl": ceramic, "handle": chrome, "particle": p}, [
            el(3, 0, 4, 13, 6, 13, "#main"),
            el(2, 6, 2, 14, 9, 12, {"north": "#main", "south": "#main", "east": "#main", "west": "#main", "up": "#bowl", "down": "#main"}),
            el(3, 9, 11, 13, 16, 16, "#main"),
            el(13, 13, 13, 14.5, 14, 14, "#handle"),
        ])
    if kind == "hedge":
        return make_model("minecraft:block/block", {"all": p, "particle": p}, [
            el(1, 0, 1, 15, 15, 15, "#all"),
        ])
    if kind == "lattice_fence":
        return make_model("minecraft:block/block", {"main": p, "particle": p}, [
            el(6, 0, 6, 10, 16, 10, "#main"),
            el(0, 4, 7, 16, 6, 9, "#main"),
            el(0, 11, 7, 16, 13, 9, "#main"),
        ])
    if kind == "lattice_fence_gate":
        return make_model("minecraft:block/block", {"main": p, "particle": p}, [
            el(0, 4, 6, 2, 15, 10, "#main"),
            el(14, 4, 6, 16, 15, 10, "#main"),
            el(2, 5, 7, 14, 7, 9, "#main"),
            el(2, 11, 7, 14, 13, 9, "#main"),
            el(6, 7, 7, 10, 11, 9, "#main"),
        ])
    if kind == "dark_ceiling_fan" or kind == "light_ceiling_fan":
        hub = dark_m if kind.startswith("dark") else light_m
        return make_model("minecraft:block/block", {"blade": p, "hub": hub, "particle": p}, [
            el(6, 11, 6, 10, 16, 10, "#hub"),
            el(0, 12, 6, 16, 13, 10, "#blade"),
            el(6, 12, 0, 10, 13, 16, "#blade"),
        ])
    if kind == "ceiling_light":
        body = dark_m if finish == "dark" else light_m
        return make_model("minecraft:block/block", {"body": body, "glow": f"{NS}:block/lamp_shade_glow", "particle": body}, [
            el(4, 14, 4, 12, 16, 12, "#body"),
            el(5, 12, 5, 11, 14, 11, "#glow"),
        ])
    if kind == "lamp":
        return make_model("minecraft:block/block", {"shade": p, "stem": dark_m, "glow": f"{NS}:block/lamp_shade_glow", "particle": p}, [
            el(5, 0, 5, 11, 2, 11, "#stem"),
            el(7, 2, 7, 9, 9, 9, "#stem"),
            el(3, 9, 3, 13, 15, 13, {"north": "#shade", "south": "#shade", "east": "#shade", "west": "#shade", "up": "#shade", "down": "#glow"}),
        ])
    if kind == "cutting_board":
        return make_model("minecraft:block/block", {"main": p, "particle": p}, [
            el(2, 0, 3, 14, 1.5, 13, "#main"),
            el(14, 0, 6, 16, 1.5, 10, "#main"),
        ])
    if kind == "storage_jar":
        return make_model("minecraft:block/block", {"jar": f"{NS}:block/glass_jar", "lid": p, "particle": p}, [
            el(4, 0, 4, 12, 10, 12, "#jar"),
            el(5, 10, 5, 11, 12, 11, "#lid"),
        ])
    if kind == "mail_box":
        return make_model("minecraft:block/block", {"main": p, "post": dark_m, "flag": f"{NS}:block/fabric_red", "particle": p}, [
            el(7, 0, 7, 9, 10, 9, "#post"),
            el(4, 10, 3, 12, 15, 13, "#main"),
            el(12, 11, 6, 13, 16, 8, "#flag"),
        ])
    if kind == "cooler":
        return make_model("minecraft:block/block", {"main": p, "lid": light_m, "particle": p}, [
            el(1, 0, 3, 15, 9, 13, "#main"),
            el(1, 9, 3, 15, 11, 13, "#lid"),
        ])
    if kind == "grill":
        return make_model("minecraft:block/block", {"main": p, "metal": dark_m, "particle": p}, [
            el(3, 0, 3, 5, 9, 5, "#metal"),
            el(11, 0, 3, 13, 9, 5, "#metal"),
            el(3, 0, 11, 5, 9, 13, "#metal"),
            el(11, 0, 11, 13, 9, 13, "#metal"),
            el(2, 9, 2, 14, 13, 14, "#main"),
            el(2, 13, 2, 14, 15, 14, "#metal"),
        ])
    if kind == "trampoline":
        return make_model("minecraft:block/block", {"main": p, "mat": f"{NS}:block/trampoline_mat", "leg": dark_m, "particle": p}, [
            el(1, 0, 1, 3, 6, 3, "#leg"),
            el(13, 0, 1, 15, 6, 3, "#leg"),
            el(1, 0, 13, 3, 6, 15, "#leg"),
            el(13, 0, 13, 15, 6, 15, "#leg"),
            el(0, 6, 0, 16, 8, 16, {"north": "#main", "south": "#main", "east": "#main", "west": "#main", "up": "#mat", "down": "#main"}),
        ])
    if kind == "stepping_stones":
        return make_model("minecraft:block/block", {"main": p, "particle": p}, [
            el(2, 0, 2, 7, 1.5, 7, "#main"),
            el(9, 0, 4, 14, 1.5, 10, "#main"),
            el(3, 0, 10, 9, 1.5, 14, "#main"),
        ])
    if kind in ("fridge", "freezer"):
        front = f"{NS}:block/appliance_front_{finish or 'light'}"
        body = dark_m if finish == "dark" else light_m
        return make_model("minecraft:block/block", {"body": body, "front": front, "particle": body}, [
            el(1, 0, 1, 15, 16, 15, {"north": "#front", "south": "#body", "east": "#body", "west": "#body", "up": "#body", "down": "#body"}),
        ])
    if kind == "stove":
        top = f"{NS}:block/stove_top_{finish or 'light'}"
        front = f"{NS}:block/appliance_front_{finish or 'light'}"
        body = dark_m if finish == "dark" else light_m
        return make_model("minecraft:block/block", {"body": body, "front": front, "top": top, "particle": body}, [
            el(0, 0, 0, 16, 16, 16, {"north": "#front", "south": "#body", "east": "#body", "west": "#body", "up": "#top", "down": "#body"}),
        ])
    if kind == "electricity_generator":
        front = f"{NS}:block/generator_front_{finish or 'light'}"
        body = dark_m if finish == "dark" else light_m
        return make_model("minecraft:block/block", {"body": body, "front": front, "particle": body}, [
            el(1, 0, 1, 15, 14, 15, {"north": "#front", "south": "#body", "east": "#body", "west": "#body", "up": "#body", "down": "#body"}),
            el(10, 14, 10, 13, 16, 13, "#body"),
        ])
    if kind == "microwave":
        body = dark_m if finish == "dark" else light_m
        return make_model("minecraft:block/block", {"body": body, "scr": f"{NS}:block/screen_off", "particle": body}, [
            el(2, 0, 4, 14, 8, 12, {"north": "#scr", "south": "#body", "east": "#body", "west": "#body", "up": "#body", "down": "#body"}),
        ])
    if kind == "toaster":
        body = dark_m if finish == "dark" else light_m
        return make_model("minecraft:block/block", {"body": body, "slot": dark_m, "particle": body}, [
            el(4, 0, 5, 12, 6, 11, {"north": "#body", "south": "#body", "east": "#body", "west": "#body", "up": "#slot", "down": "#body"}),
        ])
    if kind == "range_hood":
        body = dark_m if finish == "dark" else light_m
        return make_model("minecraft:block/block", {"body": body, "particle": body}, [
            el(0, 6, 2, 16, 10, 16, "#body"),
            el(4, 10, 6, 12, 16, 16, "#body"),
        ])
    if kind == "lightswitch":
        body = dark_m if finish == "dark" else light_m
        return make_model("minecraft:block/block", {"body": body, "btn": chrome, "particle": body}, [
            el(5, 4, 14, 11, 12, 16, "#body"),
            el(7, 6, 13, 9, 10, 14, "#btn"),
        ])
    # Standalone blocks
    if kind == "computer":
        return make_model("minecraft:block/block", {"body": light_m, "scr": f"{NS}:block/screen_computer", "particle": light_m}, [
            el(3, 0, 2, 13, 1.5, 6, "#body"),
            el(5, 1.5, 8, 11, 4, 12, "#body"),
            el(2, 4, 7, 14, 13, 14, {"north": "#scr", "south": "#body", "east": "#body", "west": "#body", "up": "#body", "down": "#body"}),
        ])
    if kind == "television":
        return make_model("minecraft:block/block", {"body": dark_m, "scr": f"{NS}:block/screen_tv", "particle": dark_m}, [
            el(1, 0, 4, 15, 12, 14, {"north": "#scr", "south": "#body", "east": "#body", "west": "#body", "up": "#body", "down": "#body"}),
            el(5, 12, 8, 11, 13, 10, "#body"),
        ])
    if kind == "workbench":
        return make_model("minecraft:block/block", {"top": f"{NS}:block/workbench_top", "side": f"{NS}:block/wood_oak", "particle": f"{NS}:block/wood_oak"}, [
            el(1, 0, 1, 3, 14, 3, "#side"),
            el(13, 0, 1, 15, 14, 3, "#side"),
            el(1, 0, 13, 3, 14, 15, "#side"),
            el(13, 0, 13, 15, 14, 15, "#side"),
            el(0, 14, 0, 16, 16, 16, {"north": "#side", "south": "#side", "east": "#side", "west": "#side", "up": "#top", "down": "#side"}),
        ])
    if kind == "door_mat":
        return make_model("minecraft:block/block", {"main": f"{NS}:block/door_mat_weave", "particle": f"{NS}:block/door_mat_weave"}, [
            el(1, 0, 3, 15, 1, 13, "#main"),
        ])
    if kind == "doorbell":
        return make_model("minecraft:block/block", {"front": f"{NS}:block/doorbell_front", "body": light_m, "particle": light_m}, [
            el(6, 5, 14, 10, 11, 16, {"north": "#front", "south": "#body", "east": "#body", "west": "#body", "up": "#body", "down": "#body"}),
        ])
    if kind == "frying_pan":
        return make_model("minecraft:block/block", {"pan": f"{NS}:block/frying_pan_surface", "particle": f"{NS}:block/frying_pan_surface"}, [
            el(4, 0, 4, 12, 2, 12, "#pan"),
            el(7, 0.5, 0, 9, 1.5, 4, "#pan"),
        ])
    if kind == "plate":
        return make_model("minecraft:block/block", {"main": f"{NS}:block/plate_ceramic", "particle": f"{NS}:block/plate_ceramic"}, [
            el(3, 0, 3, 13, 1, 13, "#main"),
        ])
    if kind == "post_box":
        return make_model("minecraft:block/block", {"front": f"{NS}:block/post_box_front", "body": f"{NS}:block/fabric_blue", "particle": f"{NS}:block/fabric_blue"}, [
            el(3, 0, 3, 13, 16, 13, {"north": "#front", "south": "#body", "east": "#body", "west": "#body", "up": "#body", "down": "#body"}),
        ])
    if kind == "recycle_bin":
        return make_model("minecraft:block/block", {"side": f"{NS}:block/recycle_bin_side", "top": dark_m, "particle": f"{NS}:block/recycle_bin_side"}, [
            el(2, 0, 2, 14, 14, 14, {"north": "#side", "south": "#side", "east": "#side", "west": "#side", "up": "#top", "down": "#top"}),
        ])
    return make_model("minecraft:block/cube_all", {"all": p, "particle": p})


def parse_block_id(bid: str) -> tuple[str, str, str | None]:
    """Return (kind, primary_tex_name, finish)."""
    # Standalone
    if bid in ("computer", "door_mat", "doorbell", "frying_pan", "plate", "post_box", "recycle_bin", "television", "workbench"):
        return bid, "metal_light", None
    for w in sorted(WOODS, key=len, reverse=True):
        if bid.startswith(w + "_"):
            kind = bid[len(w) + 1:]
            if kind == "hedge":
                return kind, f"hedge_{w}", None
            return kind, f"wood_{w}", None
    if bid == "azalea_hedge":
        return "hedge", "hedge_azalea", None
    for c in sorted(COLORS, key=len, reverse=True):
        if bid.startswith(c + "_"):
            kind = bid[len(c) + 1:]
            return kind, f"fabric_{c}", None
    for s in sorted(STONES, key=len, reverse=True):
        if bid.startswith(s + "_"):
            return bid[len(s) + 1:], f"stone_{s}", None
    for f in ("light", "dark"):
        if bid.startswith(f + "_"):
            kind = bid[len(f) + 1:]
            return kind, f"metal_{f}", f
    raise ValueError(f"Unclassified block id: {bid}")


def main() -> None:
    block_dir = MOD_DIR / "data" / NS / "horizon" / "block"
    item_dir = MOD_DIR / "data" / NS / "horizon" / "item"
    block_ids = sorted(p.stem for p in block_dir.glob("*.json"))
    item_ids = sorted(p.stem for p in item_dir.glob("*.json"))

    # Wipe stale asset trees cleanly (replaces old ARR-jar-pointer assets + stale atlas)
    if ASSETS.exists():
        shutil.rmtree(ASSETS)
    stale_atlas = MOD_DIR / "assets" / "minecraft"
    if stale_atlas.exists():
        shutil.rmtree(stale_atlas)

    # 1. Shared compact block textures
    n_blk_tex = generate_shared_block_textures()

    # 2. Item icons (23 standalone items)
    n_itm_tex = 0
    for iid in item_ids:
        im = ca.make_texture(NS, iid)
        ca.save_png(im, ASSETS / "textures" / "item" / f"{iid}.png")
        n_itm_tex += 1
        ca.write_json(ASSETS / "models" / "item" / f"{iid}.json", {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": f"{NS}:item/{iid}"},
        })
        ca.write_json(ASSETS / "items" / f"{iid}.json", {
            "model": {"type": "minecraft:model", "model": f"{NS}:item/{iid}"},
        })

    # 3. Blocks: model, blockstate, item model, items/*.json
    for bid in block_ids:
        bdata = json.loads((block_dir / f"{bid}.json").read_text(encoding="utf-8"))
        kind, primary, finish = parse_block_id(bid)
        model = build_furniture_model(kind, primary, finish)
        ca.write_json(ASSETS / "models" / "block" / f"{bid}.json", model)

        sp = bdata.get("state_properties") or {}
        if "facing" in sp:
            bs = {
                "multipart": [
                    {"when": {"facing": "north"}, "apply": {"model": f"{NS}:block/{bid}"}},
                    {"when": {"facing": "east"}, "apply": {"model": f"{NS}:block/{bid}", "y": 90}},
                    {"when": {"facing": "south"}, "apply": {"model": f"{NS}:block/{bid}", "y": 180}},
                    {"when": {"facing": "west"}, "apply": {"model": f"{NS}:block/{bid}", "y": 270}},
                ]
            }
        else:
            bs = {"variants": {"": {"model": f"{NS}:block/{bid}"}}}
        ca.write_json(ASSETS / "blockstates" / f"{bid}.json", bs)

        if bdata.get("item", True):
            ca.write_json(ASSETS / "models" / "item" / f"{bid}.json", {
                "parent": f"{NS}:block/{bid}",
            })
            ca.write_json(ASSETS / "items" / f"{bid}.json", {
                "model": {"type": "minecraft:model", "model": f"{NS}:item/{bid}"},
            })

    # 4. Lang en_us.json
    lang: dict[str, str] = {"itemGroup.refurbished_furniture": "Refurbished Furniture"}
    for bid in block_ids:
        lang[f"block.{NS}.{bid}"] = ca.title_case_id(bid)
    for iid in item_ids:
        lang[f"item.{NS}.{iid}"] = ca.title_case_id(iid)
    ca.write_json(ASSETS / "lang" / "en_us.json", lang)

    print(
        f"[CLEAN_ROOM_ORIGINAL] {NS}: blocks={len(block_ids)} items={len(item_ids)} "
        f"blk_pngs={n_blk_tex} itm_pngs={n_itm_tex} lang_keys={len(lang)}"
    )


if __name__ == "__main__":
    main()
