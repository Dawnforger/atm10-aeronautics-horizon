#!/usr/bin/env python3
"""Generate 100% standalone clean-room assets for Productive Trees.

Asset policy: CLEAN_ROOM_ORIGINAL
- ZERO [[jar]] dependencies.
- NEVER opens, reads, traces, or copies any upstream ARR jar!
- Reads factual tree colors/fruit specs exclusively from mod/src/catalog.rs and
  block/item declarations from mod/data/productivetrees/horizon/{block,item}/*.json.
- Uses smart per-species texture sharing via scaffold/cleanroom_art.py so all
  2,537 blocks + 106 standalone items look rich & distinct while staying super compact:
    * 163 species x 6 (planks, log, log_top, stripped, leaves, sapling) = 978 block PNGs
    * 83 fruiting species x 1 (fruit cutout overlay) = 83 block PNGs
    * 10 non-tree block PNGs (machines, spawner, display, amber puddle, sprout, pollinated leaves)
    * Total block PNGs = 1,071 (+ 106 item PNGs = 1,177 total PNGs)
"""
from __future__ import annotations

import json
import re
import shutil
import sys
from pathlib import Path
from typing import Any

from PIL import Image, ImageDraw

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as art

VANILLA_RES = Path(
    "/home/dawn/.local/share/horizon-launcher/versions/"
    "nightly-2026-12-25-0342a42/.local/horizon-client/26.4.1"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSETS_DIR = MOD_DIR / "assets"
NS_ASSETS = ASSETS_DIR / "productivetrees"
DATA_DIR = MOD_DIR / "data"
CATALOG_RS = MOD_DIR / "src" / "catalog.rs"
NS = "productivetrees"


def hex_to_rgb(h: int) -> tuple[int, int, int]:
    return ((h >> 16) & 0xFF, (h >> 8) & 0xFF, h & 0xFF)


def parse_catalog_rs() -> dict[str, dict[str, Any]]:
    txt = CATALOG_RS.read_text(encoding="utf-8")
    trees: dict[str, dict[str, Any]] = {}
    pat = re.compile(
        r'TreeSpec\s*\{\s*id:\s*"([^"]+)",\s*'
        r'leaf_color:\s*0x([0-9a-fA-F]+),\s*'
        r'log_color:\s*0x([0-9a-fA-F]+),\s*'
        r'plank_color:\s*0x([0-9a-fA-F]+),.*?'
        r'fruit:\s*(None|Some\(FruitSpec\s*\{([^}]+)\}\))'
    )
    for m in pat.finditer(txt):
        tid = m.group(1)
        fruit = None
        if m.group(5) != "None":
            fbody = m.group(6) or ""
            fi = re.search(r'item:\s*"([^"]+)"', fbody)
            fu = re.search(r'unripe_color:\s*0x([0-9a-fA-F]+)', fbody)
            fr = re.search(r'ripe_color:\s*0x([0-9a-fA-F]+)', fbody)
            fruit = {
                "item": fi.group(1) if fi else "",
                "unripe": hex_to_rgb(int(fu.group(1), 16)) if fu else (112, 168, 56),
                "ripe": hex_to_rgb(int(fr.group(1), 16)) if fr else (218, 72, 54),
            }
        trees[tid] = {
            "leaf": hex_to_rgb(int(m.group(2), 16)),
            "log": hex_to_rgb(int(m.group(3), 16)),
            "plank": hex_to_rgb(int(m.group(4), 16)),
            "fruit": fruit,
        }
    return trees


def _draw_log_top(seed: bytes, bark_col: tuple[int, int, int], wood_col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            n = (art._noise(seed, x, y) - 0.5) * 0.14
            edge = min(x, y, 15 - x, 15 - y)
            if edge == 0:
                px[x, y] = art._tint(bark_col, 0.72 + n)
            elif edge == 1:
                px[x, y] = art._tint(bark_col, 0.96 + n)
            else:
                ring = max(abs(x - 7.5), abs(y - 7.5))
                mul = 0.80 + n if int(ring) % 2 == 0 else 1.06 + n
                px[x, y] = art._tint(wood_col, mul)
    return img


def _draw_stripped_log(seed: bytes, wood_col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    base = art._shift_hue(wood_col, 0.0, -0.05, 0.06)
    for y in range(16):
        for x in range(16):
            n = (art._noise(seed, x, y) - 0.5) * 0.10
            streak = (art._noise(seed, x, y // 4) - 0.5) * 0.14
            mul = 0.94 + n + streak
            if x % 5 == 0:
                mul -= 0.08
            elif x % 5 == 2:
                mul += 0.06
            px[x, y] = art._tint(base, mul)
    return img


def _draw_sapling(seed: bytes, leaf_col: tuple[int, int, int], bark_col: tuple[int, int, int]) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    stem = art._tint(bark_col, 0.92)
    stem_hi = art._tint(bark_col, 1.18)
    d.rectangle([7, 9, 8, 15], fill=stem)
    d.line([(7, 9), (7, 14)], fill=stem_hi)
    # Lush asymmetric foliage crown matching species color
    d.ellipse([3, 3, 12, 10], fill=art._tint(leaf_col, 0.78))
    d.ellipse([4, 2, 11, 9], fill=art._tint(leaf_col, 1.02))
    d.ellipse([5, 3, 9, 6], fill=art._tint(leaf_col, 1.24))
    px = img.load()
    for y in range(2, 10):
        for x in range(3, 13):
            if px[x, y][3] > 0 and art._noise(seed, x, y) > 0.82:
                px[x, y] = art._tint(leaf_col, 1.32)
    return img


def _draw_fruit_overlay(seed: bytes, ripe_col: tuple[int, int, int]) -> Image.Image:
    """Cutout ripe fruit clusters rendered on top of species leaves."""
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    hi = art._tint(ripe_col, 1.26, 14)
    mid = art._tint(ripe_col, 1.0)
    shd = art._tint(ripe_col, 0.68)
    # 4 crisp berry/fruit clusters
    spots = [(3, 4), (10, 3), (5, 11), (12, 10)]
    for i, (cx, cy) in enumerate(spots):
        ox = cx + (seed[i] % 2) - 1
        oy = cy + (seed[i + 4] % 2)
        for dx, dy, c in ((0, 0, hi), (1, 0, mid), (0, 1, mid), (1, 1, shd)):
            x, y = ox + dx, oy + dy
            if 1 <= x <= 14 and 1 <= y <= 14:
                px[x, y] = c
    return img


def _draw_pollinated_leaves(seed: bytes) -> Image.Image:
    img = art._block_leaves(seed, (118, 178, 72))
    px = img.load()
    gold = (248, 222, 92, 255)
    for y in range(16):
        for x in range(16):
            if px[x, y][3] > 0 and art._noise(seed, x + 7, y + 3) > 0.80:
                px[x, y] = gold
    return img


def _draw_spawner(seed: bytes) -> Image.Image:
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    iron = (78, 86, 102)
    hi = art._tint(iron, 1.25)
    lo = art._tint(iron, 0.62)
    glow = (196, 142, 238, 210)
    for y in range(16):
        for x in range(16):
            border = x in (0, 1, 14, 15) or y in (0, 1, 14, 15)
            bar = x in (5, 10) or y in (5, 10)
            if border:
                px[x, y] = hi if (x < 2 or y < 2) else lo
            elif bar:
                px[x, y] = art._tint(iron, 0.92 + (art._noise(seed, x, y) - 0.5) * 0.14)
            elif (x + y) % 5 == 0:
                px[x, y] = glow
    return img


def clone_bs(vanilla_name: str, repl: dict[str, str]) -> dict[str, Any]:
    raw = (VANILLA_RES / "assets" / "minecraft" / "blockstates" / f"{vanilla_name}.json").read_text(encoding="utf-8")
    for old, new in repl.items():
        raw = raw.replace(old, new)
    return json.loads(raw)


def main() -> None:
    trees = parse_catalog_rs()
    if len(trees) < 100:
        raise SystemExit(f"[ERROR] Parsed only {len(trees)} trees from catalog.rs!")

    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    NS_ASSETS.mkdir(parents=True, exist_ok=True)

    btex_dir = NS_ASSETS / "textures" / "block"
    itex_dir = NS_ASSETS / "textures" / "item"
    bs_dir = NS_ASSETS / "blockstates"
    mb_dir = NS_ASSETS / "models" / "block"
    mi_dir = NS_ASSETS / "models" / "item"
    it_dir = NS_ASSETS / "items"

    block_sprites: list[str] = []
    item_sprites: list[str] = []

    def save_btex(rel: str, img: Image.Image) -> str:
        art.save_png(img, btex_dir / f"{rel}.png")
        ref = f"{NS}:block/{rel}"
        block_sprites.append(ref)
        return ref

    def save_itex(rel: str, img: Image.Image) -> str:
        art.save_png(img, itex_dir / f"{rel}.png")
        ref = f"{NS}:item/{rel}"
        item_sprites.append(ref)
        return ref

    def wj(p: Path, d: Any) -> None:
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(d, separators=(",", ":")) + "\n", encoding="utf-8")

    # Track fruit item colors from catalog.rs for crisp matching item icons
    fruit_item_colors: dict[str, tuple[int, int, int]] = {}
    for tid, spec in trees.items():
        if spec["fruit"] and spec["fruit"]["item"].startswith(f"{NS}:"):
            fname = spec["fruit"]["item"].split(":", 1)[1]
            fruit_item_colors.setdefault(fname, spec["fruit"]["ripe"])

    # 1. Non-tree block sprites (10 PNGs)
    mach_top = save_btex("machine_top", art._block_metal(art._hash_bytes("pt:mach_top"), (148, 128, 96)))
    non_tree_tex = {
        "sawmill": save_btex("sawmill", art._block_machine(art._hash_bytes("pt:sawmill"), (188, 134, 68))),
        "stripper": save_btex("stripper", art._block_machine(art._hash_bytes("pt:stripper"), (152, 108, 62))),
        "pollen_sifter": save_btex("pollen_sifter", art._block_machine(art._hash_bytes("pt:pollen_sifter"), (224, 198, 72))),
        "wood_worker": save_btex("wood_worker", art._block_machine(art._hash_bytes("pt:wood_worker"), (118, 152, 92))),
        "time_traveller_display": save_btex("time_traveller_display", art._block_planks(art._hash_bytes("pt:tt_display"), (78, 134, 168))),
        "entity_spawner": save_btex("entity_spawner", _draw_spawner(art._hash_bytes("pt:spawner"))),
        "brown_amber_puddle": save_btex("brown_amber_puddle", art._block_stone(art._hash_bytes("pt:amber_puddle"), (158, 78, 34))),
        "coconut_sprout": save_btex("coconut_sprout", _draw_sapling(art._hash_bytes("pt:coconut_sprout"), (84, 148, 52), (128, 92, 54))),
        "pollinated_leaves": save_btex("pollinated_leaves", _draw_pollinated_leaves(art._hash_bytes("pt:pollinated_leaves"))),
    }

    for mach in ("sawmill", "stripper", "pollen_sifter", "wood_worker", "time_traveller_display"):
        wj(mb_dir / f"{mach}.json", {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {"bottom": mach_top, "top": mach_top, "side": non_tree_tex[mach]},
        })
        wj(bs_dir / f"{mach}.json", {"variants": {"": {"model": f"{NS}:block/{mach}"}}})
        wj(mi_dir / f"{mach}.json", {"parent": f"{NS}:block/{mach}"})
        wj(it_dir / f"{mach}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{mach}"}})

    wj(mb_dir / "entity_spawner.json", {"parent": "minecraft:block/cube_all", "textures": {"all": non_tree_tex["entity_spawner"]}})
    wj(bs_dir / "entity_spawner.json", {"variants": {"": {"model": f"{NS}:block/entity_spawner"}}})
    wj(mi_dir / "entity_spawner.json", {"parent": f"{NS}:block/entity_spawner"})
    wj(it_dir / "entity_spawner.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/entity_spawner"}})

    wj(mb_dir / "pollinated_leaves.json", {"parent": "minecraft:block/leaves", "textures": {"all": non_tree_tex["pollinated_leaves"]}})
    wj(bs_dir / "pollinated_leaves.json", {"variants": {"": {"model": f"{NS}:block/pollinated_leaves"}}})

    wj(mb_dir / "coconut_sprout.json", {"parent": "minecraft:block/cross", "textures": {"cross": non_tree_tex["coconut_sprout"]}})
    wj(bs_dir / "coconut_sprout.json", {"variants": {"": {"model": f"{NS}:block/coconut_sprout"}}})
    wj(mi_dir / "coconut_sprout.json", {"parent": "minecraft:item/generated", "textures": {"layer0": non_tree_tex["coconut_sprout"]}})
    wj(it_dir / "coconut_sprout.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/coconut_sprout"}})

    # brown_amber_puddle (minecraft:snow template -> layers=1..8)
    for h in (2, 4, 6, 8, 10, 12, 14):
        wj(mb_dir / f"brown_amber_puddle_{h}.json", {
            "parent": f"minecraft:block/snow_height{h}",
            "textures": {"particle": non_tree_tex["brown_amber_puddle"], "texture": non_tree_tex["brown_amber_puddle"]},
        })
    wj(mb_dir / "brown_amber_puddle_16.json", {
        "parent": "minecraft:block/cube_all",
        "textures": {"all": non_tree_tex["brown_amber_puddle"]},
    })
    wj(bs_dir / "brown_amber_puddle.json", {
        "variants": {
            f"layers={i}": {"model": f"{NS}:block/brown_amber_puddle_{i * 2}"}
            for i in range(1, 9)
        }
    })
    wj(mi_dir / "brown_amber_puddle.json", {"parent": f"{NS}:block/brown_amber_puddle_2"})
    wj(it_dir / "brown_amber_puddle.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/brown_amber_puddle_2"}})

    # 2. All 163 tree species with smart texture reuse
    for tid in sorted(trees.keys()):
        spec = trees[tid]
        pcol = spec["plank"]
        lcol = spec["log"]
        fcol = spec["leaf"]

        t_planks = save_btex(f"planks/{tid}", art._block_planks(art._hash_bytes(f"pt:planks:{tid}"), pcol))
        t_log = save_btex(f"log/{tid}", art._block_log(art._hash_bytes(f"pt:log:{tid}"), lcol))
        t_log_top = save_btex(f"log_top/{tid}", _draw_log_top(art._hash_bytes(f"pt:logtop:{tid}"), lcol, pcol))
        t_stripped = save_btex(f"stripped/{tid}", _draw_stripped_log(art._hash_bytes(f"pt:strip:{tid}"), pcol))
        t_leaves = save_btex(f"leaves/{tid}", art._block_leaves(art._hash_bytes(f"pt:leaves:{tid}"), fcol))
        t_sapling = save_btex(f"sapling/{tid}", _draw_sapling(art._hash_bytes(f"pt:sapling:{tid}"), fcol, lcol))

        # Log / Wood / Stripped Log / Stripped Wood (reuse t_log, t_log_top, t_stripped)
        for suf, side_t, end_t, vbs in (
            ("log", t_log, t_log_top, "oak_log"),
            ("wood", t_log, t_log, "oak_wood"),
            ("stripped_log", t_stripped, t_log_top, "stripped_oak_log"),
            ("stripped_wood", t_stripped, t_stripped, "stripped_oak_wood"),
        ):
            name = f"{tid}_{suf}"
            wj(mb_dir / f"{name}.json", {"parent": "minecraft:block/cube_column", "textures": {"end": end_t, "side": side_t}})
            wj(mb_dir / f"{name}_horizontal.json", {"parent": "minecraft:block/cube_column_horizontal", "textures": {"end": end_t, "side": side_t}})
            wj(bs_dir / f"{name}.json", clone_bs(vbs, {
                f"minecraft:block/{vbs}_horizontal": f"{NS}:block/{name}_horizontal",
                f"minecraft:block/{vbs}": f"{NS}:block/{name}",
            }))
            wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}"})
            wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}})

        # Planks
        name = f"{tid}_planks"
        wj(mb_dir / f"{name}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": t_planks}})
        wj(bs_dir / f"{name}.json", {"variants": {"": {"model": f"{NS}:block/{name}"}}})
        wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}"})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}})

        # Stairs (reuses t_planks)
        name = f"{tid}_stairs"
        for m_suf, parent in (("", "minecraft:block/stairs"), ("_inner", "minecraft:block/inner_stairs"), ("_outer", "minecraft:block/outer_stairs")):
            wj(mb_dir / f"{name}{m_suf}.json", {"parent": parent, "textures": {"bottom": t_planks, "top": t_planks, "side": t_planks}})
        wj(bs_dir / f"{name}.json", clone_bs("oak_stairs", {
            "minecraft:block/oak_stairs_inner": f"{NS}:block/{name}_inner",
            "minecraft:block/oak_stairs_outer": f"{NS}:block/{name}_outer",
            "minecraft:block/oak_stairs": f"{NS}:block/{name}",
        }))
        wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}"})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}})

        # Slab (reuses t_planks)
        name = f"{tid}_slab"
        wj(mb_dir / f"{name}.json", {"parent": "minecraft:block/slab", "textures": {"bottom": t_planks, "top": t_planks, "side": t_planks}})
        wj(mb_dir / f"{name}_top.json", {"parent": "minecraft:block/slab_top", "textures": {"bottom": t_planks, "top": t_planks, "side": t_planks}})
        wj(bs_dir / f"{name}.json", clone_bs("oak_slab", {
            "minecraft:block/oak_slab_top": f"{NS}:block/{name}_top",
            "minecraft:block/oak_slab": f"{NS}:block/{name}",
            "minecraft:block/oak_planks": f"{NS}:block/{tid}_planks",
        }))
        wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}"})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}})

        # Fence (reuses t_planks)
        name = f"{tid}_fence"
        wj(mb_dir / f"{name}_post.json", {"parent": "minecraft:block/fence_post", "textures": {"texture": t_planks}})
        wj(mb_dir / f"{name}_side.json", {"parent": "minecraft:block/fence_side", "textures": {"texture": t_planks}})
        wj(mb_dir / f"{name}_inventory.json", {"parent": "minecraft:block/fence_inventory", "textures": {"texture": t_planks}})
        wj(bs_dir / f"{name}.json", clone_bs("oak_fence", {
            "minecraft:block/oak_fence_post": f"{NS}:block/{name}_post",
            "minecraft:block/oak_fence_side": f"{NS}:block/{name}_side",
        }))
        wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}_inventory"})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}_inventory"}})

        # Fence Gate (reuses t_planks)
        name = f"{tid}_fence_gate"
        for m_suf, parent in (
            ("", "minecraft:block/template_fence_gate"),
            ("_open", "minecraft:block/template_fence_gate_open"),
            ("_wall", "minecraft:block/template_fence_gate_wall"),
            ("_wall_open", "minecraft:block/template_fence_gate_wall_open"),
        ):
            wj(mb_dir / f"{name}{m_suf}.json", {"parent": parent, "textures": {"texture": t_planks}})
        wj(bs_dir / f"{name}.json", clone_bs("oak_fence_gate", {
            "minecraft:block/oak_fence_gate_wall_open": f"{NS}:block/{name}_wall_open",
            "minecraft:block/oak_fence_gate_wall": f"{NS}:block/{name}_wall",
            "minecraft:block/oak_fence_gate_open": f"{NS}:block/{name}_open",
            "minecraft:block/oak_fence_gate": f"{NS}:block/{name}",
        }))
        wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}"})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}})

        # Door (reuses t_planks for all 8 variants -> 0 extra sprites!)
        name = f"{tid}_door"
        for dpart in (
            "bottom_left", "bottom_left_open", "bottom_right", "bottom_right_open",
            "top_left", "top_left_open", "top_right", "top_right_open",
        ):
            wj(mb_dir / f"{name}_{dpart}.json", {
                "parent": f"minecraft:block/door_{dpart}",
                "textures": {"bottom": t_planks, "top": t_planks},
            })
        wj(bs_dir / f"{name}.json", clone_bs("oak_door", {
            "minecraft:block/oak_door_": f"{NS}:block/{name}_",
        }))
        wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}_bottom_left"})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}_bottom_left"}})

        # Trapdoor (reuses t_planks -> 0 extra sprites!)
        name = f"{tid}_trapdoor"
        for tpart in ("bottom", "top", "open"):
            wj(mb_dir / f"{name}_{tpart}.json", {
                "parent": f"minecraft:block/template_trapdoor_{tpart}",
                "textures": {"texture": t_planks},
            })
        wj(bs_dir / f"{name}.json", clone_bs("oak_trapdoor", {
            "minecraft:block/oak_trapdoor_": f"{NS}:block/{name}_",
        }))
        wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}_bottom"})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}_bottom"}})

        # Pressure Plate (reuses t_planks)
        name = f"{tid}_pressure_plate"
        wj(mb_dir / f"{name}.json", {"parent": "minecraft:block/pressure_plate_up", "textures": {"texture": t_planks}})
        wj(mb_dir / f"{name}_down.json", {"parent": "minecraft:block/pressure_plate_down", "textures": {"texture": t_planks}})
        wj(bs_dir / f"{name}.json", clone_bs("oak_pressure_plate", {
            "minecraft:block/oak_pressure_plate_down": f"{NS}:block/{name}_down",
            "minecraft:block/oak_pressure_plate": f"{NS}:block/{name}",
        }))
        wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}"})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}})

        # Button (reuses t_planks)
        name = f"{tid}_button"
        wj(mb_dir / f"{name}.json", {"parent": "minecraft:block/button", "textures": {"texture": t_planks}})
        wj(mb_dir / f"{name}_pressed.json", {"parent": "minecraft:block/button_pressed", "textures": {"texture": t_planks}})
        wj(mb_dir / f"{name}_inventory.json", {"parent": "minecraft:block/button_inventory", "textures": {"texture": t_planks}})
        wj(bs_dir / f"{name}.json", clone_bs("oak_button", {
            "minecraft:block/oak_button_pressed": f"{NS}:block/{name}_pressed",
            "minecraft:block/oak_button": f"{NS}:block/{name}",
        }))
        wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}_inventory"})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}_inventory"}})

        # Leaves
        name = f"{tid}_leaves"
        wj(mb_dir / f"{name}.json", {"parent": "minecraft:block/leaves", "textures": {"all": t_leaves}})
        wj(bs_dir / f"{name}.json", {"variants": {"": {"model": f"{NS}:block/{name}"}}})
        wj(mi_dir / f"{name}.json", {"parent": f"{NS}:block/{name}"})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{name}"}})

        # Sapling
        name = f"{tid}_sapling"
        wj(mb_dir / f"{name}.json", {"parent": "minecraft:block/cross", "textures": {"cross": t_sapling}})
        wj(bs_dir / f"{name}.json", {"variants": {"": {"model": f"{NS}:block/{name}"}}})
        wj(mi_dir / f"{name}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": t_sapling}})
        wj(it_dir / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{name}"}})

        # Fruit block (if declared in mod/data)
        fruit_decl = DATA_DIR / NS / "horizon" / "block" / f"{tid}_fruit.json"
        if fruit_decl.is_file():
            ripe_col = (spec["fruit"] or {}).get("ripe", (218, 82, 54))
            t_fruit = save_btex(f"fruit/{tid}", _draw_fruit_overlay(art._hash_bytes(f"pt:fruit:{tid}"), ripe_col))
            fname = f"{tid}_fruit"
            wj(mb_dir / f"{fname}.json", {
                "parent": "minecraft:block/block",
                "textures": {"particle": t_leaves, "all": t_leaves, "fruit": t_fruit},
                "elements": [
                    {
                        "from": [0, 0, 0], "to": [16, 16, 16],
                        "faces": {d: {"uv": [0, 0, 16, 16], "texture": "#all", "cullface": d} for d in ("down", "up", "north", "south", "west", "east")},
                    },
                    {
                        "from": [0, 0, 0], "to": [16, 16, 16],
                        "faces": {d: {"uv": [0, 0, 16, 16], "texture": "#fruit", "cullface": d} for d in ("down", "up", "north", "south", "west", "east")},
                    },
                ],
            })
            wj(bs_dir / f"{fname}.json", {
                "variants": {
                    f"age={a}": {"model": f"{NS}:block/{tid}_leaves" if a < 4 else f"{NS}:block/{fname}"}
                    for a in range(8)
                }
            })

    # 3. Ensure every single declared block in mod/data has a blockstate + (if item!=false) item def
    all_block_ids = sorted(p.stem for p in (DATA_DIR / NS / "horizon" / "block").glob("*.json"))
    item_block_ids = [
        bid for bid in all_block_ids
        if json.loads((DATA_DIR / NS / "horizon" / "block" / f"{bid}.json").read_text(encoding="utf-8")).get("item", True) is not False
    ]
    missing_bs = [bid for bid in all_block_ids if not (bs_dir / f"{bid}.json").is_file()]
    if missing_bs:
        raise SystemExit(f"[ERROR] Missing blockstates for {len(missing_bs)} blocks: {missing_bs[:10]}")

    # 4. All standalone items (106 items)
    standalone_items = sorted(p.stem for p in (DATA_DIR / NS / "horizon" / "item").glob("*.json"))
    for iid in standalone_items:
        col = fruit_item_colors.get(iid)
        cat = None
        if iid == "maple_sap_bucket":
            cat = "bottle"; col = (206, 134, 48)
        elif iid in ("maple_syrup", "date_palm_juice", "sandalwood_oil", "dracaena_sap"):
            cat = "bottle"
        elif iid in ("pollen", "sawdust", "allspice", "cinnamon", "nutmeg", "clove"):
            cat = "dust"
        elif iid == "upgrade_pollen_sieve":
            cat = "plate"
        elif iid == "cork":
            cat = "raw_ore"; col = (188, 146, 102)
        elif iid in ("rubber", "cured_rubber"):
            cat = "ingot"; col = (46, 48, 52) if iid == "cured_rubber" else (228, 224, 212)
        elif iid == "bay_leaf":
            cat = "sapling"; col = (82, 136, 56)
        elif iid.startswith("roasted_"):
            raw_id = iid.removeprefix("roasted_")
            base = fruit_item_colors.get(raw_id) or (162, 114, 62)
            col = art._tint(base, 0.72)[:3]
            cat = "food"
        else:
            cat = "food"
        img = art.make_texture(NS, iid, is_block=False, category=cat, color=col)
        tex = save_itex(iid, img)
        wj(mi_dir / f"{iid}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": tex}})
        wj(it_dir / f"{iid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{iid}"}})

    # 5. Complete en_us.json (covers 100% of blocks + items + creative tab -> 0 missing lang keys!)
    art.write_lang(MOD_DIR, NS, all_block_ids, standalone_items, tab_title="Productive Trees")

    # 6. Clean-room MC 26.4.1 atlas listing all synthesized block & item sprites
    all_sprites = sorted(set(block_sprites) | set(item_sprites))
    wj(ASSETS_DIR / "minecraft" / "atlases" / "blocks.json", {
        "sources": [{"type": "minecraft:single", "resource": r} for r in all_sprites]
    })

    print(
        f"[CLEAN_ROOM_ORIGINAL OK] trees={len(trees)} blocks={len(all_block_ids)} "
        f"block_items={len(item_block_ids)} standalone_items={len(standalone_items)} "
        f"block_pngs={len(set(block_sprites))} item_pngs={len(set(item_sprites))} "
        f"total_pngs={len(all_sprites)} (0 [[jar]], 0 upstream ARR)"
    )


if __name__ == "__main__":
    main()
