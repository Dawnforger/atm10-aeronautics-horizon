#!/usr/bin/env python3
"""Generate 100% standalone clean-room Horizon 26.4.1 data & original pixel art for Dyenamics.

Asset policy: CLEAN_ROOM_ORIGINAL
- Zero `[[jar]]` dependencies; zero upstream jar reads, copies, traces, or extractions.
- All 16x16 RGBA pixel-art PNGs, blockstates, models, MC 26.4.1 items/*.json, lang/en_us.json,
  and atlas definitions are synthesized deterministically via `scaffold/cleanroom_art.py`.
- All `data/` files (Horizon block/item/creative_tab declarations, 26.4.1 recipes, 26.4.1 loot
  tables, and tags) are generated clean-room by this script.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as ca

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
ASSETS_DIR = MOD_DIR / "assets"

# All 18 custom Dyenamics colors in exact upstream DyenamicDyeColor order (ids 16..=33).
# Tuple: (name, light_value, dye_recipe_kind, dye_recipe_args)
COLORS = [
    ("peach", 0, "shapeless", (["minecraft:orange_dye", "minecraft:white_dye"], 2)),
    ("aquamarine", 0, "shapeless", (["minecraft:cyan_dye", "minecraft:blue_dye"], 2)),
    ("fluorescent", 15, "shapeless", (["minecraft:yellow_dye", "minecraft:white_dye", "minecraft:glowstone_dust"], 3)),
    ("mint", 0, "shapeless", (["minecraft:green_dye", "minecraft:white_dye", "minecraft:white_dye"], 3)),
    ("maroon", 0, "shapeless", (["minecraft:red_dye", "minecraft:black_dye"], 2)),
    ("bubblegum", 0, "shapeless", (["minecraft:pink_dye", "minecraft:magenta_dye"], 2)),
    ("lavender", 0, "shapeless", (["minecraft:purple_dye", "minecraft:white_dye"], 2)),
    ("persimmon", 0, "shapeless", (["minecraft:orange_dye", "minecraft:red_dye"], 2)),
    ("cherenkov", 8, "shapeless", (["minecraft:light_blue_dye", "minecraft:blue_dye", "minecraft:glowstone_dust"], 3)),
    ("amber", 0, "shapeless", (["minecraft:orange_dye", "dyenamics:persimmon_dye"], 2)),
    ("honey", 0, "shapeless", (["minecraft:orange_dye", "minecraft:yellow_dye", "minecraft:honey_bottle"], 2)),
    ("ultramarine", 0, "smelting", ("minecraft:blue_dye", 1.0, 200)),
    ("spring_green", 0, "shapeless", (["minecraft:lime_dye", "dyenamics:mint_dye", "minecraft:glowstone_dust"], 2)),
    ("rose", 0, "shapeless", (["dyenamics:bubblegum_dye", "dyenamics:maroon_dye"], 3)),
    ("navy", 0, "shapeless", (["minecraft:black_dye", "minecraft:blue_dye"], 2)),
    ("icy_blue", 0, "shapeless", (["minecraft:white_dye", "minecraft:light_blue_dye"], 2)),
    ("wine", 0, "shapeless", (["minecraft:black_dye", "minecraft:purple_dye", "dyenamics:maroon_dye"], 2)),
    ("conifer", 0, "shapeless", (["minecraft:yellow_dye", "minecraft:lime_dye", "minecraft:light_gray_dye"], 3)),
]

# 15 block types per color (270 blocks total).
BLOCK_SPECS = [
    ("banner", "minecraft:white_banner", True),
    ("wall_banner", "minecraft:white_wall_banner", False),
    ("bed", "minecraft:white_bed", True),
    ("candle", "minecraft:white_candle", True),
    ("candle_cake", "minecraft:white_candle_cake", False),
    ("carpet", "minecraft:white_carpet", True),
    ("concrete", "minecraft:white_concrete", True),
    # Not white_concrete_powder, whose blocks set to white concrete whatever their own colour.
    ("concrete_powder", "minecraft:sand", True),
    ("glazed_terracotta", "minecraft:white_glazed_terracotta", True),
    ("rockwool", "minecraft:white_wool", True),
    ("shulker_box", "minecraft:white_shulker_box", True),
    ("stained_glass", "minecraft:white_stained_glass", True),
    ("stained_glass_pane", "minecraft:white_stained_glass_pane", True),
    ("terracotta", "minecraft:white_terracotta", True),
    ("wool", "minecraft:white_wool", True),
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def loot_self(block_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": block_id}],
            }
        ],
        "random_sequence": block_id.replace(":", ":blocks/", 1),
    }


def loot_silk_touch(block_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "condition": "minecraft:tool/can_silk_touch",
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": block_id,
                    }
                ],
            }
        ],
        "random_sequence": block_id.replace(":", ":blocks/", 1),
    }


def loot_bed(block_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": block_id,
                        "condition": {
                            "type": "minecraft:match_block",
                            "blocks": block_id,
                            "state": {"part": "head"},
                        },
                    }
                ],
            }
        ],
        "random_sequence": block_id.replace(":", ":blocks/", 1),
    }


def loot_candle(block_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": block_id,
                        "modifier": [
                            {
                                "type": "minecraft:set_count",
                                "count": 2,
                                "condition": {
                                    "type": "minecraft:match_block",
                                    "blocks": block_id,
                                    "state": {"candles": "2"},
                                },
                            },
                            {
                                "type": "minecraft:set_count",
                                "count": 3,
                                "condition": {
                                    "type": "minecraft:match_block",
                                    "blocks": block_id,
                                    "state": {"candles": "3"},
                                },
                            },
                            {
                                "type": "minecraft:set_count",
                                "count": 4,
                                "condition": {
                                    "type": "minecraft:match_block",
                                    "blocks": block_id,
                                    "state": {"candles": "4"},
                                },
                            },
                            {"type": "minecraft:explosion_decay"},
                        ],
                    }
                ],
            }
        ],
        "random_sequence": block_id.replace(":", ":blocks/", 1),
    }


def loot_candle_cake(block_id: str, candle_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [{"type": "minecraft:item", "name": candle_id}],
            }
        ],
        "random_sequence": block_id.replace(":", ":blocks/", 1),
    }


def loot_banner(block_id: str, drop_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": drop_id,
                        "modifier": {
                            "type": "minecraft:copy_components",
                            "source": "block_entity",
                            "include": [
                                "minecraft:custom_name",
                                "minecraft:item_name",
                                "minecraft:tooltip_display",
                                "minecraft:banner_patterns",
                                "minecraft:rarity",
                            ],
                        },
                    }
                ],
            }
        ],
        "random_sequence": block_id.replace(":", ":blocks/", 1),
    }


def loot_shulker_box(block_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": block_id,
                        "modifier": {
                            "type": "minecraft:copy_components",
                            "source": "block_entity",
                            "include": [
                                "minecraft:custom_name",
                                "minecraft:container",
                                "minecraft:lock",
                                "minecraft:container_loot",
                            ],
                        },
                    }
                ],
            }
        ],
        "random_sequence": block_id.replace(":", ":blocks/", 1),
    }


def generate_horizon_declarations() -> tuple[int, int]:
    block_count = 0
    item_count = 0
    tab_items: list[str] = []

    for color, light, _, _ in COLORS:
        # Dye item
        write_json(
            DATA_DIR / "dyenamics" / "horizon" / "item" / f"{color}_dye.json",
            {"template": "minecraft:white_dye"},
        )
        item_count += 1
        tab_items.append(f"dyenamics:{color}_dye")

    for suffix, template, has_item in BLOCK_SPECS:
        for color, light, _, _ in COLORS:
            decl: dict = {"template": template, "item": has_item}
            if suffix == "banner":
                decl["wall_block"] = f"dyenamics:{color}_wall_banner"
            props: dict = {}
            if suffix == "rockwool":
                props["hardness"] = 2.0
                props["explosion_resistance"] = 6.0
                props["sounds"] = "minecraft:white_wool"
            if light > 0:
                if suffix == "candle":
                    if light >= 12:
                        props["light"] = light
                    else:
                        # BlockInit lambda 18: max(light_value, lit ? 3 * candles : 0)
                        values = {}
                        for n in range(1, 5):
                            v = max(light, 3 * n)
                            if v != light:
                                values[f"{n},true"] = v
                        decl["state_light"] = {
                            "properties": ["candles", "lit"],
                            "values": values,
                            "default": light,
                        }
                else:
                    # BlockInit lambda 20 (candle_cake) and all other blocks emit light always
                    props["light"] = light
            if props:
                decl["properties"] = props
            write_json(
                DATA_DIR / "dyenamics" / "horizon" / "block" / f"{color}_{suffix}.json",
                decl,
            )
            block_count += 1
            if has_item:
                tab_items.append(f"dyenamics:{color}_{suffix}")

    write_json(
        DATA_DIR / "dyenamics" / "horizon" / "creative_tab" / "dyenamics.json",
        {
            "title": "Dyenamics",
            "icon": "dyenamics:peach_dye",
            "items": tab_items,
        },
    )
    return block_count, item_count


def generate_recipes() -> int:
    count = 0
    rdir = DATA_DIR / "dyenamics" / "recipe"

    for color, _, dye_kind, dye_args in COLORS:
        dye_id = f"dyenamics:{color}_dye"
        if dye_kind == "shapeless":
            ings, out_count = dye_args
            write_json(
                rdir / f"{color}_dye.json",
                {
                    "type": "minecraft:crafting_shapeless",
                    "group": f"{color}_dye",
                    "ingredients": ings,
                    "result": {"id": dye_id, "count": out_count},
                },
            )
        else:
            ing, xp, time = dye_args
            write_json(
                rdir / f"{color}_dye.json",
                {
                    "type": "minecraft:smelting",
                    "ingredient": ing,
                    "experience": xp,
                    "cookingtime": time,
                    "result": {"id": dye_id, "count": 1},
                },
            )
        count += 1

        # Wool
        write_json(
            rdir / f"{color}_wool.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "building",
                "group": "wool",
                "ingredients": [dye_id, "#minecraft:wool"],
                "result": {"id": f"dyenamics:{color}_wool", "count": 1},
            },
        )
        # Carpet from wool
        write_json(
            rdir / f"{color}_carpet.json",
            {
                "type": "minecraft:crafting_shaped",
                "group": "carpet",
                "pattern": ["##"],
                "key": {"#": f"dyenamics:{color}_wool"},
                "result": {"id": f"dyenamics:{color}_carpet", "count": 3},
            },
        )
        # Dye carpet
        write_json(
            rdir / f"dye_{color}_carpet.json",
            {
                "type": "minecraft:crafting_shapeless",
                "group": "carpet",
                "ingredients": ["#minecraft:wool_carpets", dye_id],
                "result": {"id": f"dyenamics:{color}_carpet", "count": 1},
            },
        )
        # Terracotta
        write_json(
            rdir / f"{color}_terracotta.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "building",
                "group": "stained_terracotta",
                "pattern": ["###", "#D#", "###"],
                "key": {"#": "minecraft:terracotta", "D": dye_id},
                "result": {"id": f"dyenamics:{color}_terracotta", "count": 8},
            },
        )
        # Glazed terracotta (smelting)
        write_json(
            rdir / f"{color}_glazed_terracotta.json",
            {
                "type": "minecraft:smelting",
                "category": "blocks",
                "ingredient": f"dyenamics:{color}_terracotta",
                "experience": 0.1,
                "cookingtime": 200,
                "result": {"id": f"dyenamics:{color}_glazed_terracotta", "count": 1},
            },
        )
        # Concrete powder
        write_json(
            rdir / f"{color}_concrete_powder.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "building",
                "group": "concrete_powder",
                "ingredients": [
                    dye_id,
                    "minecraft:sand",
                    "minecraft:sand",
                    "minecraft:sand",
                    "minecraft:sand",
                    "minecraft:gravel",
                    "minecraft:gravel",
                    "minecraft:gravel",
                    "minecraft:gravel",
                ],
                "result": {"id": f"dyenamics:{color}_concrete_powder", "count": 8},
            },
        )
        # Stained glass
        write_json(
            rdir / f"{color}_stained_glass.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "building",
                "group": "stained_glass",
                "pattern": ["###", "#D#", "###"],
                "key": {"#": "minecraft:glass", "D": dye_id},
                "result": {"id": f"dyenamics:{color}_stained_glass", "count": 8},
            },
        )
        # Stained glass pane from stained glass
        write_json(
            rdir / f"{color}_stained_glass_pane.json",
            {
                "type": "minecraft:crafting_shaped",
                "group": "stained_glass",
                "pattern": ["###", "###"],
                "key": {"#": f"dyenamics:{color}_stained_glass"},
                "result": {"id": f"dyenamics:{color}_stained_glass_pane", "count": 16},
            },
        )
        # Stained glass pane from glass pane
        write_json(
            rdir / f"{color}_stained_glass_pane_from_glass_pane.json",
            {
                "type": "minecraft:crafting_shaped",
                "group": "stained_glass_pane",
                "pattern": ["###", "#D#", "###"],
                "key": {"#": "minecraft:glass_pane", "D": dye_id},
                "result": {"id": f"dyenamics:{color}_stained_glass_pane", "count": 8},
            },
        )
        # Bed from wool + planks
        write_json(
            rdir / f"{color}_bed.json",
            {
                "type": "minecraft:crafting_shaped",
                "group": "bed",
                "pattern": ["###", "XXX"],
                "key": {"#": f"dyenamics:{color}_wool", "X": "#minecraft:planks"},
                "result": {"id": f"dyenamics:{color}_bed", "count": 1},
            },
        )
        # Bed from any bed + dye
        write_json(
            rdir / f"{color}_bed_from_white_bed.json",
            {
                "type": "minecraft:crafting_shapeless",
                "group": "dyed_bed",
                "ingredients": ["#minecraft:beds", dye_id],
                "result": {"id": f"dyenamics:{color}_bed", "count": 1},
            },
        )
        # Banner
        write_json(
            rdir / f"{color}_banner.json",
            {
                "type": "minecraft:crafting_shaped",
                "group": "banner",
                "pattern": ["###", "###", " | "],
                "key": {"#": f"dyenamics:{color}_wool", "|": "minecraft:stick"},
                "result": {"id": f"dyenamics:{color}_banner", "count": 1},
            },
        )
        # Candle
        write_json(
            rdir / f"{color}_candle.json",
            {
                "type": "minecraft:crafting_shapeless",
                "group": "dyed_candle",
                "ingredients": ["minecraft:candle", dye_id],
                "result": {"id": f"dyenamics:{color}_candle", "count": 1},
            },
        )
        count += 13

    # 3 custom crafting serializer recipes
    write_json(rdir / "armor_coloring.json", {"type": "dyenamics:armor_coloring"})
    write_json(rdir / "firework_star.json", {"type": "dyenamics:firework_star"})
    write_json(rdir / "shulker_box.json", {"type": "dyenamics:shulker_box_coloring"})
    count += 3
    return count


def generate_loot_tables() -> int:
    count = 0
    ldir = DATA_DIR / "dyenamics" / "loot_table" / "blocks"
    for suffix, _, _ in BLOCK_SPECS:
        for color, _, _, _ in COLORS:
            bid = f"dyenamics:{color}_{suffix}"
            if suffix in ("stained_glass", "stained_glass_pane"):
                table = loot_silk_touch(bid)
            elif suffix == "bed":
                table = loot_bed(bid)
            elif suffix == "candle":
                table = loot_candle(bid)
            elif suffix == "candle_cake":
                table = loot_candle_cake(bid, f"dyenamics:{color}_candle")
            elif suffix == "banner":
                table = loot_banner(bid, bid)
            elif suffix == "wall_banner":
                table = loot_banner(bid, f"dyenamics:{color}_banner")
            elif suffix == "shulker_box":
                table = loot_shulker_box(bid)
            else:
                table = loot_self(bid)
            write_json(ldir / f"{color}_{suffix}.json", table)
            count += 1
    return count


def generate_tags() -> int:
    color_names = [c[0] for c in COLORS]
    count = 0

    def write_tag(ns: str, kind: str, name: str, values: list[str]) -> None:
        nonlocal count
        write_json(
            DATA_DIR / ns / "tags" / kind / f"{name}.json",
            {"replace": False, "values": values},
        )
        count += 1

    # Vanilla block tags
    write_tag("minecraft", "block", "wool", [f"dyenamics:{c}_wool" for c in color_names])
    write_tag("minecraft", "block", "wool_carpets", [f"dyenamics:{c}_carpet" for c in color_names])
    write_tag("minecraft", "block", "terracotta", [f"dyenamics:{c}_terracotta" for c in color_names])
    write_tag("minecraft", "block", "concrete_powder", [f"dyenamics:{c}_concrete_powder" for c in color_names])
    write_tag("minecraft", "block", "impermeable", [f"dyenamics:{c}_stained_glass" for c in color_names])
    write_tag(
        "minecraft",
        "block",
        "banners",
        [f"dyenamics:{c}_banner" for c in color_names] + [f"dyenamics:{c}_wall_banner" for c in color_names],
    )
    write_tag("minecraft", "block", "beds", [f"dyenamics:{c}_bed" for c in color_names])
    write_tag("minecraft", "block", "candles", [f"dyenamics:{c}_candle" for c in color_names])
    write_tag("minecraft", "block", "candle_cakes", [f"dyenamics:{c}_candle_cake" for c in color_names])
    write_tag("minecraft", "block", "shulker_boxes", [f"dyenamics:{c}_shulker_box" for c in color_names])
    write_tag(
        "minecraft",
        "block",
        "mineable/pickaxe",
        [f"dyenamics:{c}_concrete" for c in color_names]
        + [f"dyenamics:{c}_terracotta" for c in color_names]
        + [f"dyenamics:{c}_glazed_terracotta" for c in color_names]
        + [f"dyenamics:{c}_shulker_box" for c in color_names],
    )
    write_tag(
        "minecraft",
        "block",
        "mineable/shovel",
        [f"dyenamics:{c}_concrete_powder" for c in color_names],
    )

    # Vanilla item tags
    write_tag("minecraft", "item", "wool", [f"dyenamics:{c}_wool" for c in color_names])
    write_tag("minecraft", "item", "wool_carpets", [f"dyenamics:{c}_carpet" for c in color_names])
    write_tag("minecraft", "item", "terracotta", [f"dyenamics:{c}_terracotta" for c in color_names])
    write_tag("minecraft", "item", "banners", [f"dyenamics:{c}_banner" for c in color_names])
    write_tag("minecraft", "item", "beds", [f"dyenamics:{c}_bed" for c in color_names])
    write_tag("minecraft", "item", "candles", [f"dyenamics:{c}_candle" for c in color_names])

    # Dyenamics item tags (shulker_boxes includes all 17 vanilla + 18 dyenamics matching upstream)
    vanilla_shulker_colors = [
        "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
        "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
    ]
    write_tag("dyenamics", "item", "dyes", [f"dyenamics:{c}_dye" for c in color_names])
    write_tag(
        "dyenamics",
        "item",
        "shulker_boxes",
        ["minecraft:shulker_box"]
        + [f"minecraft:{vc}_shulker_box" for vc in vanilla_shulker_colors]
        + [f"dyenamics:{c}_shulker_box" for c in color_names],
    )

    # Common (`c`) block and item tags for cross-mod compatibility
    # (never claimed in horizon-mod.toml namespaces!)
    write_tag("c", "block", "concretes", [f"dyenamics:{c}_concrete" for c in color_names])
    write_tag("c", "block", "glass_blocks", [f"dyenamics:{c}_stained_glass" for c in color_names])
    write_tag("c", "block", "glass_blocks/tinted", [f"dyenamics:{c}_stained_glass" for c in color_names])
    write_tag("c", "block", "glass_panes", [f"dyenamics:{c}_stained_glass_pane" for c in color_names])
    write_tag("c", "block", "glazed_terracottas", [f"dyenamics:{c}_glazed_terracotta" for c in color_names])
    for c in color_names:
        write_tag("c", "block", f"glass/{c}", [f"dyenamics:{c}_stained_glass"])
        write_tag("c", "block", f"glass_panes/{c}", [f"dyenamics:{c}_stained_glass_pane"])

    write_tag("c", "item", "concretes", [f"dyenamics:{c}_concrete" for c in color_names])
    write_tag("c", "item", "concrete_powders", [f"dyenamics:{c}_concrete_powder" for c in color_names])
    write_tag("c", "item", "dyes", [f"dyenamics:{c}_dye" for c in color_names])
    write_tag("c", "item", "glass_blocks", [f"dyenamics:{c}_stained_glass" for c in color_names])
    write_tag("c", "item", "glass_blocks/tinted", [f"dyenamics:{c}_stained_glass" for c in color_names])
    write_tag("c", "item", "glass_panes", [f"dyenamics:{c}_stained_glass_pane" for c in color_names])
    write_tag("c", "item", "glazed_terracottas", [f"dyenamics:{c}_glazed_terracotta" for c in color_names])
    for c in color_names:
        write_tag("c", "item", f"dyes/{c}", [f"dyenamics:{c}_dye"])
        write_tag("c", "item", f"glass/{c}", [f"dyenamics:{c}_stained_glass"])
        write_tag("c", "item", f"glass_panes/{c}", [f"dyenamics:{c}_stained_glass_pane"])

    return count


def _make_rockwool(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    """Dense insulated mineral-wool cross-hatch distinct from soft wool."""
    img = ca._block_wool(seed, col)
    px = img.load()
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[x, y] = ca._tint(col, 0.72)
            elif (x % 4 == 0 and y % 2 == 0) or (y % 4 == 0 and x % 2 == 1):
                px[x, y] = ca._tint(col, 0.80)
            elif (x + y) % 8 == 0:
                px[x, y] = ca._tint(col, 1.08)
    return img


def _make_terracotta(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    """Warm matte baked-clay surface."""
    clay = ca._shift_hue(col, 0.0, -0.22, -0.10)
    clay = (
        ca._clamp(clay[0] * 0.72 + 150 * 0.28),
        ca._clamp(clay[1] * 0.72 + 94 * 0.28),
        ca._clamp(clay[2] * 0.72 + 68 * 0.28),
    )
    return ca._block_stone(seed, clay)


def _make_glazed_terracotta(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    """Original crisp geometric ceramic tile motif (tiles seamlessly when rotated)."""
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    dark = ca._tint(col, 0.56)
    mid = ca._tint(col, 0.96)
    hi = ca._tint(col, 1.24, 18)
    accent = ca._tint(ca._shift_hue(col, 0.08, 0.12, 0.14), 1.05)
    trim = (232, 230, 222, 255)
    for y in range(16):
        for x in range(16):
            d = x + y
            m = abs(x - y)
            if x == 0 or y == 0 or x == 15 or y == 15:
                px[x, y] = dark
            elif d in (15, 16) or m == 0:
                px[x, y] = trim
            elif d < 7:
                px[x, y] = accent if d in (3, 4) else hi
            elif d > 23:
                px[x, y] = hi if d in (26, 27) else dark
            elif (x - 7.5) ** 2 + (y - 7.5) ** 2 <= 18:
                px[x, y] = hi if (x + y) % 2 == 0 else accent
            else:
                n = (ca._noise(seed, x, y) - 0.5) * 0.08
                px[x, y] = ca._tint(col, 0.94 + n) if ((x // 2 + y // 2) % 2 == 0) else mid
    return img


def _make_concrete(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    """Smooth matte architectural concrete with subtle micro-grain."""
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            n = (ca._noise(seed, x, y) - 0.5) * 0.08
            px[x, y] = ca._tint(col, 0.94 + n)
    return img


def _make_concrete_powder(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    """Granular speckled concrete powder."""
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            n = ca._noise(seed, x, y)
            if n > 0.84:
                px[x, y] = ca._tint(col, 1.20, 14)
            elif n < 0.16:
                px[x, y] = ca._tint(col, 0.68)
            else:
                px[x, y] = ca._tint(col, 0.86 + n * 0.28)
    return img


def _make_shulker_box(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    """Banded shell texture with crisp lid seam and subtle corner bevels."""
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            n = (ca._noise(seed, x, y) - 0.5) * 0.08
            if x in (0, 15) or y in (0, 15):
                mul = 0.62
            elif y == 7:
                mul = 0.50  # lid seam
            elif y == 8:
                mul = 1.16  # lip highlight
            elif y in (6, 9) and x in (7, 8):
                mul = 0.44  # latch
            elif x in (1, 14) or y in (1, 14):
                mul = 1.12 if (x == 1 or y == 1) else 0.78
            else:
                mul = 0.96 + (0.04 if y < 7 else -0.04) + n
            px[x, y] = ca._tint(col, mul)
    return img


def _make_candle_block(seed: bytes, col: tuple[int, int, int]) -> Image.Image:
    """Smooth wax texture with subtle vertical drip highlights."""
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            n = (ca._noise(seed, x, y) - 0.5) * 0.06
            if y < 2:
                mul = 1.18 + n  # warm wax rim
            elif y == 2 and x % 4 == 1:
                mul = 1.12
            elif x in (0, 15) or y == 15:
                mul = 0.78
            else:
                mul = 0.96 + (0.06 if x in (2, 3, 6, 7) else 0.0) + n
            px[x, y] = ca._tint(col, mul)
    return img


def _make_candle_item(col: tuple[int, int, int]) -> Image.Image:
    """Crisp original 16x16 wax candle item sprite."""
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    outline = ca._outline(col)
    hi = ca._tint(col, 1.24, 16)
    mid = ca._tint(col, 1.0)
    sh = ca._tint(col, 0.74)
    # Wick
    d.rectangle([7, 2, 8, 4], fill=(42, 38, 36, 255))
    # Candle body
    d.rectangle([5, 5, 10, 13], fill=outline)
    d.rectangle([6, 6, 9, 12], fill=mid)
    d.rectangle([6, 6, 7, 11], fill=hi)
    d.rectangle([9, 7, 9, 12], fill=sh)
    # Wax drip & base rim
    img.putpixel((6, 5), hi)
    img.putpixel((7, 5), hi)
    img.putpixel((8, 5), mid)
    img.putpixel((8, 6), hi)
    d.rectangle([6, 12, 9, 12], fill=sh)
    return img


def _bs_pane(post: str, side: str, side_alt: str, noside: str, noside_alt: str) -> dict:
    return {
        "multipart": [
            {"apply": {"model": post}},
            {"when": {"north": "true"}, "apply": {"model": side}},
            {"when": {"east": "true"}, "apply": {"model": side, "y": 90}},
            {"when": {"south": "true"}, "apply": {"model": side_alt}},
            {"when": {"west": "true"}, "apply": {"model": side_alt, "y": 90}},
            {"when": {"north": "false"}, "apply": {"model": noside}},
            {"when": {"east": "false"}, "apply": {"model": noside_alt}},
            {"when": {"south": "false"}, "apply": {"model": noside_alt, "y": 90}},
            {"when": {"west": "false"}, "apply": {"model": noside, "y": 270}},
        ]
    }


def _candle_elem(x: float, z: float, h: float, lit: bool) -> list[dict]:
    elems = [
        {
            "from": [x, 0, z],
            "to": [x + 2, h, z + 2],
            "faces": {
                "down": {"texture": "#candle", "cullface": "down"},
                "up": {"texture": "#candle"},
                "north": {"texture": "#candle"},
                "south": {"texture": "#candle"},
                "west": {"texture": "#candle"},
                "east": {"texture": "#candle"},
            },
        },
        {
            "from": [x + 0.75, h, z + 0.75],
            "to": [x + 1.25, h + 1.0, z + 1.25],
            "faces": {
                "up": {"texture": "#flame" if lit else "#candle"},
                "north": {"texture": "#flame" if lit else "#candle"},
                "south": {"texture": "#flame" if lit else "#candle"},
                "west": {"texture": "#flame" if lit else "#candle"},
                "east": {"texture": "#flame" if lit else "#candle"},
            },
        },
    ]
    if lit:
        elems.append(
            {
                "from": [x + 0.5, h + 0.8, z + 0.5],
                "to": [x + 1.5, h + 2.2, z + 1.5],
                "faces": {
                    "up": {"texture": "#flame"},
                    "down": {"texture": "#flame"},
                    "north": {"texture": "#flame"},
                    "south": {"texture": "#flame"},
                    "west": {"texture": "#flame"},
                    "east": {"texture": "#flame"},
                },
            }
        )
    return elems


def generate_clean_room_assets() -> tuple[int, int, int, int]:
    """Generate 100% standalone clean-room PNGs, blockstates, models, items/*.json, and lang."""
    block_pngs = 0
    item_pngs = 0
    item_defs = 0
    models_written = 0
    lang: dict[str, str] = {
        "itemGroup.dyenamics.dyenamics": "Dyenamics",
        "itemGroup.dyenamics": "Dyenamics",
    }

    block_tex_suffixes = [
        "wool",
        "rockwool",
        "terracotta",
        "glazed_terracotta",
        "concrete",
        "concrete_powder",
        "stained_glass",
        "shulker_box",
        "candle",
    ]

    for color, _, _, _ in COLORS:
        col = ca.COLOR_PALETTE[color]
        wool_tex = f"dyenamics:block/{color}_wool"
        rockwool_tex = f"dyenamics:block/{color}_rockwool"
        terra_tex = f"dyenamics:block/{color}_terracotta"
        glazed_tex = f"dyenamics:block/{color}_glazed_terracotta"
        conc_tex = f"dyenamics:block/{color}_concrete"
        powder_tex = f"dyenamics:block/{color}_concrete_powder"
        glass_tex = f"dyenamics:block/{color}_stained_glass"
        shulker_tex = f"dyenamics:block/{color}_shulker_box"
        candle_tex = f"dyenamics:block/{color}_candle"

        # 9 clean-room block PNGs per color (162 total in block atlas)
        btex_dir = ASSETS_DIR / "dyenamics" / "textures" / "block"
        ca.save_png(ca.make_texture("dyenamics", f"{color}_wool", is_block=True, category="wool", color=col), btex_dir / f"{color}_wool.png")
        ca.save_png(_make_rockwool(ca._hash_bytes(f"dyenamics:{color}_rockwool"), col), btex_dir / f"{color}_rockwool.png")
        ca.save_png(_make_terracotta(ca._hash_bytes(f"dyenamics:{color}_terracotta"), col), btex_dir / f"{color}_terracotta.png")
        ca.save_png(_make_glazed_terracotta(ca._hash_bytes(f"dyenamics:{color}_glazed_terracotta"), col), btex_dir / f"{color}_glazed_terracotta.png")
        ca.save_png(_make_concrete(ca._hash_bytes(f"dyenamics:{color}_concrete"), col), btex_dir / f"{color}_concrete.png")
        ca.save_png(_make_concrete_powder(ca._hash_bytes(f"dyenamics:{color}_concrete_powder"), col), btex_dir / f"{color}_concrete_powder.png")
        ca.save_png(ca.make_texture("dyenamics", f"{color}_stained_glass", is_block=True, category="glass", color=col), btex_dir / f"{color}_stained_glass.png")
        ca.save_png(_make_shulker_box(ca._hash_bytes(f"dyenamics:{color}_shulker_box"), col), btex_dir / f"{color}_shulker_box.png")
        ca.save_png(_make_candle_block(ca._hash_bytes(f"dyenamics:{color}_candle"), col), btex_dir / f"{color}_candle.png")
        block_pngs += 9

        # 2 clean-room item PNGs per color (36 total in item atlas)
        itex_dir = ASSETS_DIR / "dyenamics" / "textures" / "item"
        ca.save_png(ca.make_texture("dyenamics", f"{color}_dye", is_block=False, category="dust", color=col), itex_dir / f"{color}_dye.png")
        ca.save_png(_make_candle_item(col), itex_dir / f"{color}_candle.png")
        item_pngs += 2

        # Dye item model + item def + lang
        write_json(
            ASSETS_DIR / "dyenamics" / "models" / "item" / f"{color}_dye.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": f"dyenamics:item/{color}_dye"}},
        )
        models_written += 1
        write_json(
            ASSETS_DIR / "dyenamics" / "items" / f"{color}_dye.json",
            {"model": {"type": "minecraft:model", "model": f"dyenamics:item/{color}_dye"}},
        )
        item_defs += 1
        lang[f"item.dyenamics.{color}_dye"] = ca.title_case_id(f"{color}_dye")

        # Full cube blocks (wool, rockwool, terracotta, concrete, concrete_powder, stained_glass, shulker_box)
        for suffix, tex in (
            ("wool", wool_tex),
            ("rockwool", rockwool_tex),
            ("terracotta", terra_tex),
            ("concrete", conc_tex),
            ("concrete_powder", powder_tex),
            ("stained_glass", glass_tex),
            ("shulker_box", shulker_tex),
        ):
            write_json(
                ASSETS_DIR / "dyenamics" / "models" / "block" / f"{color}_{suffix}.json",
                {"parent": "minecraft:block/cube_all", "textures": {"all": tex}},
            )
            models_written += 1
            write_json(
                ASSETS_DIR / "dyenamics" / "blockstates" / f"{color}_{suffix}.json",
                {"variants": {"": {"model": f"dyenamics:block/{color}_{suffix}"}}},
            )
            write_json(
                ASSETS_DIR / "dyenamics" / "items" / f"{color}_{suffix}.json",
                {"model": {"type": "minecraft:model", "model": f"dyenamics:block/{color}_{suffix}"}},
            )
            item_defs += 1
            lang[f"block.dyenamics.{color}_{suffix}"] = ca.title_case_id(f"{color}_{suffix}")

        # Glazed terracotta (directional facing=north/east/south/west)
        write_json(
            ASSETS_DIR / "dyenamics" / "models" / "block" / f"{color}_glazed_terracotta.json",
            {"parent": "minecraft:block/template_glazed_terracotta", "textures": {"pattern": glazed_tex}},
        )
        models_written += 1
        write_json(
            ASSETS_DIR / "dyenamics" / "blockstates" / f"{color}_glazed_terracotta.json",
            {
                "variants": {
                    "facing=east": {"model": f"dyenamics:block/{color}_glazed_terracotta", "y": 90},
                    "facing=north": {"model": f"dyenamics:block/{color}_glazed_terracotta"},
                    "facing=south": {"model": f"dyenamics:block/{color}_glazed_terracotta", "y": 180},
                    "facing=west": {"model": f"dyenamics:block/{color}_glazed_terracotta", "y": 270},
                }
            },
        )
        write_json(
            ASSETS_DIR / "dyenamics" / "items" / f"{color}_glazed_terracotta.json",
            {"model": {"type": "minecraft:model", "model": f"dyenamics:block/{color}_glazed_terracotta"}},
        )
        item_defs += 1
        lang[f"block.dyenamics.{color}_glazed_terracotta"] = ca.title_case_id(f"{color}_glazed_terracotta")

        # Carpet (reuses wool_tex)
        write_json(
            ASSETS_DIR / "dyenamics" / "models" / "block" / f"{color}_carpet.json",
            {"parent": "minecraft:block/carpet", "textures": {"wool": wool_tex}},
        )
        models_written += 1
        write_json(
            ASSETS_DIR / "dyenamics" / "blockstates" / f"{color}_carpet.json",
            {"variants": {"": {"model": f"dyenamics:block/{color}_carpet"}}},
        )
        write_json(
            ASSETS_DIR / "dyenamics" / "items" / f"{color}_carpet.json",
            {"model": {"type": "minecraft:model", "model": f"dyenamics:block/{color}_carpet"}},
        )
        item_defs += 1
        lang[f"block.dyenamics.{color}_carpet"] = ca.title_case_id(f"{color}_carpet")

        # Stained glass pane (reuses glass_tex!)
        pane_tex = {"pane": glass_tex, "edge": glass_tex}
        for part, parent, tmap in (
            ("post", "minecraft:block/template_glass_pane_post", pane_tex),
            ("side", "minecraft:block/template_glass_pane_side", pane_tex),
            ("side_alt", "minecraft:block/template_glass_pane_side_alt", pane_tex),
            ("noside", "minecraft:block/template_glass_pane_noside", {"pane": glass_tex}),
            ("noside_alt", "minecraft:block/template_glass_pane_noside_alt", {"pane": glass_tex}),
        ):
            write_json(
                ASSETS_DIR / "dyenamics" / "models" / "block" / f"{color}_stained_glass_pane_{part}.json",
                {"parent": parent, "textures": tmap},
            )
            models_written += 1
        write_json(
            ASSETS_DIR / "dyenamics" / "blockstates" / f"{color}_stained_glass_pane.json",
            _bs_pane(
                f"dyenamics:block/{color}_stained_glass_pane_post",
                f"dyenamics:block/{color}_stained_glass_pane_side",
                f"dyenamics:block/{color}_stained_glass_pane_side_alt",
                f"dyenamics:block/{color}_stained_glass_pane_noside",
                f"dyenamics:block/{color}_stained_glass_pane_noside_alt",
            ),
        )
        write_json(
            ASSETS_DIR / "dyenamics" / "models" / "item" / f"{color}_stained_glass_pane.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": glass_tex}},
        )
        models_written += 1
        write_json(
            ASSETS_DIR / "dyenamics" / "items" / f"{color}_stained_glass_pane.json",
            {"model": {"type": "minecraft:model", "model": f"dyenamics:item/{color}_stained_glass_pane"}},
        )
        item_defs += 1
        lang[f"block.dyenamics.{color}_stained_glass_pane"] = ca.title_case_id(f"{color}_stained_glass_pane")

        # Bed head/foot models & 8-variant blockstate (reuses wool_tex)
        write_json(
            ASSETS_DIR / "dyenamics" / "models" / "block" / f"{color}_bed_head.json",
            {
                "parent": "minecraft:block/template_bed_head",
                "textures": {
                    "particle": wool_tex,
                    "east": wool_tex,
                    "west": wool_tex,
                    "up": wool_tex,
                },
            },
        )
        write_json(
            ASSETS_DIR / "dyenamics" / "models" / "block" / f"{color}_bed_foot.json",
            {
                "parent": "minecraft:block/template_bed_foot",
                "textures": {
                    "particle": wool_tex,
                    "south": wool_tex,
                    "east": wool_tex,
                    "west": wool_tex,
                    "up": wool_tex,
                },
            },
        )
        models_written += 2
        write_json(
            ASSETS_DIR / "dyenamics" / "blockstates" / f"{color}_bed.json",
            {
                "variants": {
                    "facing=east,part=foot": {"model": f"dyenamics:block/{color}_bed_foot", "y": 90},
                    "facing=east,part=head": {"model": f"dyenamics:block/{color}_bed_head", "y": 90},
                    "facing=north,part=foot": {"model": f"dyenamics:block/{color}_bed_foot"},
                    "facing=north,part=head": {"model": f"dyenamics:block/{color}_bed_head"},
                    "facing=south,part=foot": {"model": f"dyenamics:block/{color}_bed_foot", "y": 180},
                    "facing=south,part=head": {"model": f"dyenamics:block/{color}_bed_head", "y": 180},
                    "facing=west,part=foot": {"model": f"dyenamics:block/{color}_bed_foot", "y": 270},
                    "facing=west,part=head": {"model": f"dyenamics:block/{color}_bed_head", "y": 270},
                }
            },
        )
        write_json(
            ASSETS_DIR / "dyenamics" / "items" / f"{color}_bed.json",
            {
                "model": {
                    "type": "minecraft:composite",
                    "models": [
                        {"type": "minecraft:model", "model": f"dyenamics:block/{color}_bed_head"},
                        {
                            "type": "minecraft:model",
                            "model": f"dyenamics:block/{color}_bed_foot",
                            "transformation": {
                                "left_rotation": [0.0, 0.0, 0.0, 1.0],
                                "right_rotation": [0.0, 0.0, 0.0, 1.0],
                                "scale": [1.0, 1.0, 1.0],
                                "translation": [0.0, 0.0, 1.0],
                            },
                        },
                    ],
                }
            },
        )
        item_defs += 1
        lang[f"block.dyenamics.{color}_bed"] = ca.title_case_id(f"{color}_bed")

        # Standing banner + wall banner (reuses wool_tex)
        write_json(
            ASSETS_DIR / "dyenamics" / "models" / "block" / f"{color}_banner_icon.json",
            {
                "textures": {
                    "particle": wool_tex,
                    "wool": wool_tex,
                    "wood": "minecraft:block/oak_planks",
                },
                "gui_light": "front",
                "display": {
                    "gui": {"rotation": [20, 150, 0], "translation": [0, -1, 0], "scale": [0.65, 0.65, 0.65]},
                    "thirdperson_righthand": {"rotation": [0, 90, 0], "translation": [0, 2, 0.5], "scale": [0.375, 0.375, 0.375]},
                    "firstperson_righthand": {"rotation": [0, 180, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
                    "ground": {"rotation": [0, 0, 0], "translation": [0, 2, 0], "scale": [0.35, 0.35, 0.35]},
                    "fixed": {"rotation": [0, 180, 0], "translation": [0, -1, 0], "scale": [0.55, 0.55, 0.55]},
                },
                "elements": [
                    {
                        "from": [7.25, 0, 7.25],
                        "to": [8.75, 20, 8.75],
                        "faces": {f: {"texture": "#wood"} for f in ("north", "south", "east", "west", "up", "down")},
                    },
                    {
                        "from": [2, 18, 7.25],
                        "to": [14, 19.5, 8.75],
                        "faces": {f: {"texture": "#wood"} for f in ("north", "south", "east", "west", "up", "down")},
                    },
                    {
                        "from": [2, 4, 8.75],
                        "to": [14, 19.25, 9.5],
                        "faces": {f: {"texture": "#wool"} for f in ("north", "south", "east", "west", "up", "down")},
                    },
                ],
            },
        )
        write_json(
            ASSETS_DIR / "dyenamics" / "models" / "block" / f"{color}_wall_banner.json",
            {
                "textures": {
                    "particle": wool_tex,
                    "wool": wool_tex,
                    "wood": "minecraft:block/oak_planks",
                },
                "elements": [
                    {
                        "from": [2, 13, 14],
                        "to": [14, 14.5, 16],
                        "faces": {f: {"texture": "#wood"} for f in ("north", "south", "east", "west", "up", "down")},
                    },
                    {
                        "from": [2, -2, 14.25],
                        "to": [14, 13.5, 15.0],
                        "faces": {f: {"texture": "#wool"} for f in ("north", "south", "east", "west", "up", "down")},
                    },
                ],
            },
        )
        models_written += 2
        write_json(
            ASSETS_DIR / "dyenamics" / "blockstates" / f"{color}_banner.json",
            {
                "variants": {
                    f"rotation={rot}": {
                        "model": f"dyenamics:block/{color}_banner_icon",
                        **({"y": ((rot * 90) // 4) % 360} if rot in (4, 8, 12) else ({"y": 90} if 2 <= rot < 6 else ({"y": 180} if 6 <= rot < 10 else ({"y": 270} if 10 <= rot < 14 else {})))),
                    }
                    for rot in range(16)
                }
            },
        )
        write_json(
            ASSETS_DIR / "dyenamics" / "blockstates" / f"{color}_wall_banner.json",
            {
                "variants": {
                    "facing=north": {"model": f"dyenamics:block/{color}_wall_banner"},
                    "facing=east": {"model": f"dyenamics:block/{color}_wall_banner", "y": 90},
                    "facing=south": {"model": f"dyenamics:block/{color}_wall_banner", "y": 180},
                    "facing=west": {"model": f"dyenamics:block/{color}_wall_banner", "y": 270},
                }
            },
        )
        write_json(
            ASSETS_DIR / "dyenamics" / "items" / f"{color}_banner.json",
            {"model": {"type": "minecraft:model", "model": f"dyenamics:block/{color}_banner_icon"}},
        )
        item_defs += 1
        lang[f"block.dyenamics.{color}_banner"] = ca.title_case_id(f"{color}_banner")
        lang[f"block.dyenamics.{color}_wall_banner"] = ca.title_case_id(f"{color}_wall_banner")

        # Candle (1..4, lit=false/true) + candle item sprite
        candle_layouts = {
            1: [(7.0, 7.0, 6.0)],
            2: [(5.0, 7.0, 6.0), (8.0, 6.0, 5.0)],
            3: [(5.0, 6.0, 6.0), (8.0, 5.0, 5.0), (6.0, 9.0, 3.0)],
            4: [(5.0, 5.0, 6.0), (8.0, 5.0, 5.0), (5.0, 8.0, 3.0), (8.0, 8.0, 6.0)],
        }
        candle_variants: dict[str, dict] = {}
        for count in (1, 2, 3, 4):
            for lit in (False, True):
                lit_s = "true" if lit else "false"
                mname = f"{color}_candle_{count}{'_lit' if lit else ''}"
                elems = []
                for cx, cz, ch in candle_layouts[count]:
                    elems.extend(_candle_elem(cx, cz, ch, lit))
                write_json(
                    ASSETS_DIR / "dyenamics" / "models" / "block" / f"{mname}.json",
                    {
                        "textures": {
                            "candle": candle_tex,
                            "flame": "minecraft:block/glowstone",
                            "particle": candle_tex,
                        },
                        "elements": elems,
                    },
                )
                models_written += 1
                candle_variants[f"candles={count},lit={lit_s}"] = {"model": f"dyenamics:block/{mname}"}
        write_json(
            ASSETS_DIR / "dyenamics" / "blockstates" / f"{color}_candle.json",
            {"variants": candle_variants},
        )
        write_json(
            ASSETS_DIR / "dyenamics" / "models" / "item" / f"{color}_candle.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": f"dyenamics:item/{color}_candle"}},
        )
        models_written += 1
        write_json(
            ASSETS_DIR / "dyenamics" / "items" / f"{color}_candle.json",
            {"model": {"type": "minecraft:model", "model": f"dyenamics:item/{color}_candle"}},
        )
        item_defs += 1
        lang[f"block.dyenamics.{color}_candle"] = ca.title_case_id(f"{color}_candle")

        # Candle cake (lit=false/true)
        cake_variants: dict[str, dict] = {}
        for lit in (False, True):
            lit_s = "true" if lit else "false"
            mname = f"{color}_candle_cake{'_lit' if lit else ''}"
            elems = [
                {
                    "from": [1, 0, 1],
                    "to": [15, 8, 15],
                    "faces": {
                        "down": {"texture": "#bottom", "cullface": "down"},
                        "up": {"texture": "#top"},
                        "north": {"texture": "#side"},
                        "south": {"texture": "#side"},
                        "west": {"texture": "#side"},
                        "east": {"texture": "#side"},
                    },
                }
            ]
            # Place candle centered atop cake (y=8..14)
            for e in _candle_elem(7.0, 7.0, 6.0, lit):
                e = {
                    "from": [e["from"][0], e["from"][1] + 8.0, e["from"][2]],
                    "to": [e["to"][0], e["to"][1] + 8.0, e["to"][2]],
                    "faces": {k: v for k, v in e["faces"].items() if k != "down" or lit},
                }
                elems.append(e)
            write_json(
                ASSETS_DIR / "dyenamics" / "models" / "block" / f"{mname}.json",
                {
                    "textures": {
                        "particle": "minecraft:block/cake_side",
                        "bottom": "minecraft:block/cake_bottom",
                        "top": "minecraft:block/cake_top",
                        "side": "minecraft:block/cake_side",
                        "candle": candle_tex,
                        "flame": "minecraft:block/glowstone",
                    },
                    "elements": elems,
                },
            )
            models_written += 1
            cake_variants[f"lit={lit_s}"] = {"model": f"dyenamics:block/{mname}"}
        write_json(
            ASSETS_DIR / "dyenamics" / "blockstates" / f"{color}_candle_cake.json",
            {"variants": cake_variants},
        )
        lang[f"block.dyenamics.{color}_candle_cake"] = ca.title_case_id(f"{color}_candle_cake")

    write_json(ASSETS_DIR / "dyenamics" / "lang" / "en_us.json", lang)

    # Atlas definition preserving vanilla 26.4.1 sources + explicit single entries for ONLY
    # the 162 clean-room dyenamics block PNGs (zero dead entity/unused entries).
    atlas_sources: list[dict] = [
        {"type": "minecraft:directory", "prefix": "block/", "source": "block"},
        {"type": "minecraft:directory", "prefix": "entity/conduit/", "source": "entity/conduit"},
        {"type": "minecraft:single", "resource": "minecraft:entity/bell/bell_body"},
        {"type": "minecraft:single", "resource": "minecraft:entity/enchantment/enchanting_table_book"},
    ]
    for color, _, _, _ in COLORS:
        for tex_suf in block_tex_suffixes:
            atlas_sources.append(
                {"type": "minecraft:single", "resource": f"dyenamics:block/{color}_{tex_suf}"}
            )
    write_json(ASSETS_DIR / "minecraft" / "atlases" / "blocks.json", {"sources": atlas_sources})
    return block_pngs, item_pngs, item_defs, models_written


def main() -> None:
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    DATA_DIR.mkdir(parents=True, exist_ok=True)

    blocks, items = generate_horizon_declarations()
    recipes = generate_recipes()
    loot = generate_loot_tables()
    tags = generate_tags()
    block_pngs, item_pngs, item_defs, models = generate_clean_room_assets()
    print(
        f"[dyenamics] CLEAN_ROOM_ORIGINAL blocks={blocks} dye_items={items} recipes={recipes} "
        f"loot_tables={loot} tags={tags} block_pngs={block_pngs} item_pngs={item_pngs} "
        f"models={models} item_defs={item_defs} (zero [[jar]])"
    )


if __name__ == "__main__":
    main()
