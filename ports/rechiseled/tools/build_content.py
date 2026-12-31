#!/usr/bin/env python3
"""Generate 100% clean-room original procedural pixel-art assets for Rechiseled.

Asset policy: CLEAN_ROOM_ORIGINAL
- NEVER opens, reads, traces, or copies any upstream .jar file.
- Reads declared blocks directly from `mod/data/rechiseled/horizon/block/*.json`
  (preserving `mod/data/` and `mod/src/recipes_data.rs` completely intact).
- Uses a 16-pattern procedural filter bank (bricks, small_bricks, tiles,
  small_tiles, mosaic, carved, pillar, border, stripes, checker, smooth,
  cobbled, diagonal, diamond, ornate, herringbone).
- Maps all 45 material families (44 chiseling families + mossy_cobblestone) to
  at most 10 canonical patterns per material so total unique block PNGs stay
  <= 450 (saving atlas headroom; slabs, stairs, pillars, and connecting variants
  reuse their shared `(material, pattern)` PNG and shared block models).
- Emits all 3,627 compact blockstates, shared models, 3,628 MC 26.4.1
  items/*.json, lang/en_us.json, chisel item PNG, and compact blocks.json atlas.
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
ASSETS_DIR = MOD_DIR / "assets"
DATA_DIR = MOD_DIR / "data"
NS = "rechiseled"

AXIS_TEMPLATES = {
    "minecraft:basalt",
    "minecraft:bone_block",
    "minecraft:quartz_pillar",
    "minecraft:oak_log",
    "minecraft:purpur_pillar",
}

# 45 cohesive material palettes (rgb, material_class in {"wood", "stone", "metal_gem"})
MATERIALS: dict[str, tuple[tuple[int, int, int], str]] = {
    "acacia_planks": ((176, 98, 56), "wood"),
    "bamboo_planks": ((194, 178, 86), "wood"),
    "birch_planks": ((198, 182, 136), "wood"),
    "cherry_planks": ((224, 174, 178), "wood"),
    "crimson_planks": ((138, 54, 82), "wood"),
    "dark_oak_planks": ((76, 52, 32), "wood"),
    "jungle_planks": ((162, 114, 78), "wood"),
    "mangrove_planks": ((124, 62, 52), "wood"),
    "oak_planks": ((166, 132, 84), "wood"),
    "spruce_planks": ((112, 82, 52), "wood"),
    "warped_planks": ((52, 134, 128), "wood"),
    "andesite": ((136, 138, 136), "stone"),
    "basalt": ((82, 82, 88), "stone"),
    "blackstone": ((54, 48, 56), "stone"),
    "bone_block": ((222, 218, 198), "stone"),
    "cobbled_deepslate": ((78, 78, 84), "stone"),
    "cobblestone": ((128, 128, 128), "stone"),
    "mossy_cobblestone": ((104, 126, 94), "stone"),
    "dark_prismarine": ((56, 98, 88), "stone"),
    "diorite": ((204, 204, 206), "stone"),
    "dirt": ((134, 96, 68), "stone"),
    "end_stone": ((218, 218, 162), "stone"),
    "granite": ((156, 108, 92), "stone"),
    "nether_bricks": ((58, 32, 38), "stone"),
    "netherrack": ((116, 56, 56), "stone"),
    "obsidian": ((44, 34, 62), "stone"),
    "prismarine_bricks": ((98, 174, 164), "stone"),
    "purpur_block": ((172, 126, 174), "stone"),
    "quartz_block": ((236, 232, 224), "stone"),
    "red_nether_bricks": ((84, 28, 34), "stone"),
    "red_sandstone": ((188, 104, 48), "stone"),
    "sandstone": ((218, 204, 154), "stone"),
    "stone": ((134, 136, 138), "stone"),
    "amethyst_block": ((142, 98, 204), "metal_gem"),
    "blue_ice": ((118, 172, 238), "metal_gem"),
    "coal_block": ((42, 42, 46), "metal_gem"),
    "copper_block": ((198, 116, 78), "metal_gem"),
    "diamond_block": ((92, 222, 214), "metal_gem"),
    "emerald_block": ((56, 198, 102), "metal_gem"),
    "glowstone": ((234, 196, 98), "metal_gem"),
    "gold_block": ((236, 198, 62), "metal_gem"),
    "iron_block": ((196, 200, 204), "metal_gem"),
    "lapis_block": ((52, 84, 178), "metal_gem"),
    "netherite_block": ((68, 60, 64), "metal_gem"),
    "redstone_block": ((182, 42, 34), "metal_gem"),
}

# 16-pattern procedural bank, with 10 canonical buckets per material class.
CLASS_CANONICAL_PATTERNS: dict[str, tuple[str, ...]] = {
    "wood": (
        "herringbone", "stripes", "checker", "border", "diagonal",
        "tiles", "bricks", "small_tiles", "carved", "smooth",
    ),
    "stone": (
        "bricks", "small_bricks", "tiles", "small_tiles", "cobbled",
        "mosaic", "pillar", "border", "carved", "diagonal",
    ),
    "metal_gem": (
        "smooth", "ornate", "diamond", "carved", "pillar",
        "border", "tiles", "mosaic", "checker", "small_tiles",
    ),
}

MAT_PREFIXES = sorted(list(MATERIALS.keys()) + ["purpur"], key=len, reverse=True)


def split_material_pattern(base_name: str) -> tuple[str, str]:
    for pref in MAT_PREFIXES:
        if base_name == pref or base_name.startswith(pref + "_"):
            mat = "purpur_block" if pref == "purpur" else pref
            pat = base_name[len(pref) + 1:] if base_name != pref else "base"
            return mat, pat
    return "stone", base_name


def canonical_pattern(raw_pat: str, mat_class: str) -> str:
    """Deterministically map any raw Rechiseled pattern name into one of 10 canonical patterns per class."""
    allowed = CLASS_CANONICAL_PATTERNS[mat_class]
    p = raw_pat.lower()

    if any(k in p for k in ("herring", "woven", "wavy", "fabric", "spiral")):
        cand = "herringbone"
    elif any(k in p for k in ("small_brick", "mini_brick", "rotated_brick")):
        cand = "small_bricks"
    elif any(k in p for k in ("brick", "paving", "beams", "crate")):
        cand = "bricks"
    elif any(k in p for k in ("small_tile", "mini_tile", "slanted_tile", "grid", "scales")):
        cand = "small_tiles"
    elif any(k in p for k in ("diamond", "rhomb", "jewel", "clover", "cross", "crystal")):
        cand = "diamond"
    elif any(k in p for k in ("diagonal", "chevron", "jagged")):
        cand = "diagonal"
    elif any(k in p for k in ("ornate", "decorated", "gear", "circle", "swirl", "skull", "rib", "cone", "shaft")):
        cand = "ornate"
    elif any(k in p for k in ("pillar", "fluted", "column")):
        cand = "pillar"
    elif any(k in p for k in ("border", "frame", "dented")):
        cand = "border"
    elif any(k in p for k in ("stripe", "line", "row", "flooring", "bar")):
        cand = "stripes"
    elif any(k in p for k in ("checker", "square", "inverted")):
        cand = "checker"
    elif any(k in p for k in ("mosaic", "pattern", "organic", "dot")):
        cand = "mosaic"
    elif any(k in p for k in ("cobbl", "crush", "pulver", "crack", "rough")):
        cand = "cobbled"
    elif any(k in p for k in ("chisel", "carv", "plated", "plating", "bundled")):
        cand = "carved"
    elif any(k in p for k in ("tile", "large_tile")):
        cand = "tiles"
    else:
        cand = "smooth"

    if cand in allowed:
        return cand
    # Clean semantic fallback within the material's 10 allowed patterns
    fallbacks = {
        "small_bricks": "bricks",
        "bricks": "tiles",
        "cobbled": "small_tiles",
        "herringbone": "diagonal",
        "diagonal": "stripes",
        "stripes": "border",
        "ornate": "carved",
        "diamond": "mosaic",
        "pillar": "carved",
        "checker": "tiles",
        "smooth": "border",
        "mosaic": "small_tiles",
        "carved": "border",
        "border": "tiles",
        "tiles": "small_tiles",
        "small_tiles": "tiles",
    }
    for _ in range(6):
        cand = fallbacks.get(cand, allowed[0])
        if cand in allowed:
            return cand
    # Deterministic hash fallback into allowed tuple
    return allowed[ca._hash_bytes(f"fb:{mat_class}:{raw_pat}")[0] % len(allowed)]


def render_pattern(mat: str, pat: str, rgb: tuple[int, int, int]) -> Image.Image:
    """Render one crisp 16x16 RGBA texture from our 16-pattern procedural bank."""
    seed = ca._hash_bytes(f"rech:{mat}:{pat}")
    img = Image.new("RGBA", (16, 16))
    px = img.load()

    def n(x: int, y: int) -> float:
        return (ca._noise(seed, x, y) - 0.5) * 0.14

    if pat == "bricks":
        return ca._block_bricks(seed, rgb)
    if pat == "small_bricks":
        mortar = ca._tint(rgb, 0.52)
        for y in range(16):
            row = y // 2
            off = 0 if row % 2 == 0 else 2
            for x in range(16):
                if y % 2 == 1 or (x + off) % 4 == 3:
                    px[x, y] = mortar
                else:
                    hi = 0.10 if (x + off) % 4 == 0 else 0.0
                    px[x, y] = ca._tint(rgb, 0.94 + n(x, y) + hi)
        return img
    if pat == "tiles":
        for y in range(16):
            for x in range(16):
                lx, ly = x % 8, y % 8
                if lx == 7 or ly == 7:
                    px[x, y] = ca._tint(rgb, 0.54)
                elif lx == 0 or ly == 0:
                    px[x, y] = ca._tint(rgb, 1.18 + n(x, y))
                else:
                    px[x, y] = ca._tint(rgb, 0.95 + n(x, y))
        return img
    if pat == "small_tiles":
        for y in range(16):
            for x in range(16):
                lx, ly = x % 4, y % 4
                if lx == 3 or ly == 3:
                    px[x, y] = ca._tint(rgb, 0.52)
                elif lx == 0 or ly == 0:
                    px[x, y] = ca._tint(rgb, 1.20 + n(x, y))
                else:
                    px[x, y] = ca._tint(rgb, 0.96 + n(x, y))
        return img
    if pat == "mosaic":
        for y in range(16):
            for x in range(16):
                cell = (x // 2) + (y // 2) * 3
                mul = (0.76, 0.96, 1.16)[cell % 3] + n(x, y)
                if (x % 2 == 0 and y % 2 == 0) and (x in (0, 8) or y in (0, 8)):
                    mul *= 0.65
                px[x, y] = ca._tint(rgb, mul)
        return img
    if pat == "carved":
        for y in range(16):
            for x in range(16):
                d = max(abs(x - 7.5), abs(y - 7.5))
                if d > 6.8:
                    mul = 0.62
                elif 4.8 < d <= 5.8:
                    mul = 0.56
                elif 2.5 < d <= 3.6:
                    mul = 1.24
                elif d <= 1.6:
                    mul = 0.72
                else:
                    mul = 0.96
                px[x, y] = ca._tint(rgb, mul + n(x, y))
        return img
    if pat == "pillar":
        for y in range(16):
            for x in range(16):
                if y in (0, 15):
                    mul = 0.60
                elif y in (1, 14):
                    mul = 1.18
                else:
                    flute = x % 4
                    mul = (0.62, 1.18, 0.98, 0.80)[flute]
                px[x, y] = ca._tint(rgb, mul + n(x, y) * 0.6)
        return img
    if pat == "border":
        for y in range(16):
            for x in range(16):
                if x in (0, 15) or y in (0, 15):
                    mul = 0.54
                elif x in (1, 14) or y in (1, 14):
                    mul = 1.22 if (x == 1 or y == 1) else 0.72
                elif x in (2, 13) or y in (2, 13):
                    mul = 0.64
                else:
                    mul = 0.98 + n(x, y)
                px[x, y] = ca._tint(rgb, mul)
        return img
    if pat == "stripes":
        for y in range(16):
            band = y % 4
            bm = (0.62, 1.16, 0.96, 0.82)[band]
            for x in range(16):
                px[x, y] = ca._tint(rgb, bm + n(x, y))
        return img
    if pat == "checker":
        for y in range(16):
            for x in range(16):
                light = ((x // 4) + (y // 4)) % 2 == 0
                edge = (x % 4 == 0 or y % 4 == 0)
                mul = (1.16 if light else 0.68) * (0.86 if edge else 1.0)
                px[x, y] = ca._tint(rgb, mul + n(x, y) * 0.6)
        return img
    if pat == "smooth":
        return ca._block_metal(seed, rgb)
    if pat == "cobbled":
        for y in range(16):
            for x in range(16):
                cx = (x // 4) * 4 + 2
                cy = (y // 4) * 4 + 2
                d = abs(x - cx) + abs(y - cy)
                if d >= 3:
                    px[x, y] = ca._tint(rgb, 0.54)
                else:
                    bv = (ca._noise(seed, cx, cy) - 0.5) * 0.24
                    hi = 0.14 if (x < cx and y < cy) else 0.0
                    px[x, y] = ca._tint(rgb, 0.96 + bv + hi + n(x, y) * 0.5)
        return img
    if pat == "diagonal":
        for y in range(16):
            for x in range(16):
                m = (x + y) % 4
                mul = (0.58, 1.18, 0.98, 0.84)[m]
                px[x, y] = ca._tint(rgb, mul + n(x, y) * 0.7)
        return img
    if pat == "diamond":
        for y in range(16):
            for x in range(16):
                d = abs(x - 7.5) + abs(y - 7.5)
                if abs(d - 6.0) < 0.8:
                    mul = 0.55
                elif d < 3.0:
                    mul = 1.24
                elif d < 5.5:
                    mul = 0.84
                else:
                    mul = 0.98
                px[x, y] = ca._tint(rgb, mul + n(x, y))
        return img
    if pat == "ornate":
        for y in range(16):
            for x in range(16):
                if x in (0, 15) or y in (0, 15):
                    mul = 0.52
                elif (x in (2, 13) and 2 <= y <= 13) or (y in (2, 13) and 2 <= x <= 13):
                    mul = 1.22
                elif abs(x - 7.5) + abs(y - 7.5) <= 2.5:
                    mul = 1.28
                elif (x in (1, 14) or y in (1, 14)):
                    mul = 0.80
                else:
                    mul = 0.70 if (x + y) % 2 == 0 else 0.92
                px[x, y] = ca._tint(rgb, mul + n(x, y) * 0.5)
        return img
    # herringbone
    for y in range(16):
        for x in range(16):
            blk = ((x // 4) + (y // 4)) % 2
            seam = (y % 4 == 3) if blk == 0 else (x % 4 == 3)
            hi = (y % 4 == 0) if blk == 0 else (x % 4 == 0)
            if seam:
                mul = 0.56
            elif hi:
                mul = 1.18
            else:
                mul = 0.92 if blk == 0 else 1.04
            px[x, y] = ca._tint(rgb, mul + n(x, y) * 0.6)
    return img


def write_json_compact(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, separators=(",", ":"), ensure_ascii=False) + "\n", encoding="utf-8")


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


def human_title(slug: str) -> str:
    if slug.endswith("_connecting"):
        base = slug.removesuffix("_connecting")
        return " ".join(w.capitalize() for w in base.split("_") if w) + " (Connecting)"
    return " ".join(w.capitalize() for w in slug.split("_") if w)


def main() -> None:
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    tex_block_dir = ASSETS_DIR / NS / "textures" / "block"
    tex_item_dir = ASSETS_DIR / NS / "textures" / "item"
    mb_dir = ASSETS_DIR / NS / "models" / "block"
    mi_dir = ASSETS_DIR / NS / "models" / "item"
    bs_dir = ASSETS_DIR / NS / "blockstates"
    items_dir = ASSETS_DIR / NS / "items"

    # Chisel item clean-room asset
    ca.save_png(ca.make_texture(NS, "chisel", is_block=False, category="pickaxe", color=(196, 200, 208)), tex_item_dir / "chisel.png")
    write_json_compact(mi_dir / "chisel.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/chisel"}})
    write_json_compact(items_dir / "chisel.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/chisel"}})

    lang_entries: dict[str, str] = {
        "item.rechiseled.chisel": "Chisel",
        "itemGroup.rechiseled.rechiseled": "Rechiseled",
        "rechiseled.item_group": "Rechiseled",
        "rechiseled.advancement.recipes/misc/chisel.title": "Rechiseled Chisel",
        "rechiseled.advancement.recipes/misc/chisel.description": "Craft a chisel to swap between decorative block variants.",
    }

    generated_pngs: set[str] = set()
    written_models: set[str] = set()
    block_files = sorted((DATA_DIR / NS / "horizon" / "block").glob("*.json"))

    for bf in block_files:
        bid = bf.stem
        decl = json.loads(bf.read_text(encoding="utf-8"))
        tmpl = str(decl.get("template", "minecraft:stone"))

        base = re.sub(r"_(connecting|slab|stairs)$", "", bid)
        base = re.sub(r"_(connecting|slab|stairs)$", "", base)
        mat, raw_pat = split_material_pattern(base)
        rgb, mat_class = MATERIALS[mat]
        cpat = canonical_pattern(raw_pat, mat_class)
        key = f"{mat}_{cpat}"
        tex_ref = f"{NS}:block/{key}"

        if key not in generated_pngs:
            ca.save_png(render_pattern(mat, cpat, rgb), tex_block_dir / f"{key}.png")
            generated_pngs.add(key)
            write_json_compact(mb_dir / f"{key}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex_ref}})
            written_models.add(key)

        if tmpl.endswith("_slab"):
            for sfx, parent in (("slab", "minecraft:block/slab"), ("slab_top", "minecraft:block/slab_top")):
                mname = f"{key}_{sfx}"
                if mname not in written_models:
                    write_json_compact(mb_dir / f"{mname}.json", {"parent": parent, "textures": {"bottom": tex_ref, "top": tex_ref, "side": tex_ref}})
                    written_models.add(mname)
            write_json_compact(
                bs_dir / f"{bid}.json",
                {
                    "variants": {
                        "type=bottom": {"model": f"{NS}:block/{key}_slab"},
                        "type=top": {"model": f"{NS}:block/{key}_slab_top"},
                        "type=double": {"model": f"{NS}:block/{key}"},
                    }
                },
            )
            item_model = f"{NS}:block/{key}_slab"
        elif tmpl.endswith("_stairs"):
            for sfx, parent in (
                ("stairs", "minecraft:block/stairs"),
                ("stairs_inner", "minecraft:block/inner_stairs"),
                ("stairs_outer", "minecraft:block/outer_stairs"),
            ):
                mname = f"{key}_{sfx}"
                if mname not in written_models:
                    write_json_compact(mb_dir / f"{mname}.json", {"parent": parent, "textures": {"bottom": tex_ref, "top": tex_ref, "side": tex_ref}})
                    written_models.add(mname)
            write_json_compact(bs_dir / f"{bid}.json", make_stair_blockstate(f"{NS}:block/{key}_stairs"))
            item_model = f"{NS}:block/{key}_stairs"
        elif tmpl in AXIS_TEMPLATES:
            write_json_compact(
                bs_dir / f"{bid}.json",
                {
                    "variants": {
                        "axis=x": {"model": f"{NS}:block/{key}", "x": 90, "y": 90},
                        "axis=y": {"model": f"{NS}:block/{key}"},
                        "axis=z": {"model": f"{NS}:block/{key}", "x": 90},
                    }
                },
            )
            item_model = f"{NS}:block/{key}"
        else:
            write_json_compact(bs_dir / f"{bid}.json", {"variants": {"": {"model": f"{NS}:block/{key}"}}})
            item_model = f"{NS}:block/{key}"

        write_json_compact(items_dir / f"{bid}.json", {"model": {"type": "minecraft:model", "model": item_model}})
        lang_entries[f"block.{NS}.{bid}"] = human_title(bid)

    write_json_compact(ASSETS_DIR / NS / "lang" / "en_us.json", lang_entries)
    atlas_sources = [{"type": "minecraft:single", "resource": f"{NS}:item/chisel"}]
    atlas_sources.extend({"type": "minecraft:single", "resource": f"{NS}:block/{k}"} for k in sorted(generated_pngs))
    write_json_compact(ASSETS_DIR / "minecraft" / "atlases" / "blocks.json", {"sources": atlas_sources})

    print(
        f"[rechiseled CLEAN_ROOM_ORIGINAL] blocks={len(block_files)} "
        f"unique_block_pngs={len(generated_pngs)} item_pngs=1 "
        f"shared_models={len(written_models)} lang_keys={len(lang_entries)}"
    )


if __name__ == "__main__":
    main()
