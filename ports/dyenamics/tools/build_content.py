#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data for Dyenamics and wire client assets via [[jar]].

Asset policy: ARR_USE_JAR
- Zero upstream textures, models, sounds, blockstates, or lang files are copied into mod/assets/.
- Client assets are layered from the player's local dyenamics-1.21.1-3.5.0.jar via `use-jar`
  with `take = ["assets/dyenamics"]` (client-only external layer; servers/headless runs do not
  require the jar).
- All `data/` files (Horizon block/item/creative_tab declarations, 26.4.1 recipes, 26.4.1 loot
  tables, and tags) are generated clean-room by this script.
"""
from __future__ import annotations

import json
import os
import shutil
import subprocess
from pathlib import Path

CARGO_HORIZON_MOD = Path(
    "/home/dawn/Documents/Claude/occultism-port/.work/horizon-tool-target/release/cargo-horizon-mod"
)
PORTABLE_RUST_BIN = Path(
    "/home/dawn/.local/share/horizon-launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin"
)
SHARED_CARGO_HOME = Path("/home/dawn/Documents/Claude/occultism-port/.work/cargo-home")

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/dyenamics-1.21.1-3.5.0.jar")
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
    ("concrete_powder", "minecraft:white_concrete_powder", True),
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


def ensure_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" in manifest and 'id = "dyenamics"' in manifest:
        print("[ARR_USE_JAR] [[jar]] already wired in horizon-mod.toml")
        return
    if not JAR_PATH.is_file():
        print(f"[ARR_USE_JAR] WARNING: source jar not found at {JAR_PATH}; skipping use-jar")
        return
    env = os.environ.copy()
    env["PATH"] = f"{PORTABLE_RUST_BIN}:{env.get('PATH', '')}"
    env["CARGO_HOME"] = str(SHARED_CARGO_HOME)
    env["HORIZON_HOME"] = str(PORT_DIR / ".work" / "horizon-home")
    cmd = [
        str(CARGO_HORIZON_MOD),
        "horizon-mod",
        "use-jar",
        str(JAR_PATH),
        "--take",
        "assets/dyenamics",
        "--url",
        "https://mediafilez.forgecdn.net/files/9011/797/dyenamics-1.21.1-3.5.0.jar",
    ]
    res = subprocess.run(cmd, cwd=str(MOD_DIR), env=env, text=True, capture_output=True)
    if res.returncode != 0:
        raise RuntimeError(f"use-jar failed: {res.stderr or res.stdout}")
    print("[ARR_USE_JAR] Wired [[jar]] take=[assets/dyenamics] in horizon-mod.toml")


def generate_clean_room_assets() -> tuple[int, int]:
    """Generate clean-room MC 26.4.1 client definitions and atlas entries (zero copied PNGs).

    Fixes upstream 1.21.1 -> 26.4.1 incompatibilities:
    - Generates all 252 `assets/dyenamics/items/*.json` item definitions.
    - Replaces absent `minecraft:item/template_bed` + `minecraft:block/bed` with MC 26.4.1
      `minecraft:composite` bed item defs, `template_bed_head`/`template_bed_foot` models,
      and 8-variant `facing=*,part=*` blockstates using `dyenamics:block/<color>_wool`.
    - Replaces empty `template_shulker_box` / empty shulker block models with clean-room
      `cube_all` models using `dyenamics:block/<color>_shulker_box`.
    - Replaces empty `template_banner` item models with clean-room 3-element banner icons
      using `minecraft:block/oak_planks` and `dyenamics:block/<color>_wool`.
    - Writes `assets/minecraft/atlases/blocks.json` preserving vanilla base sources plus
      explicit `minecraft:single` entries for all Dyenamics block, bed, and shulker textures.
    """
    item_defs = 0
    model_overrides = 0
    block_tex_suffixes = [
        "candle",
        "candle_lit",
        "concrete",
        "concrete_powder",
        "glazed_terracotta",
        "shulker_box",
        "stained_glass",
        "stained_glass_pane_top",
        "terracotta",
        "wool",
    ]

    for color, _, _, _ in COLORS:
        wool_tex = f"dyenamics:block/{color}_wool"

        # Dye item def
        write_json(
            ASSETS_DIR / "dyenamics" / "items" / f"{color}_dye.json",
            {"model": {"type": "minecraft:model", "model": f"dyenamics:item/{color}_dye"}},
        )
        item_defs += 1

        # Clean-room shulker box block model (upstream model has no parent and no elements)
        write_json(
            ASSETS_DIR / "dyenamics" / "models" / "block" / f"{color}_shulker_box.json",
            {
                "parent": "minecraft:block/cube_all",
                "textures": {"all": f"dyenamics:block/{color}_shulker_box"},
            },
        )
        model_overrides += 1

        # Clean-room bed head/foot models & 8-variant blockstate (replaces absent minecraft:block/bed)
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
        model_overrides += 2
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

        # Clean-room standing banner icon model (replaces element-less template_banner)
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
                        "faces": {
                            "north": {"texture": "#wood"},
                            "south": {"texture": "#wood"},
                            "east": {"texture": "#wood"},
                            "west": {"texture": "#wood"},
                            "up": {"texture": "#wood"},
                            "down": {"texture": "#wood"},
                        },
                    },
                    {
                        "from": [2, 18, 7.25],
                        "to": [14, 19.5, 8.75],
                        "faces": {
                            "north": {"texture": "#wood"},
                            "south": {"texture": "#wood"},
                            "east": {"texture": "#wood"},
                            "west": {"texture": "#wood"},
                            "up": {"texture": "#wood"},
                            "down": {"texture": "#wood"},
                        },
                    },
                    {
                        "from": [2, 4, 8.75],
                        "to": [14, 19.25, 9.5],
                        "faces": {
                            "north": {"texture": "#wool"},
                            "south": {"texture": "#wool"},
                            "east": {"texture": "#wool"},
                            "west": {"texture": "#wool"},
                            "up": {"texture": "#wool"},
                            "down": {"texture": "#wool"},
                        },
                    },
                ],
            },
        )
        model_overrides += 1

        # Block-item definitions (13 block suffixes per color)
        for suffix, _, has_item in BLOCK_SPECS:
            if not has_item:
                continue
            out = ASSETS_DIR / "dyenamics" / "items" / f"{color}_{suffix}.json"
            if suffix == "shulker_box":
                payload = {
                    "model": {
                        "type": "minecraft:model",
                        "model": f"dyenamics:block/{color}_shulker_box",
                    }
                }
            elif suffix == "banner":
                payload = {
                    "model": {
                        "type": "minecraft:model",
                        "model": f"dyenamics:block/{color}_banner_icon",
                    }
                }
            elif suffix == "bed":
                payload = {
                    "model": {
                        "type": "minecraft:composite",
                        "models": [
                            {
                                "type": "minecraft:model",
                                "model": f"dyenamics:block/{color}_bed_head",
                            },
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
                }
            else:
                payload = {
                    "model": {
                        "type": "minecraft:model",
                        "model": f"dyenamics:item/{color}_{suffix}",
                    }
                }
            write_json(out, payload)
            item_defs += 1

    # Atlas definition preserving vanilla 26.4.1 sources + explicit single entries for all
    # dyenamics block, bed, and shulker textures referenced by models or entities.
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
        atlas_sources.append(
            {"type": "minecraft:single", "resource": f"dyenamics:entity/bed/{color}"}
        )
        atlas_sources.append(
            {"type": "minecraft:single", "resource": f"dyenamics:entity/shulker/{color}"}
        )
    write_json(ASSETS_DIR / "minecraft" / "atlases" / "blocks.json", {"sources": atlas_sources})
    return item_defs, model_overrides


def main() -> None:
    # Ensure ARR rule: never ship copied upstream assets; regenerate only clean-room JSON defs.
    if ASSETS_DIR.exists():
        for child in list(ASSETS_DIR.iterdir()):
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    # Clean data/ before regenerating so removed files never linger.
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    DATA_DIR.mkdir(parents=True, exist_ok=True)

    ensure_use_jar()
    blocks, items = generate_horizon_declarations()
    recipes = generate_recipes()
    loot = generate_loot_tables()
    tags = generate_tags()
    item_defs, model_overrides = generate_clean_room_assets()
    print(
        f"[dyenamics] generated blocks={blocks} dye_items={items} recipes={recipes} "
        f"loot_tables={loot} tags={tags} item_defs={item_defs} model_overrides={model_overrides} "
        f"atlas_entries=1 (ARR_USE_JAR clean-room JSON only)"
    )


if __name__ == "__main__":
    main()
