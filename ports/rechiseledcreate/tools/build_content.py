#!/usr/bin/env python3
"""Generate 100% clean-room original assets for Rechiseled: Create.

Asset policy: CLEAN_ROOM_ORIGINAL
- NEVER opens, reads, traces, or copies any upstream .jar file.
- Reads declared blocks directly from `mod/data/rechiseledcreate/horizon/block/*.json`.
- Synthesizes 107 unique 16x16 RGBA pixel-art block PNGs (6 rose quartz +
  28 Create/vanilla cut stones + 73 wood windows); slabs, stairs, and
  connecting variants reuse their base block's PNG to conserve atlas headroom.
- `mechanical_chisel` uses clean-room models referencing vanilla textures (0 custom PNGs).
- Emits all 242 blockstates, models, MC 26.4.1 items/*.json, lang/en_us.json,
  and assets/minecraft/atlases/blocks.json (zero [[jar]] refs).
"""
from __future__ import annotations

import json
import re
import shutil
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as ca

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MOD_ID = "rechiseledcreate"

# Authentic Create & vanilla palettes (pure public color names/estimates).
STONE_COLORS: dict[str, tuple[int, int, int]] = {
    "andesite": (136, 138, 136),
    "asurine": (88, 118, 146),
    "calcite": (224, 224, 218),
    "crimsite": (152, 72, 72),
    "deepslate": (78, 78, 84),
    "diorite": (204, 204, 206),
    "dripstone": (138, 114, 92),
    "granite": (156, 108, 92),
    "limestone": (202, 198, 174),
    "ochrum": (196, 162, 102),
    "scorchia": (72, 66, 62),
    "scoria": (118, 92, 74),
    "tuff": (116, 118, 108),
    "veridium": (84, 142, 126),
    "rose_quartz": (226, 118, 154),
}

WOOD_COLORS: dict[str, tuple[int, int, int]] = {
    "acacia": (176, 98, 56),
    "birch": (198, 182, 136),
    "crimson": (138, 54, 82),
    "dark_oak": (76, 52, 32),
    "jungle": (162, 114, 78),
    "mangrove": (124, 62, 52),
    "oak": (166, 132, 84),
    "spruce": (112, 82, 52),
    "warped": (52, 134, 128),
}


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, separators=(",", ":"), ensure_ascii=False) + "\n", encoding="utf-8")


def base_id_for(bid: str) -> str:
    s = re.sub(r"_(connecting|slab|stairs)$", "", bid)
    s = re.sub(r"_(connecting|slab|stairs)$", "", s)
    return s


def make_window_texture(base: str, wood_rgb: tuple[int, int, int], style: str) -> Image.Image:
    """Synthesize a crisp 16x16 RGBA wooden framed window with distinct mullion patterns."""
    img = Image.new("RGBA", (16, 16), (176, 218, 232, 84))
    px = img.load()
    frame_mid = ca._tint(wood_rgb, 0.96)
    frame_hi = ca._tint(wood_rgb, 1.18)
    frame_lo = ca._tint(wood_rgb, 0.64)
    glint = (232, 248, 255, 195)

    def put_frame(x: int, y: int) -> None:
        if x == 0 or y == 0:
            px[x, y] = frame_hi
        elif x == 15 or y == 15:
            px[x, y] = frame_lo
        else:
            px[x, y] = frame_mid

    # Outer 1px wooden border
    for i in range(16):
        put_frame(i, 0)
        put_frame(i, 15)
        put_frame(0, i)
        put_frame(15, i)

    if style == "bars":
        for y in range(1, 15):
            for x in (4, 5, 10, 11):
                px[x, y] = frame_mid if x in (4, 10) else frame_lo
    elif style == "covered":
        for x in range(1, 15):
            px[x, 1] = frame_lo
            px[x, 14] = frame_hi
        for y in range(1, 15):
            px[1, y] = frame_lo
            px[14, y] = frame_hi
        for i in range(2, 14):
            px[i, 7] = frame_mid
            px[i, 8] = frame_lo
    elif style == "diagonal":
        for i in range(1, 15):
            px[i, i] = frame_mid
            px[i, 15 - i] = frame_lo
    elif style == "large":
        for x, y in ((2, 3), (3, 2), (3, 3), (4, 2), (12, 13), (13, 12)):
            px[x, y] = glint
    elif style == "panes":
        for i in range(1, 15):
            px[i, 7] = frame_hi
            px[i, 8] = frame_lo
            px[7, i] = frame_hi
            px[8, i] = frame_lo
    elif style == "rounded":
        for x, y in ((1, 1), (2, 1), (1, 2), (14, 1), (13, 1), (14, 2), (1, 14), (2, 14), (1, 13), (14, 14), (13, 14), (14, 13)):
            px[x, y] = frame_mid
        for x, y in ((4, 3), (5, 3), (4, 4)):
            px[x, y] = glint
    elif style == "slim":
        for y in range(1, 15):
            px[7, y] = frame_mid
            px[8, y] = frame_lo
        for x in range(1, 15):
            px[x, 5] = frame_mid
            px[x, 10] = frame_lo
    elif style == "swirling":
        pts = [
            (3, 3), (4, 3), (5, 4), (6, 5), (7, 6), (8, 7), (9, 8), (10, 9), (11, 10), (12, 11), (12, 12),
            (11, 3), (10, 4), (9, 5), (8, 6), (6, 8), (5, 9), (4, 10), (3, 11),
        ]
        for x, y in pts:
            px[x, y] = frame_mid
    elif style == "tiles":
        for i in range(1, 15):
            px[i, 5] = frame_lo
            px[i, 10] = frame_lo
            px[5, i] = frame_lo
            px[10, i] = frame_lo
    # Glint highlights
    for x, y in ((2, 2), (3, 2)):
        if px[x, y][3] < 200:
            px[x, y] = glint
    return img


def make_stone_texture(base: str) -> Image.Image:
    """Synthesize a crisp 16x16 RGBA Create stone / rose quartz texture."""
    seed = ca._hash_bytes(f"rc:{base}")
    if base.startswith("rose_quartz_"):
        col = STONE_COLORS["rose_quartz"]
        pat = base[len("rose_quartz_"):]
        if pat == "bricks":
            return ca._block_bricks(seed, col)
        if pat == "polished_block":
            return ca._block_metal(seed, col)
        if pat == "chiseled":
            img = ca._block_stone(seed, col)
            px = img.load()
            for i in range(16):
                px[i, 0] = px[i, 15] = px[0, i] = px[15, i] = ca._tint(col, 0.62)
                px[i, 3] = px[i, 12] = px[3, i] = px[12, i] = ca._tint(col, 0.72)
            for y in range(6, 10):
                for x in range(6, 10):
                    px[x, y] = ca._tint(col, 1.28)
            return img
        if pat == "crushed":
            img = ca._block_stone(seed, col)
            px = img.load()
            for y in range(16):
                for x in range(16):
                    if ((x * 3 + y * 5) % 7 == 0) or (ca._noise(seed, x, y) < 0.25):
                        px[x, y] = ca._tint(col, 0.62)
                    elif ca._noise(seed, x, y) > 0.78:
                        px[x, y] = ca._tint(col, 1.28)
            return img
        if pat == "squares":
            img = ca._block_stone(seed, col)
            px = img.load()
            for y in range(16):
                for x in range(16):
                    if x % 8 in (0, 7) or y % 8 in (0, 7):
                        px[x, y] = ca._tint(col, 0.60)
                    elif (x // 8 + y // 8) % 2 == 0:
                        px[x, y] = ca._tint(col, 1.12)
            return img
        # tiles
        img = ca._block_stone(seed, col)
        px = img.load()
        for y in range(16):
            for x in range(16):
                if x % 4 == 3 or y % 4 == 3:
                    px[x, y] = ca._tint(col, 0.58)
                elif x % 4 == 0 or y % 4 == 0:
                    px[x, y] = ca._tint(col, 1.18)
        return img

    # <stone>_cut_polished / <stone>_cut_small_brick
    for stone, rgb in STONE_COLORS.items():
        if base.startswith(stone + "_"):
            if base.endswith("_cut_small_brick"):
                img = Image.new("RGBA", (16, 16))
                px = img.load()
                mortar = ca._tint(rgb, 0.56)
                for y in range(16):
                    row = y // 4
                    off = 0 if row % 2 == 0 else 2
                    for x in range(16):
                        if y % 4 == 3 or (x + off) % 4 == 3:
                            px[x, y] = mortar
                        else:
                            n = (ca._noise(seed, x, y) - 0.5) * 0.14
                            hi = 0.08 if y % 4 == 0 else 0.0
                            px[x, y] = ca._tint(rgb, 0.96 + n + hi)
                return img
            # cut_polished
            img = ca._block_stone(seed, rgb)
            px = img.load()
            for i in range(16):
                px[i, 0] = ca._tint(rgb, 1.18)
                px[0, i] = ca._tint(rgb, 1.18)
                px[i, 15] = ca._tint(rgb, 0.62)
                px[15, i] = ca._tint(rgb, 0.62)
            return img
    return ca._block_stone(seed, (142, 142, 142))


def make_texture_for_base(base: str) -> Image.Image:
    for wood, rgb in WOOD_COLORS.items():
        prefix = f"{wood}_window_"
        if base.startswith(prefix):
            return make_window_texture(base, rgb, base[len(prefix):])
    return make_stone_texture(base)


def make_mechanical_chisel_models() -> tuple[dict, dict, dict]:
    """Keep clean-room Mechanical Chisel models referencing vanilla textures (0 custom PNGs)."""
    def box(frm: list[int], to: list[int], faces: dict[str, tuple[str, tuple[int, int, int, int], str | None]]) -> dict:
        out = {}
        for f, (t, uv, c) in faces.items():
            e: dict[str, object] = {"uv": list(uv), "texture": t}
            if c is not None:
                e["cullface"] = c
            out[f] = e
        return {"from": frm, "to": to, "faces": out}

    textures = {
        "base": "minecraft:block/polished_andesite",
        "frame": "minecraft:block/stonecutter_side",
        "top": "minecraft:block/stonecutter_top",
        "bottom": "minecraft:block/stonecutter_bottom",
        "plate": "minecraft:block/iron_block",
        "particle": "minecraft:block/stonecutter_top",
    }
    vertical = {
        "textures": textures,
        "elements": [
            box([0, 0, 0], [16, 4, 16], {"down": ("#bottom", (0, 0, 16, 16), "down"), "up": ("#base", (0, 0, 16, 16), None), "north": ("#frame", (0, 12, 16, 16), "north"), "south": ("#frame", (0, 12, 16, 16), "south"), "west": ("#frame", (0, 12, 16, 16), "west"), "east": ("#frame", (0, 12, 16, 16), "east")}),
            box([0, 4, 0], [16, 12, 16], {"up": ("#top", (0, 0, 16, 16), None), "north": ("#plate", (0, 4, 16, 12), "north"), "south": ("#plate", (0, 4, 16, 12), "south"), "west": ("#frame", (0, 4, 16, 12), "west"), "east": ("#frame", (0, 4, 16, 12), "east")}),
            box([0, 12, 2], [16, 14, 14], {"up": ("#top", (0, 2, 16, 14), None), "down": ("#plate", (0, 2, 16, 14), None), "north": ("#plate", (0, 12, 16, 14), None), "south": ("#plate", (0, 12, 16, 14), None), "west": ("#plate", (2, 12, 14, 14), "west"), "east": ("#plate", (2, 12, 14, 14), "east")}),
        ],
    }
    horizontal = {
        "textures": textures,
        "elements": [
            box([0, 0, 0], [16, 16, 4], {"down": ("#frame", (0, 0, 16, 4), "down"), "up": ("#frame", (0, 0, 16, 4), "up"), "north": ("#bottom", (0, 0, 16, 16), "north"), "south": ("#base", (0, 0, 16, 16), None), "west": ("#frame", (0, 0, 4, 16), "west"), "east": ("#frame", (12, 0, 16, 16), "east")}),
            box([0, 0, 4], [16, 16, 12], {"down": ("#plate", (0, 4, 16, 12), "down"), "up": ("#plate", (0, 4, 16, 12), "up"), "south": ("#top", (0, 0, 16, 16), None), "west": ("#frame", (4, 0, 12, 16), "west"), "east": ("#frame", (4, 0, 12, 16), "east")}),
        ],
    }
    vert = f"{MOD_ID}:block/mechanical_chisel"
    horiz = f"{MOD_ID}:block/mechanical_chisel_horizontal"
    variants = {}
    for aaf in ("false", "true"):
        for fl in ("false", "true"):
            variants[f"axis_along_first={aaf},facing=up,flipped={fl}"] = {"model": vert}
            variants[f"axis_along_first={aaf},facing=down,flipped={fl}"] = {"model": vert, "x": 180}
            variants[f"axis_along_first={aaf},facing=south,flipped={fl}"] = {"model": horiz}
            variants[f"axis_along_first={aaf},facing=north,flipped={fl}"] = {"model": horiz, "y": 180}
            variants[f"axis_along_first={aaf},facing=west,flipped={fl}"] = {"model": horiz, "y": 90}
            variants[f"axis_along_first={aaf},facing=east,flipped={fl}"] = {"model": horiz, "y": 270}
    return vertical, horizontal, {"variants": variants}


def make_stair_blockstate(base_ref: str) -> dict:
    variants: dict[str, dict[str, object]] = {}
    rot_table = {
        ("east", "straight"): ("", None),
        ("east", "inner_left"): ("_inner", 270),
        ("east", "inner_right"): ("_inner", None),
        ("east", "outer_left"): ("_outer", 270),
        ("east", "outer_right"): ("_outer", None),
        ("north", "straight"): ("", 270),
        ("north", "inner_left"): ("_inner", 180),
        ("north", "inner_right"): ("_inner", 270),
        ("north", "outer_left"): ("_outer", 180),
        ("north", "outer_right"): ("_outer", 270),
        ("south", "straight"): ("", 90),
        ("south", "inner_left"): ("_inner", None),
        ("south", "inner_right"): ("_inner", 90),
        ("south", "outer_left"): ("_outer", None),
        ("south", "outer_right"): ("_outer", 90),
        ("west", "straight"): ("", 180),
        ("west", "inner_left"): ("_inner", 90),
        ("west", "inner_right"): ("_inner", 180),
        ("west", "outer_left"): ("_outer", 90),
        ("west", "outer_right"): ("_outer", 180),
    }
    for (facing, shape), (sfx, y_rot) in rot_table.items():
        for half in ("bottom", "top"):
            entry: dict[str, object] = {"model": f"{base_ref}{sfx}"}
            if y_rot is not None:
                entry["y"] = y_rot
            if half == "top":
                entry["x"] = 180
            variants[f"facing={facing},half={half},shape={shape}"] = entry
    return {"variants": variants}


def main() -> None:
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)
    assets_dir.mkdir(parents=True, exist_ok=True)

    block_dir = MOD_DIR / "data" / MOD_ID / "horizon" / "block"
    block_files = sorted(block_dir.glob("*.json"))

    # Mechanical chisel (vanilla textures only)
    mc_v, mc_h, mc_bs = make_mechanical_chisel_models()
    mb = assets_dir / MOD_ID / "models" / "block"
    bs_dir = assets_dir / MOD_ID / "blockstates"
    items_dir = assets_dir / MOD_ID / "items"
    write_json(mb / "mechanical_chisel.json", mc_v)
    write_json(mb / "mechanical_chisel_horizontal.json", mc_h)
    write_json(bs_dir / "mechanical_chisel.json", mc_bs)
    write_json(items_dir / "mechanical_chisel.json", {"model": {"type": "minecraft:model", "model": f"{MOD_ID}:block/mechanical_chisel"}})

    generated_bases: set[str] = set()
    written_models: set[str] = set()
    lang: dict[str, str] = {
        f"itemGroup.{MOD_ID}.main": "Rechiseled: Create",
        f"block.{MOD_ID}.mechanical_chisel": "Mechanical Chisel",
    }

    for bf in block_files:
        bid = bf.stem
        if bid == "mechanical_chisel":
            continue
        decl = json.loads(bf.read_text(encoding="utf-8"))
        tmpl = str(decl.get("template", "minecraft:stone"))
        props = set((decl.get("state_properties") or {}).keys())

        base = base_id_for(bid)
        tex_ref = f"{MOD_ID}:block/{base}"
        if base not in generated_bases:
            ca.save_png(make_texture_for_base(base), assets_dir / MOD_ID / "textures" / "block" / f"{base}.png")
            generated_bases.add(base)
            write_json(mb / f"{base}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex_ref}})
            written_models.add(base)

        if tmpl.endswith("_slab"):
            for sfx, parent in (("slab", "minecraft:block/slab"), ("slab_top", "minecraft:block/slab_top")):
                mname = f"{base}_{sfx}"
                if mname not in written_models:
                    write_json(mb / f"{mname}.json", {"parent": parent, "textures": {"bottom": tex_ref, "top": tex_ref, "side": tex_ref}})
                    written_models.add(mname)
            write_json(
                bs_dir / f"{bid}.json",
                {
                    "variants": {
                        "type=bottom": {"model": f"{MOD_ID}:block/{base}_slab"},
                        "type=top": {"model": f"{MOD_ID}:block/{base}_slab_top"},
                        "type=double": {"model": f"{MOD_ID}:block/{base}"},
                    }
                },
            )
            item_model = f"{MOD_ID}:block/{base}_slab"
        elif tmpl.endswith("_stairs"):
            for sfx, parent in (
                ("stairs", "minecraft:block/stairs"),
                ("stairs_inner", "minecraft:block/inner_stairs"),
                ("stairs_outer", "minecraft:block/outer_stairs"),
            ):
                mname = f"{base}_{sfx}"
                if mname not in written_models:
                    write_json(mb / f"{mname}.json", {"parent": parent, "textures": {"bottom": tex_ref, "top": tex_ref, "side": tex_ref}})
                    written_models.add(mname)
            write_json(bs_dir / f"{bid}.json", make_stair_blockstate(f"{MOD_ID}:block/{base}_stairs"))
            item_model = f"{MOD_ID}:block/{base}_stairs"
        elif "axis" in props:
            write_json(
                bs_dir / f"{bid}.json",
                {
                    "variants": {
                        "axis=x": {"model": f"{MOD_ID}:block/{base}", "x": 90, "y": 90},
                        "axis=y": {"model": f"{MOD_ID}:block/{base}"},
                        "axis=z": {"model": f"{MOD_ID}:block/{base}", "x": 90},
                    }
                },
            )
            item_model = f"{MOD_ID}:block/{base}"
        else:
            write_json(bs_dir / f"{bid}.json", {"variants": {"": {"model": f"{MOD_ID}:block/{base}"}}})
            item_model = f"{MOD_ID}:block/{base}"

        write_json(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": item_model}})
        label = ca.title_case_id(bid.removesuffix("_connecting"))
        lang[f"block.{MOD_ID}.{bid}"] = f"{label} (Connecting)" if bid.endswith("_connecting") else label

    write_json(assets_dir / MOD_ID / "lang" / "en_us.json", lang)
    write_json(
        assets_dir / "minecraft" / "atlases" / "blocks.json",
        {"sources": [{"type": "minecraft:single", "resource": f"{MOD_ID}:block/{b}"} for b in sorted(generated_bases)]},
    )
    print(
        f"[rechiseledcreate CLEAN_ROOM_ORIGINAL] blocks={len(block_files)} "
        f"unique_block_pngs={len(generated_bases)} shared_models={len(written_models) + 2} "
        f"lang_keys={len(lang)}"
    )


if __name__ == "__main__":
    main()
