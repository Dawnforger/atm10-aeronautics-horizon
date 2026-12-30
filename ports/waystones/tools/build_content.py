#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content declarations, recipes, loot tables, and tags for Waystones.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Generates clean-room Horizon 26.4.1 declarations (`data/waystones/horizon/{block,item}/`),
  recipes (`data/waystones/recipe/`), loot tables (`data/waystones/loot_table/blocks/`),
  tags (`data/waystones/tags/`, `data/minecraft/tags/`, `data/c/tags/`),
  and 26.4.1 item model definition pointers (`assets/waystones/items/`).
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar --take assets/waystones`
  with `HORIZON_HOME` pointed at `.work/horizon-home` so `~/.local/share/horizon/` is never modified.
"""
from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/waystones-neoforge-1.21.1-21.1.46.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "waystones"
ASSET_POLICY = "ARR_USE_JAR"

# Exact catalog matching Waystones 21.1.46 (44 blocks + 13 standalone items)
WAYSTONE_VARIANTS: list[tuple[str, str, str]] = [
    # (block_id, sound_block_id, crafting_block_id)
    ("waystone", "minecraft:stone_bricks", "minecraft:stone_bricks"),
    ("sandy_waystone", "minecraft:sandstone", "minecraft:chiseled_sandstone"),
    ("mossy_waystone", "minecraft:mossy_stone_bricks", "minecraft:mossy_stone_bricks"),
    ("deepslate_waystone", "minecraft:deepslate_bricks", "minecraft:deepslate"),
    ("blackstone_waystone", "minecraft:polished_blackstone_bricks", "minecraft:blackstone"),
    ("end_stone_waystone", "minecraft:end_stone_bricks", "minecraft:end_stone_bricks"),
    ("red_nether_bricks_waystone", "minecraft:red_nether_bricks", "minecraft:red_nether_bricks"),
    ("purpur_waystone", "minecraft:purpur_block", "minecraft:purpur_block"),
    ("prismarine_waystone", "minecraft:prismarine_bricks", "minecraft:prismarine"),
    ("mud_bricks_waystone", "minecraft:mud_bricks", "minecraft:mud_bricks"),
]

SHARESTONE_COLORS: list[str] = [
    "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
]

PORTSTONE_COLORS: list[str] = [
    "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
]

STANDALONE_ITEMS: list[tuple[str, str, int, dict | None]] = [
    # (item_id, vanilla_template, max_stack_size, extra_components)
    ("blank_scroll", "minecraft:paper", 16, None),
    ("return_scroll", "minecraft:paper", 16, None),
    ("bound_scroll", "minecraft:paper", 16, None),
    ("warp_scroll", "minecraft:paper", 16, None),
    ("portal_scroll", "minecraft:paper", 16, None),
    ("warp_stone", "minecraft:ender_pearl", 1, {"minecraft:max_damage": 128}),
    ("warp_dust", "minecraft:amethyst_shard", 64, None),
    ("dormant_shard", "minecraft:flint", 16, None),
    ("attuned_shard", "minecraft:amethyst_shard", 1, None),
    ("deepslate_shard", "minecraft:flint", 16, None),
    ("crumbling_attuned_shard", "minecraft:amethyst_shard", 1, None),
    ("twinbound_feather", "minecraft:feather", 1, None),
    ("epitaph", "minecraft:paper", 16, None),
]

FACING_VALUES = ["north", "east", "south", "west"]
HALF_VALUES = ["lower", "upper"]
WARP_PLATE_STATUSES = [
    "empty", "idle", "attuning", "locked", "redstone_disabled", "warping", "warping_invalid",
]


def clean_generated() -> None:
    for sub in ("data", "assets"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)


def write_block_decl(name: str, data: dict) -> None:
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{name}.json", data)


def write_item_decl(name: str, data: dict) -> None:
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{name}.json", data)


def write_item_model_pointer(name: str, model_id: str) -> None:
    """Write a clean-room 26.4.1 item model-definition pointer (no copied jar assets)."""
    cc.write_json(
        MOD_DIR / "assets" / NS / "items" / f"{name}.json",
        {"model": {"type": "minecraft:model", "model": model_id}},
    )


def write_recipe(name: str, data: dict) -> None:
    cc.write_json(MOD_DIR / "data" / NS / "recipe" / f"{name}.json", data)


def write_block_loot_table(name: str, *, require_lower_half: bool) -> None:
    if require_lower_half:
        cond = {
            "type": "minecraft:all_of",
            "terms": [
                {
                    "type": "minecraft:match_block",
                    "blocks": f"{NS}:{name}",
                    "state": {"half": "lower"},
                },
                {"type": "minecraft:survives_explosion"},
            ],
        }
    else:
        cond = {"type": "minecraft:survives_explosion"}
    cc.write_json(
        MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{name}.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": cond,
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                }
            ],
            "random_sequence": f"{NS}:blocks/{name}",
        },
    )


def write_tag(namespace: str, kind: str, name: str, values: list[str]) -> None:
    cc.write_json(
        MOD_DIR / "data" / namespace / "tags" / kind / f"{name}.json",
        {"replace": False, "values": values},
    )


def build_blocks() -> tuple[list[str], list[str], list[str], list[str]]:
    waystones: list[str] = []
    sharestones: list[str] = []
    portstones: list[str] = []
    all_mineable: list[str] = []

    two_part_props = {
        "facing": {"type": "enum", "values": FACING_VALUES},
        "half": {"type": "enum", "values": HALF_VALUES},
    }

    for block_id, sound_block, _ in WAYSTONE_VARIANTS:
        write_block_decl(block_id, {
            "template": "minecraft:glass",
            "item": True,
            "properties": {
                "hardness": 5.0,
                "explosion_resistance": 2000.0,
                "sounds": sound_block,
                "requires_tool": True,
                "occludes": False,
            },
            "state_properties": two_part_props,
            "default_state": {"facing": "north", "half": "lower"},
        })
        write_block_loot_table(block_id, require_lower_half=True)
        write_item_model_pointer(block_id, f"{NS}:item/{block_id}")
        full = f"{NS}:{block_id}"
        waystones.append(full)
        all_mineable.append(full)

    for color in SHARESTONE_COLORS:
        block_id = f"{color}_sharestone"
        write_block_decl(block_id, {
            "template": "minecraft:glass",
            "item": True,
            "properties": {
                "hardness": 5.0,
                "explosion_resistance": 2000.0,
                "sounds": "minecraft:stone_bricks",
                "requires_tool": True,
                "occludes": False,
            },
            "state_properties": two_part_props,
            "default_state": {"facing": "north", "half": "lower"},
        })
        write_block_loot_table(block_id, require_lower_half=True)
        write_item_model_pointer(block_id, f"{NS}:item/{block_id}")
        full = f"{NS}:{block_id}"
        sharestones.append(full)
        all_mineable.append(full)

    for color in PORTSTONE_COLORS:
        block_id = f"{color}_portstone"
        write_block_decl(block_id, {
            "template": "minecraft:glass",
            "item": True,
            "properties": {
                "hardness": 5.0,
                "explosion_resistance": 2000.0,
                "sounds": "minecraft:polished_andesite",
                "requires_tool": True,
                "occludes": False,
            },
            "state_properties": two_part_props,
            "default_state": {"facing": "north", "half": "lower"},
        })
        write_block_loot_table(block_id, require_lower_half=True)
        write_item_model_pointer(block_id, f"{NS}:item/{block_id}")
        full = f"{NS}:{block_id}"
        portstones.append(full)
        all_mineable.append(full)

    # Warp plate (thin floor pad)
    write_block_decl("warp_plate", {
        "template": "minecraft:glass",
        "item": True,
        "properties": {
            "hardness": 5.0,
            "explosion_resistance": 2000.0,
            "sounds": "minecraft:stone_bricks",
            "requires_tool": True,
            "occludes": False,
        },
        "shapes": {"default": [[0, 0, 0, 1, 0.125, 1]]},
        "state_properties": {
            "status": {"type": "enum", "values": WARP_PLATE_STATUSES},
        },
        "default_state": {"status": "empty"},
    })
    write_block_loot_table("warp_plate", require_lower_half=False)
    write_item_model_pointer("warp_plate", f"{NS}:item/warp_plate")
    all_mineable.append(f"{NS}:warp_plate")

    # Warp portal (walk-through, unbreakable, light-emitting)
    write_block_decl("warp_portal", {
        "template": "minecraft:glass",
        "item": False,
        "properties": {
            "hardness": -1.0,
            "explosion_resistance": 3600000.0,
            "light": 11,
            "sounds": "minecraft:amethyst_block",
            "requires_tool": False,
            "occludes": False,
        },
        "shapes": {"default": [[0.25, 0, 0.25, 0.75, 1, 0.75]]},
        "collision_shapes": {"default": []},
        "state_properties": two_part_props,
        "default_state": {"facing": "north", "half": "lower"},
    })

    # Fleeting memorial (spawned on death when carrying Epitaph)
    write_block_decl("fleeting_memorial", {
        "template": "minecraft:glass",
        "item": False,
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 6.0,
            "light": 7,
            "sounds": "minecraft:deepslate_bricks",
            "requires_tool": True,
            "occludes": False,
        },
        "state_properties": {
            "facing": {"type": "enum", "values": FACING_VALUES},
        },
        "default_state": {"facing": "north"},
    })
    all_mineable.append(f"{NS}:fleeting_memorial")

    return waystones, sharestones, portstones, all_mineable


def build_items() -> None:
    for item_id, template, max_stack, comps in STANDALONE_ITEMS:
        decl: dict = {"template": template, "max_stack_size": max_stack}
        if comps:
            decl["components"] = comps
        write_item_decl(item_id, decl)
        write_item_model_pointer(item_id, f"{NS}:item/{item_id}")


def build_recipes() -> int:
    count = 0
    # 10 waystone variants
    for block_id, _, stone_item in WAYSTONE_VARIANTS:
        write_recipe(block_id, {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {"O": "minecraft:obsidian", "S": stone_item, "W": f"{NS}:warp_stone"},
            "pattern": [" S ", "SWS", "OOO"],
            "result": {"id": f"{NS}:{block_id}", "count": 1},
        })
        count += 1

    # 2 extra mossy waystone conversions
    for suffix, ing in [("from_moss_blocks", "minecraft:moss_block"), ("from_vines", "minecraft:vine")]:
        write_recipe(f"mossy_waystone_{suffix}", {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:waystone", ing, ing, ing],
            "result": {"id": f"{NS}:mossy_waystone", "count": 1},
        })
        count += 1

    # 15 dyed sharestones
    for color in SHARESTONE_COLORS:
        write_recipe(f"{color}_sharestone", {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "D": f"minecraft:{color}_dye",
                "O": "minecraft:obsidian",
                "S": "minecraft:stone_bricks",
                "W": f"{NS}:warp_stone",
            },
            "pattern": ["SSS", "DWD", "OOO"],
            "result": {"id": f"{NS}:{color}_sharestone", "count": 1},
        })
        count += 1

    # 16 dyed portstones
    for color in PORTSTONE_COLORS:
        write_recipe(f"{color}_portstone", {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "B": "minecraft:polished_andesite",
                "D": f"minecraft:{color}_dye",
                "S": "minecraft:stone_bricks",
                "W": f"{NS}:warp_stone",
            },
            "pattern": ["DSD", "SWS", "BBB"],
            "result": {"id": f"{NS}:{color}_portstone", "count": 1},
        })
        count += 1

    # Core item & utility recipes (clean-room Horizon 26.4.1 format using vanilla item ids)
    shaped = [
        ("warp_stone", "misc", {"D": "minecraft:amethyst_shard", "E": "minecraft:ender_pearl", "G": "minecraft:emerald"}, ["DED", "EGE", "DED"], f"{NS}:warp_stone", 1),
        ("warp_plate", "misc", {"F": f"{NS}:dormant_shard", "S": "minecraft:stone_bricks", "W": f"{NS}:warp_dust"}, ["SWS", "WFW", "SWS"], f"{NS}:warp_plate", 1),
        ("blank_scroll", "misc", {"F": "minecraft:feather", "G": "minecraft:gold_nugget", "P": "minecraft:paper"}, ["GFG", "PPP"], f"{NS}:blank_scroll", 3),
        ("return_scroll", "misc", {"E": "minecraft:ink_sac", "G": "minecraft:gold_nugget", "P": "minecraft:paper"}, ["GEG", "PPP"], f"{NS}:return_scroll", 3),
        ("warp_scroll", "misc", {"D": "minecraft:ink_sac", "E": "minecraft:ender_pearl", "G": "minecraft:gold_nugget", "P": "minecraft:paper"}, ["GDG", "GEG", "PPP"], f"{NS}:warp_scroll", 3),
        ("portal_scroll", "misc", {"E": "minecraft:ender_pearl", "I": "minecraft:ink_sac", "P": "minecraft:paper", "S": "minecraft:amethyst_shard"}, ["SIS", "SES", "PPP"], f"{NS}:portal_scroll", 3),
        ("epitaph", "equipment", {"A": "minecraft:amethyst_shard", "D": "minecraft:deepslate", "G": "minecraft:gold_nugget"}, ["GGG", "ADA", "GGG"], f"{NS}:epitaph", 1),
    ]
    for name, cat, key, pattern, out_id, out_count in shaped:
        write_recipe(name, {
            "type": "minecraft:crafting_shaped",
            "category": cat,
            "key": key,
            "pattern": pattern,
            "result": {"id": out_id, "count": out_count},
        })
        count += 1

    shapeless = [
        ("warp_dust", "misc", ["minecraft:ender_pearl", "minecraft:amethyst_shard"], f"{NS}:warp_dust", 4),
        ("dormant_shard", "misc", [f"{NS}:warp_dust", f"{NS}:warp_dust", "minecraft:flint"], f"{NS}:dormant_shard", 1),
        ("deepslate_shard", "misc", ["minecraft:deepslate", "minecraft:flint"], f"{NS}:deepslate_shard", 1),
        ("twinbound_feather", "equipment", ["minecraft:feather", "minecraft:amethyst_shard", "minecraft:gold_nugget", "minecraft:ink_sac"], f"{NS}:twinbound_feather", 1),
    ]
    for name, cat, ings, out_id, out_count in shapeless:
        write_recipe(name, {
            "type": "minecraft:crafting_shapeless",
            "category": cat,
            "ingredients": ings,
            "result": {"id": out_id, "count": out_count},
        })
        count += 1

    return count


def build_tags(
    waystones: list[str],
    sharestones: list[str],
    portstones: list[str],
    all_mineable: list[str],
) -> None:
    write_tag(NS, "block", "waystones", waystones)
    write_tag(NS, "block", "sharestones", sharestones)
    write_tag(NS, "block", "portstones", portstones)
    write_tag(
        NS,
        "block",
        "is_teleport_target",
        waystones + sharestones + portstones + [f"{NS}:warp_plate", f"{NS}:warp_portal", f"{NS}:fleeting_memorial"],
    )
    write_tag("minecraft", "block", "mineable/pickaxe", all_mineable)
    write_tag("c", "block", "relocation_not_supported", all_mineable)

    write_tag(NS, "item", "waystones", waystones)
    write_tag(NS, "item", "sharestones", sharestones)
    write_tag(NS, "item", "return_scrolls", [f"{NS}:return_scroll"])
    write_tag(NS, "item", "bound_scrolls", [f"{NS}:bound_scroll"])
    write_tag(NS, "item", "warp_scrolls", [f"{NS}:warp_scroll"])
    write_tag(NS, "item", "portal_scrolls", [f"{NS}:portal_scroll"])
    write_tag(
        NS,
        "item",
        "scrolls",
        [f"{NS}:blank_scroll", f"{NS}:return_scroll", f"{NS}:bound_scroll", f"{NS}:warp_scroll", f"{NS}:portal_scroll"],
    )
    write_tag(NS, "item", "warp_stones", [f"{NS}:warp_stone"])
    write_tag(NS, "item", "warp_shards", [f"{NS}:dormant_shard", f"{NS}:attuned_shard", f"{NS}:deepslate_shard", f"{NS}:crumbling_attuned_shard"])
    write_tag(NS, "item", "single_use_warp_shards", [f"{NS}:crumbling_attuned_shard"])
    write_tag("minecraft", "item", "enchantable/durability", [f"{NS}:warp_stone"])
    write_tag(
        NS,
        "item",
        "warp_modifiers",
        [
            "minecraft:blaze_powder",
            "minecraft:poisonous_potato",
            "minecraft:ink_sac",
            "minecraft:milk_bucket",
            "minecraft:honey_block",
            "minecraft:diamond",
            "minecraft:feather",
            "minecraft:magma_cream",
            "minecraft:wither_rose",
            "minecraft:quartz",
            "minecraft:spider_eye",
            "minecraft:redstone_torch",
        ],
    )
    write_tag(NS, "item", "warp_modifiers/redstone_sensitive", ["minecraft:redstone_torch"])


BLOCK_ATLAS_TEXTURES: list[str] = [
    "waystones:block/andesite_waystone",
    "waystones:block/blackstone_waystone",
    "waystones:block/chiseled_sandstone_waystone",
    "waystones:block/deepslate_waystone",
    "waystones:block/end_stone_waystone",
    "waystones:block/fleeting_memorial",
    "waystones:block/moss_template",
    "waystones:block/mossy_andesite_waystone",
    "waystones:block/mud_bricks_waystone",
    "waystones:block/portstone_runes",
    "waystones:block/prismarine_waystone",
    "waystones:block/purpur_waystone",
    "waystones:block/red_nether_bricks_waystone",
    "waystones:block/sharestone_runes",
    "waystones:block/warp_plate",
    "waystones:block/warp_plate_base",
    "waystones:block/warp_plate_inner",
    "waystones:block/warp_plate_lock",
    "waystones:block/warp_plate_runes",
    "waystones:block/warp_portal",
    "waystones:block/warp_stone",
    "waystones:block/waystone_runes",
    "waystones:item/attuned_shard",
    "waystones:item/blank_scroll",
    "waystones:item/bound_scroll",
    "waystones:item/crumbling_attuned_shard",
    "waystones:item/deepslate_shard",
    "waystones:item/dormant_shard",
    "waystones:item/epitaph",
    "waystones:item/portal_scroll",
    "waystones:item/return_scroll",
    "waystones:item/twinbound_feather",
    "waystones:item/warp_dust",
    "waystones:item/warp_scroll",
    "waystones:item/warp_stone",
]


def build_block_atlas() -> None:
    """Write clean-room atlas source declarations listing all texture IDs (no jar bytes copied)."""
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": [{"type": "minecraft:single", "resource": tex} for tex in BLOCK_ATLAS_TEXTURES]},
    )


def build_recipe_advancements() -> int:
    """Generate clean-room MC 26.4.1 recipe-unlock advancements from our generated recipes."""
    import json

    rec_dir = MOD_DIR / "data" / NS / "recipe"
    count = 0
    for rec_path in sorted(rec_dir.glob("*.json")):
        rec = json.loads(rec_path.read_text(encoding="utf-8"))
        name = rec_path.stem
        rec_id = f"{NS}:{name}"
        if rec.get("type") == "minecraft:crafting_shaped":
            raw_ings = list((rec.get("key") or {}).values())
        else:
            raw_ings = list(rec.get("ingredients") or [])
        unlock_item = next(
            (i for i in raw_ings if isinstance(i, str) and i.startswith(f"{NS}:")),
            next((i for i in raw_ings if isinstance(i, str) and not i.startswith("#")), "minecraft:stone"),
        )
        crit_name = f"has_{unlock_item.split(':', 1)[-1]}"
        cc.write_json(
            MOD_DIR / "data" / NS / "advancement" / "recipes" / "misc" / f"{name}.json",
            {
                "parent": "minecraft:recipes/root",
                "criteria": {
                    crit_name: {
                        "conditions": {"items": [{"items": unlock_item}]},
                        "trigger": "minecraft:inventory_changed",
                    },
                    "has_the_recipe": {
                        "conditions": {"recipes": [rec_id]},
                        "trigger": "minecraft:recipe_unlocked",
                    },
                },
                "requirements": [["has_the_recipe", crit_name]],
                "rewards": {"recipes": [rec_id]},
            },
        )
        count += 1
    return count


def wire_use_jar() -> None:
    """Wire the local jar as a client-only [[jar]] asset layer (never touching ~/.local/share/horizon/)."""
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" in manifest and "assets/waystones" in manifest:
        print("[ARR] [[jar]] layer already configured in horizon-mod.toml")
        return
    if not JAR_PATH.exists():
        print(f"[ARR] Jar not found at {JAR_PATH}; skipping use-jar staging")
        return
    horizon_home = PORT_DIR / ".work" / "horizon-home"
    horizon_home.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env["PATH"] = f"{cc.PORTABLE_RUST_BIN}:{env.get('PATH', '')}"
    env["CARGO_HOME"] = str(cc.SHARED_CARGO_HOME)
    env["HORIZON_HOME"] = str(horizon_home)
    cmd = [str(cc.CARGO_HORIZON_MOD), "horizon-mod", "use-jar", str(JAR_PATH), "--take", "assets/waystones"]
    res = subprocess.run(cmd, cwd=str(MOD_DIR), env=env, text=True, capture_output=True)
    if res.returncode != 0:
        raise RuntimeError(f"use-jar failed: {res.stderr or res.stdout}")
    print(f"[ARR] Wired client-only [[jar]] layer (assets/waystones) via HORIZON_HOME={horizon_home}")


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    clean_generated()
    waystones, sharestones, portstones, all_mineable = build_blocks()
    build_items()
    recipe_count = build_recipes()
    build_tags(waystones, sharestones, portstones, all_mineable)
    build_block_atlas()
    adv_count = build_recipe_advancements()
    wire_use_jar()
    print(
        f"[ARR] Generated clean-room content: "
        f"blocks={len(waystones) + len(sharestones) + len(portstones) + 3}, "
        f"standalone_items={len(STANDALONE_ITEMS)}, "
        f"recipes={recipe_count}, "
        f"advancements={adv_count}, "
        f"atlas_textures={len(BLOCK_ATLAS_TEXTURES)}, "
        f"loot_tables={len(waystones) + len(sharestones) + len(portstones) + 1}, "
        f"item_model_pointers={len(waystones) + len(sharestones) + len(portstones) + 1 + len(STANDALONE_ITEMS)}"
    )


if __name__ == "__main__":
    main()
