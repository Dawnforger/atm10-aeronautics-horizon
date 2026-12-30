#!/usr/bin/env python3
"""Clean-room content generator for AllTheOres (`alltheores`) on Horizon 26.4.1.

Asset policy: ARR_USE_JAR.
  - NEVER copies upstream textures, models, blockstates, sounds, or lang files into
    `mod/assets/` or `.hmod`.
  - All 121 solid blocks and 214 non-block items are declared in Rust code (`mod/src/lib.rs`).
  - All 51 biome modifiers are declared in Rust code (`Registrar::declare_biome_modifier`).
  - This script generates clean-room Horizon 26.4.1 `mod/data/` files for:
      * 23 molten world fluids (`data/alltheores/horizon/fluid/molten_*.json`)
      * 1 creative tab (`data/alltheores/horizon/creative_tab/alltheores.json`)
      * 17 configured + 17 placed ore features (`data/alltheores/worldgen/`)
      * 121 block loot tables (`data/alltheores/loot_table/blocks/`)
      * clean-room vanilla crafting / smelting / blasting recipes (`data/alltheores/recipe/`)
      * tags (`data/alltheores/tags/`, `data/minecraft/tags/`, `data/c/tags/`)
  - External jar assets (`assets/alltheores`) are referenced passively via `[[jar]]`
    in `mod/horizon-mod.toml` (staged outside the mod package).
"""
from __future__ import annotations

import json
import os
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/alltheores-3.2.0_neoforge_1.21.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
ASSETS_DIR = MOD_DIR / "assets"
NS = "alltheores"

# Exact material tables matching mod/src/rules.rs (verified against ATORegistry bytecode).
INGOTS = [
    ("aluminum", 0xFFE3E3E3, "stone",   24, -64, 320, 4),
    ("lead",     0xFF7C8CC6, "stone",   24, -64,  56, 3),
    ("nickel",   0xFFA9A984, "iron",    24, -64,  56, 3),
    ("osmium",   0xFFC0C9DD, "diamond", 24, -64,  56, 3),
    ("platinum", 0xFFB5B5FF, "diamond", 24, -64,  36, 1),
    ("silver",   0xFFA4E0E7, "stone",   24, -64,  56, 3),
    ("tin",      0xFF787878, "stone",   24, -64, 196, 4),
    ("uranium",  0xFF7EE778, "iron",    24, -64,  16, 2),
    ("zinc",     0xFFB5B5B5, "stone",   24, -64, 126, 3),
    ("iridium",  0xFFC0C0C0, "diamond", 10, -64,  32, 4),
]

ALLOYS = [
    ("steel",      0xFF696969),
    ("invar",      0xFFCFCFCF),
    ("electrum",   0xFFEFE5B2),
    ("bronze",     0xFFD98A3D),
    ("brass",      0xFFF4BA45),
    ("enderium",   0xFF0E6464),
    ("lumium",     0xFFFFDA7E),
    ("signalum",   0xFFDB7F15),
    ("constantan", 0xFFDAB38E),
]

GEMS = [
    ("ruby",     "stone",  7, -64, 228, 3),
    ("peridot",  "stone",  7, -64, 196, 3),
    ("sapphire", "stone",  7, -64, 296, 3),
    ("cinnabar", "iron",  27, -64, 228, 3),
    ("fluorite", "iron",  27, -64, 228, 3),
]

DUSTS = [
    ("salt",   "stone", 27, -64, 228, 3),
    ("sulfur", "iron",  17, -64,  25, 1),
]

VANILLA_FLUIDS = [
    ("copper",    0xFFC66740),
    ("iron",      0xFFC49C6D),
    ("gold",      0xFFE2B928),
    ("netherite", 0xFF262626),
]

ORE_VARIANTS = ["", "deepslate_", "nether_", "end_", "other_"]

HAMMERS = [
    ("copper_ore_hammer",   "c:storage_blocks/copper"),
    ("iron_ore_hammer",     "c:storage_blocks/iron"),
    ("bronze_ore_hammer",   "c:storage_blocks/bronze"),
    ("invar_ore_hammer",    "c:storage_blocks/invar"),
    ("platinum_ore_hammer", "c:storage_blocks/platinum"),
]

# Exact alloy blending recipes from ATORecipeProvider (dust ratios + hammer if required).
ALLOY_BLENDS = [
    ("brass",      4, [("alltheores:copper_dust", 3), ("#c:dusts/zinc", 1)]),
    ("bronze",     4, [("alltheores:copper_dust", 3), ("#c:dusts/tin", 1)]),
    ("constantan", 2, [("alltheores:copper_dust", 1), ("#c:dusts/nickel", 1)]),
    ("electrum",   2, [("alltheores:gold_dust", 1), ("#c:dusts/silver", 1)]),
    ("enderium",   4, [("alltheores:lead_dust", 3), ("#c:dusts/platinum", 1), ("minecraft:ender_pearl", 2), ("#alltheores:ore_hammers", 1)]),
    ("invar",      3, [("alltheores:iron_dust", 2), ("#c:dusts/nickel", 1)]),
    ("lumium",     4, [("minecraft:glowstone_dust", 4), ("#c:dusts/silver", 1), ("alltheores:tin_dust", 3)]),
    ("signalum",   4, [("alltheores:copper_dust", 3), ("#c:dusts/silver", 1), ("minecraft:redstone", 4)]),
    ("steel",      1, [("alltheores:iron_dust", 1), ("minecraft:coal", 4), ("#alltheores:ore_hammers", 1)]),
]


def ing(spec: str) -> str:
    """MC 26.x flat ingredient: `"ns:item"` or `"#ns:tag"`."""
    return spec


def clean_generated_dirs() -> None:
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    # ARR policy: mod/assets only ever holds clean-room `items/*.json` + the blocks atlas;
    # upstream textures/models/blockstates/lang come from the `[[jar]]` layer.
    for sub in (ASSETS_DIR / NS / "items", ASSETS_DIR / "minecraft" / "atlases"):
        if sub.exists():
            shutil.rmtree(sub)
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)


def write_fluids() -> int:
    count = 0
    all_fluids = (
        [(n, c) for n, c, *_ in INGOTS]
        + ALLOYS
        + VANILLA_FLUIDS
    )
    for name, color in all_fluids:
        cc.write_json(
            DATA_DIR / NS / "horizon" / "fluid" / f"molten_{name}.json",
            {
                "sprite": f"{NS}:block/fluid/molten_metal",
                "tint": color,
                "light_level": 15,
                "world": {
                    "tick_delay": 30,
                    "drop_off": 2,
                    "slope_find_distance": 2,
                    "source_conversion": False,
                    "bucket": True,
                    "flowing": f"{NS}:flowing_molten_{name}",
                },
            },
        )
        count += 1
    return count


def write_worldgen() -> tuple[int, int]:
    cf_count = 0
    pf_count = 0
    all_ores = (
        [(n, size, min_y, max_y, cnt, True) for n, _, _, size, min_y, max_y, cnt in INGOTS]
        + [(n, size, min_y, max_y, cnt, False) for n, _, size, min_y, max_y, cnt in GEMS]
        + [(n, size, min_y, max_y, cnt, False) for n, _, size, min_y, max_y, cnt in DUSTS]
    )
    for name, size, min_y, max_y, cnt, has_raw in all_ores:
        targets = [
            {
                "state": f"{NS}:{name}_ore",
                "target": {"predicate_type": "minecraft:tag_match", "tag": "minecraft:stone_ore_replaceables"},
            },
            {
                "state": f"{NS}:deepslate_{name}_ore",
                "target": {"predicate_type": "minecraft:tag_match", "tag": "minecraft:deepslate_ore_replaceables"},
            },
            {
                "state": f"{NS}:nether_{name}_ore",
                "target": {"predicate_type": "minecraft:block_match", "block": "minecraft:netherrack"},
            },
            {
                "state": f"{NS}:end_{name}_ore",
                "target": {"predicate_type": "minecraft:block_match", "block": "minecraft:end_stone"},
            },
        ]
        if has_raw:
            raw_block = f"{NS}:raw_{name}_block"
            targets.extend([
                {
                    "state": raw_block,
                    "target": {"predicate_type": "minecraft:random_block_match", "block": "minecraft:stone", "probability": 0.005},
                },
                {
                    "state": raw_block,
                    "target": {"predicate_type": "minecraft:random_block_match", "block": "minecraft:deepslate", "probability": 0.03},
                },
                {
                    "state": raw_block,
                    "target": {"predicate_type": "minecraft:random_block_match", "block": "minecraft:netherrack", "probability": 0.01},
                },
                {
                    "state": raw_block,
                    "target": {"predicate_type": "minecraft:random_block_match", "block": "minecraft:end_stone", "probability": 0.01},
                },
            ])
        cc.write_json(
            DATA_DIR / NS / "worldgen" / "feature" / f"ore_{name}.json",
            {
                "type": "minecraft:ore",
                "discard_chance_on_air_exposure": 0.0,
                "size": size,
                "targets": targets,
            },
        )
        cf_count += 1
        cc.write_json(
            DATA_DIR / NS / "worldgen" / "placed_feature" / f"ore_{name}_placed.json",
            {
                "feature": f"{NS}:ore_{name}",
                "placement": [
                    {"type": "minecraft:count", "count": cnt},
                    {"type": "minecraft:in_square"},
                    {
                        "type": "minecraft:height_range",
                        "height": {
                            "type": "minecraft:trapezoid",
                            "min_inclusive": {"absolute": min_y},
                            "max_inclusive": {"absolute": max_y},
                        },
                    },
                    {"type": "minecraft:biome"},
                ],
            },
        )
        pf_count += 1
    return cf_count, pf_count


def ore_loot_table(block_id: str, drop_id: str) -> dict:
    """26.x block loot: pool `rolls` int, entry `condition` (predicate id) + `modifier` list."""
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [
                    {
                        "type": "minecraft:alternatives",
                        "children": [
                            {
                                "type": "minecraft:item",
                                "condition": "minecraft:tool/can_silk_touch",
                                "name": block_id,
                            },
                            {
                                "type": "minecraft:item",
                                "modifier": [
                                    {
                                        "type": "minecraft:apply_bonus",
                                        "enchantment": "minecraft:fortune",
                                        "formula": "minecraft:ore_drops",
                                    },
                                    {"type": "minecraft:explosion_decay"},
                                ],
                                "name": drop_id,
                            },
                        ],
                    }
                ],
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_id.split(':', 1)[1]}",
    }


def self_drop_loot_table(block_id: str) -> dict:
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": block_id}],
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_id.split(':', 1)[1]}",
    }


def write_loot_tables() -> int:
    count = 0
    for name, *_ in INGOTS:
        for pref in ORE_VARIANTS:
            bpath = f"{pref}{name}_ore"
            cc.write_json(
                DATA_DIR / NS / "loot_table" / "blocks" / f"{bpath}.json",
                ore_loot_table(f"{NS}:{bpath}", f"{NS}:raw_{name}"),
            )
            count += 1
        for bpath in (f"{name}_block", f"raw_{name}_block"):
            cc.write_json(
                DATA_DIR / NS / "loot_table" / "blocks" / f"{bpath}.json",
                self_drop_loot_table(f"{NS}:{bpath}"),
            )
            count += 1
    for name, _ in ALLOYS:
        bpath = f"{name}_block"
        cc.write_json(
            DATA_DIR / NS / "loot_table" / "blocks" / f"{bpath}.json",
            self_drop_loot_table(f"{NS}:{bpath}"),
        )
        count += 1
    for name, *_ in GEMS:
        for pref in ORE_VARIANTS:
            bpath = f"{pref}{name}_ore"
            cc.write_json(
                DATA_DIR / NS / "loot_table" / "blocks" / f"{bpath}.json",
                ore_loot_table(f"{NS}:{bpath}", f"{NS}:{name}"),
            )
            count += 1
        bpath = f"{name}_block"
        cc.write_json(
            DATA_DIR / NS / "loot_table" / "blocks" / f"{bpath}.json",
            self_drop_loot_table(f"{NS}:{bpath}"),
        )
        count += 1
    for name, *_ in DUSTS:
        for pref in ORE_VARIANTS:
            bpath = f"{pref}{name}_ore"
            cc.write_json(
                DATA_DIR / NS / "loot_table" / "blocks" / f"{bpath}.json",
                ore_loot_table(f"{NS}:{bpath}", f"{NS}:{name}"),
            )
            count += 1
        bpath = f"{name}_block"
        cc.write_json(
            DATA_DIR / NS / "loot_table" / "blocks" / f"{bpath}.json",
            self_drop_loot_table(f"{NS}:{bpath}"),
        )
        count += 1
    return count


def write_tags() -> int:
    count = 0
    def emit_tag(ns: str, kind: str, rel: str, values: list[str]) -> None:
        nonlocal count
        cc.write_json(DATA_DIR / ns / "tags" / kind / f"{rel}.json", {"values": sorted(set(values))})
        count += 1

    # Ore hammers tag
    emit_tag(NS, "item", "ore_hammers", [f"{NS}:{h}" for h, _ in HAMMERS])

    pickaxe: list[str] = []
    tiers: dict[str, list[str]] = {"stone": [], "iron": [], "diamond": []}

    # Ingot ores, storage blocks, raw blocks, items
    for name, _, tier, *_ in INGOTS:
        ore_ids = [f"{NS}:{p}{name}_ore" for p in ORE_VARIANTS]
        raw_blk = f"{NS}:raw_{name}_block"
        blk = f"{NS}:{name}_block"
        pickaxe.extend(ore_ids + [blk, raw_blk])
        tiers[tier].extend(ore_ids + [raw_blk])

        emit_tag("c", "block", f"ores/{name}", ore_ids)
        emit_tag("c", "item", f"ores/{name}", ore_ids)
        emit_tag("c", "block", f"storage_blocks/{name}", [blk])
        emit_tag("c", "item", f"storage_blocks/{name}", [blk])
        emit_tag("c", "block", f"storage_blocks/raw_{name}", [raw_blk])
        emit_tag("c", "item", f"storage_blocks/raw_{name}", [raw_blk])
        emit_tag("c", "item", f"ingots/{name}", [f"{NS}:{name}_ingot"])
        emit_tag("c", "item", f"nuggets/{name}", [f"{NS}:{name}_nugget"])
        emit_tag("c", "item", f"raw_materials/{name}", [f"{NS}:raw_{name}"])
        emit_tag("c", "item", f"dusts/{name}", [f"{NS}:{name}_dust"])
        emit_tag("c", "item", f"gears/{name}", [f"{NS}:{name}_gear"])
        emit_tag("c", "item", f"plates/{name}", [f"{NS}:{name}_plate"])
        emit_tag("c", "item", f"rods/{name}", [f"{NS}:{name}_rod"])
        emit_tag("c", "item", f"clumps/{name}", [f"{NS}:{name}_clump"])
        emit_tag("c", "item", f"crystals/{name}", [f"{NS}:{name}_crystal"])
        emit_tag("c", "item", f"shards/{name}", [f"{NS}:{name}_shard"])
        emit_tag("c", "item", f"dirty_dusts/{name}", [f"{NS}:dirty_{name}_dust"])

    # Alloys
    for name, _ in ALLOYS:
        blk = f"{NS}:{name}_block"
        pickaxe.append(blk)
        emit_tag("c", "block", f"storage_blocks/{name}", [blk])
        emit_tag("c", "item", f"storage_blocks/{name}", [blk])
        emit_tag("c", "item", f"ingots/{name}", [f"{NS}:{name}_ingot"])
        emit_tag("c", "item", f"nuggets/{name}", [f"{NS}:{name}_nugget"])
        emit_tag("c", "item", f"dusts/{name}", [f"{NS}:{name}_dust"])
        emit_tag("c", "item", f"gears/{name}", [f"{NS}:{name}_gear"])
        emit_tag("c", "item", f"plates/{name}", [f"{NS}:{name}_plate"])
        emit_tag("c", "item", f"rods/{name}", [f"{NS}:{name}_rod"])

    # Gems
    for name, tier, *_ in GEMS:
        ore_ids = [f"{NS}:{p}{name}_ore" for p in ORE_VARIANTS]
        blk = f"{NS}:{name}_block"
        pickaxe.extend(ore_ids + [blk])
        tiers[tier].extend(ore_ids)
        emit_tag("c", "block", f"ores/{name}", ore_ids)
        emit_tag("c", "item", f"ores/{name}", ore_ids)
        emit_tag("c", "block", f"storage_blocks/{name}", [blk])
        emit_tag("c", "item", f"storage_blocks/{name}", [blk])
        emit_tag("c", "item", f"gems/{name}", [f"{NS}:{name}"])
        emit_tag("c", "item", f"dusts/{name}", [f"{NS}:{name}_dust"])

    # Dusts
    for name, tier, *_ in DUSTS:
        ore_ids = [f"{NS}:{p}{name}_ore" for p in ORE_VARIANTS]
        blk = f"{NS}:{name}_block"
        pickaxe.extend(ore_ids + [blk])
        tiers[tier].extend(ore_ids)
        emit_tag("c", "block", f"ores/{name}", ore_ids)
        emit_tag("c", "item", f"ores/{name}", ore_ids)
        emit_tag("c", "block", f"storage_blocks/{name}", [blk])
        emit_tag("c", "item", f"storage_blocks/{name}", [blk])
        emit_tag("c", "item", f"dusts/{name}", [f"{NS}:{name}"])

    # Vanilla metal/gem processing tags
    emit_tag("c", "item", "nuggets/copper", [f"{NS}:copper_nugget"])
    for name in ("copper", "iron", "gold"):
        emit_tag("c", "item", f"dusts/{name}", [f"{NS}:{name}_dust"])
        emit_tag("c", "item", f"gears/{name}", [f"{NS}:{name}_gear"])
        emit_tag("c", "item", f"plates/{name}", [f"{NS}:{name}_plate"])
        emit_tag("c", "item", f"rods/{name}", [f"{NS}:{name}_rod"])
        emit_tag("c", "item", f"clumps/{name}", [f"{NS}:{name}_clump"])
        emit_tag("c", "item", f"crystals/{name}", [f"{NS}:{name}_crystal"])
        emit_tag("c", "item", f"shards/{name}", [f"{NS}:{name}_shard"])
        emit_tag("c", "item", f"dirty_dusts/{name}", [f"{NS}:dirty_{name}_dust"])
    for name in ("diamond", "netherite"):
        emit_tag("c", "item", f"dusts/{name}", [f"{NS}:{name}_dust"])
        emit_tag("c", "item", f"gears/{name}", [f"{NS}:{name}_gear"])
        emit_tag("c", "item", f"plates/{name}", [f"{NS}:{name}_plate"])
        emit_tag("c", "item", f"rods/{name}", [f"{NS}:{name}_rod"])

    # Parent convention tags (mirror upstream `data/c/tags/{block,item}/<kind>.json`).
    ingot_names = [n for n, *_ in INGOTS]
    alloy_names = [n for n, _ in ALLOYS]
    gem_names = [n for n, *_ in GEMS]
    dust_ore_names = [n for n, *_ in DUSTS]
    vanilla3 = ["copper", "iron", "gold"]
    ore_names = ingot_names + gem_names + dust_ore_names
    kind_children: dict[str, list[str]] = {
        "ores": [f"ores/{n}" for n in ore_names],
        "storage_blocks": (
            [f"storage_blocks/raw_{n}" for n in ingot_names]
            + [f"storage_blocks/{n}" for n in gem_names + dust_ore_names + ingot_names + alloy_names]
        ),
    }
    for kind in ("block", "item"):
        for parent in ("ores", "storage_blocks"):
            emit_tag("c", kind, parent, [f"#c:{c}" for c in kind_children[parent]])
        for variant, sub in (("", "stone"), ("deepslate_", "deepslate"), ("nether_", "netherrack"),
                             ("end_", "end_stone"), ("other_", "ancient_stone")):
            emit_tag("c", kind, f"ores_in_ground/{sub}", [f"{NS}:{variant}{n}_ore" for n in ore_names])
    item_parents = {
        "ingots": [f"ingots/{n}" for n in ingot_names + alloy_names],
        "nuggets": [f"nuggets/{n}" for n in ingot_names + alloy_names + ["copper"]],
        "raw_materials": [f"raw_materials/{n}" for n in ingot_names],
        "dusts": [f"dusts/{n}" for n in ingot_names + alloy_names + gem_names + dust_ore_names + vanilla3 + ["diamond", "netherite"]],
        "gears": [f"gears/{n}" for n in ingot_names + alloy_names + vanilla3 + ["diamond", "netherite"]],
        "plates": [f"plates/{n}" for n in ingot_names + alloy_names + vanilla3 + ["diamond", "netherite"]],
        "rods": [f"rods/{n}" for n in ingot_names + alloy_names + vanilla3 + ["diamond", "netherite"]],
        "gems": [f"gems/{n}" for n in gem_names],
        "clumps": [f"clumps/{n}" for n in ingot_names + vanilla3],
        "crystals": [f"crystals/{n}" for n in ingot_names + vanilla3],
        "shards": [f"shards/{n}" for n in ingot_names + vanilla3],
        "dirty_dusts": [f"dirty_dusts/{n}" for n in ingot_names + vanilla3],
    }
    for parent, kids in item_parents.items():
        emit_tag("c", "item", parent, [f"#c:{k}" for k in kids])

    # Molten block tags (`c:molten_<name>` block tag, upstream parity).
    for name, _ in [(n, c) for n, c, *_ in INGOTS] + ALLOYS + VANILLA_FLUIDS:
        emit_tag("c", "block", f"molten_{name}", [f"{NS}:molten_{name}"])

    # Vanilla storage-block tags used by the copper/iron ore hammer recipes (merge with convention tags).
    emit_tag("c", "item", "storage_blocks/copper", ["minecraft:copper_block"])
    emit_tag("c", "item", "storage_blocks/iron", ["minecraft:iron_block"])

    # Molten fluid tags
    for name, _ in [(n, c) for n, c, *_ in INGOTS] + ALLOYS + VANILLA_FLUIDS:
        emit_tag("c", "fluid", f"molten_{name}", [f"{NS}:molten_{name}", f"{NS}:flowing_molten_{name}"])

    # Minecraft tool tags (direct block IDs for maximum compatibility)
    emit_tag("minecraft", "block", "mineable/pickaxe", pickaxe)
    for tier, ids in tiers.items():
        emit_tag("minecraft", "block", f"needs_{tier}_tool", ids)

    return count


def write_recipes() -> int:
    count = 0

    def emit(rel: str, obj: dict) -> None:
        nonlocal count
        cc.write_json(DATA_DIR / NS / "recipe" / f"{rel}.json", obj)
        count += 1

    def shaped(rel: str, pattern: list[str], key: dict[str, str], result_id: str, result_count: int = 1) -> None:
        emit(rel, {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": pattern,
            "key": {k: ing(v) for k, v in key.items()},
            "result": {"id": result_id, "count": result_count},
        })

    def shapeless(rel: str, ingredients: list[str], result_id: str, result_count: int = 1) -> None:
        emit(rel, {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [ing(x) for x in ingredients],
            "result": {"id": result_id, "count": result_count},
        })

    def smelt_pair(rel_base: str, ingredient: str, result_id: str, result_count: int = 1, xp: float = 0.7) -> None:
        emit(f"smelting/{rel_base}_smelting", {
            "type": "minecraft:smelting",
            "category": "misc",
            "ingredient": ing(ingredient),
            "result": {"id": result_id, "count": result_count},
            "experience": xp,
            "cookingtime": 200,
        })
        emit(f"smelting/{rel_base}_blasting", {
            "type": "minecraft:blasting",
            "category": "misc",
            "ingredient": ing(ingredient),
            "result": {"id": result_id, "count": result_count},
            "experience": xp,
            "cookingtime": 100,
        })

    # 5 Ore hammers
    for hpath, blk_tag in HAMMERS:
        shaped(hpath, [" as", " sa", "s  "], {"a": f"#{blk_tag}", "s": "minecraft:stick"}, f"{NS}:{hpath}")

    # 10 Ingot sets
    for name, *_ in INGOTS:
        ingot = f"{NS}:{name}_ingot"
        nugget = f"{NS}:{name}_nugget"
        dust = f"{NS}:{name}_dust"
        raw = f"{NS}:raw_{name}"
        blk = f"{NS}:{name}_block"
        raw_blk = f"{NS}:raw_{name}_block"

        shaped(f"crafting/{name}/block_from_ingot", ["aaa", "aaa", "aaa"], {"a": f"#c:ingots/{name}"}, blk)
        shapeless(f"crafting/{name}/ingot_from_block", [f"#c:storage_blocks/{name}"], ingot, 9)
        shaped(f"crafting/{name}/ingot_from_nugget", ["aaa", "aaa", "aaa"], {"a": f"#c:nuggets/{name}"}, ingot)
        shapeless(f"crafting/{name}/nugget_from_ingot", [f"#c:ingots/{name}"], nugget, 9)
        shaped(f"crafting/{name}/raw_block_from_raw", ["aaa", "aaa", "aaa"], {"a": f"#c:raw_materials/{name}"}, raw_blk)
        shapeless(f"crafting/{name}/raw_from_raw_block", [f"#c:storage_blocks/raw_{name}"], raw, 9)
        shaped(f"crafting/{name}/gear", [" a ", "ana", " a "], {"a": f"#c:ingots/{name}", "n": "minecraft:iron_nugget"}, f"{NS}:{name}_gear")
        shaped(f"crafting/{name}/plate", ["   ", "ha ", "a  "], {"a": f"#c:ingots/{name}", "h": "#alltheores:ore_hammers"}, f"{NS}:{name}_plate")
        shaped(f"crafting/{name}/rod", ["   ", "  a", "ha "], {"a": f"#c:ingots/{name}", "h": "#alltheores:ore_hammers"}, f"{NS}:{name}_rod")
        shapeless(f"crafting/hammer/{name}/dust_from_ingot", ["#alltheores:ore_hammers", f"#c:ingots/{name}"], dust, 1)
        shapeless(f"crafting/hammer/{name}/dust_from_ore", ["#alltheores:ore_hammers", f"#c:ores/{name}"], dust, 2)
        shapeless(f"crafting/hammer/{name}/dust_from_raw", ["#alltheores:ore_hammers", f"#c:raw_materials/{name}"], dust, 2)

        smelt_pair(f"{name}/ore", f"#c:ores/{name}", ingot)
        smelt_pair(f"{name}/raw", f"#c:raw_materials/{name}", ingot)
        smelt_pair(f"{name}/dust", f"#c:dusts/{name}", ingot)
        smelt_pair(f"{name}/raw_block", f"#c:storage_blocks/raw_{name}", blk, xp=6.3)

    # 9 Alloy sets
    for name, _ in ALLOYS:
        ingot = f"{NS}:{name}_ingot"
        nugget = f"{NS}:{name}_nugget"
        dust = f"{NS}:{name}_dust"
        blk = f"{NS}:{name}_block"

        shaped(f"crafting/{name}/block_from_ingot", ["aaa", "aaa", "aaa"], {"a": f"#c:ingots/{name}"}, blk)
        shapeless(f"crafting/{name}/ingot_from_block", [f"#c:storage_blocks/{name}"], ingot, 9)
        shaped(f"crafting/{name}/ingot_from_nugget", ["aaa", "aaa", "aaa"], {"a": f"#c:nuggets/{name}"}, ingot)
        shapeless(f"crafting/{name}/nugget_from_ingot", [f"#c:ingots/{name}"], nugget, 9)
        shaped(f"crafting/{name}/gear", [" a ", "ana", " a "], {"a": f"#c:ingots/{name}", "n": "minecraft:iron_nugget"}, f"{NS}:{name}_gear")
        shaped(f"crafting/{name}/plate", ["   ", "ha ", "a  "], {"a": f"#c:ingots/{name}", "h": "#alltheores:ore_hammers"}, f"{NS}:{name}_plate")
        shaped(f"crafting/{name}/rod", ["   ", "  a", "ha "], {"a": f"#c:ingots/{name}", "h": "#alltheores:ore_hammers"}, f"{NS}:{name}_rod")
        shapeless(f"crafting/hammer/{name}/dust_from_ingot", ["#alltheores:ore_hammers", f"#c:ingots/{name}"], dust, 1)
        smelt_pair(f"{name}/dust", f"#c:dusts/{name}", ingot)

    # 9 Alloy dust blending recipes
    for name, out_count, items in ALLOY_BLENDS:
        flat: list[str] = []
        for spec, qty in items:
            flat.extend([spec] * qty)
        shapeless(f"crafting/{name}/alloy_blending_from_dust", flat, f"{NS}:{name}_dust", out_count)

    # 5 Gem sets
    for name, *_ in GEMS:
        gem = f"{NS}:{name}"
        dust = f"{NS}:{name}_dust"
        blk = f"{NS}:{name}_block"
        shaped(f"crafting/{name}/block_from_gem", ["aaa", "aaa", "aaa"], {"a": f"#c:gems/{name}"}, blk)
        shapeless(f"crafting/{name}/gem_from_block", [f"#c:storage_blocks/{name}"], gem, 9)
        shapeless(f"crafting/hammer/{name}/dust_from_gem", ["#alltheores:ore_hammers", f"#c:gems/{name}"], dust, 1)
        shapeless(f"crafting/hammer/{name}/gem_from_ore", ["#alltheores:ore_hammers", f"#c:ores/{name}"], gem, 2)
        smelt_pair(f"{name}/ore", f"#c:ores/{name}", gem)

    # 2 Dust sets
    for name, *_ in DUSTS:
        dust = f"{NS}:{name}"
        blk = f"{NS}:{name}_block"
        shaped(f"crafting/{name}/block_from_dust", ["aaa", "aaa", "aaa"], {"a": f"#c:dusts/{name}"}, blk)
        shapeless(f"crafting/{name}/dust_from_block", [f"#c:storage_blocks/{name}"], dust, 9)
        shapeless(f"crafting/hammer/{name}/dust_from_ore", ["#alltheores:ore_hammers", f"#c:ores/{name}"], dust, 2)

    # Vanilla metal processing (copper, iron, gold, diamond, netherite)
    shaped("crafting/copper/ingot_from_nugget", ["aaa", "aaa", "aaa"], {"a": "#c:nuggets/copper"}, "minecraft:copper_ingot")
    shapeless("crafting/copper/nugget_from_ingot", ["minecraft:copper_ingot"], f"{NS}:copper_nugget", 9)
    for name, raw_item in [("copper", "minecraft:raw_copper"), ("iron", "minecraft:raw_iron"), ("gold", "minecraft:raw_gold")]:
        ingot = f"minecraft:{name}_ingot"
        ore_tag = f"#minecraft:{name}_ores"
        dust = f"{NS}:{name}_dust"
        shaped(f"crafting/{name}/gear", [" a ", "ana", " a "], {"a": ingot, "n": "minecraft:iron_nugget"}, f"{NS}:{name}_gear")
        shaped(f"crafting/{name}/plate", ["   ", "ha ", "a  "], {"a": ingot, "h": "#alltheores:ore_hammers"}, f"{NS}:{name}_plate")
        shaped(f"crafting/{name}/rod", ["   ", "  a", "ha "], {"a": ingot, "h": "#alltheores:ore_hammers"}, f"{NS}:{name}_rod")
        shapeless(f"crafting/hammer/{name}/dust_from_ingot", ["#alltheores:ore_hammers", ingot], dust, 1)
        shapeless(f"crafting/hammer/{name}/dust_from_ore", ["#alltheores:ore_hammers", ore_tag], dust, 2)
        shapeless(f"crafting/hammer/{name}/dust_from_raw", ["#alltheores:ore_hammers", raw_item], dust, 2)
        smelt_pair(f"{name}/dust", dust, ingot)

    shaped("crafting/diamond/gear", [" a ", "ana", " a "], {"a": "minecraft:diamond_block", "n": "minecraft:iron_nugget"}, f"{NS}:diamond_gear")
    shaped("crafting/diamond/plate", ["   ", "ha ", "a  "], {"a": "minecraft:diamond_block", "h": "#alltheores:ore_hammers"}, f"{NS}:diamond_plate")
    shaped("crafting/diamond/rod", ["   ", "  a", "ha "], {"a": "minecraft:diamond_block", "h": "#alltheores:ore_hammers"}, f"{NS}:diamond_rod")
    shapeless("crafting/hammer/diamond/dust_from_gem", ["#alltheores:ore_hammers", "minecraft:diamond_block"], f"{NS}:diamond_dust", 1)
    shapeless("crafting/hammer/diamond/dust_from_ore", ["#alltheores:ore_hammers", "#minecraft:diamond_ores"], f"{NS}:diamond_dust", 2)

    shaped("crafting/netherite/gear", [" a ", "ana", " a "], {"a": "minecraft:netherite_ingot", "n": "minecraft:iron_nugget"}, f"{NS}:netherite_gear")
    shaped("crafting/netherite/plate", ["   ", "ha ", "a  "], {"a": "minecraft:netherite_ingot", "h": "#alltheores:ore_hammers"}, f"{NS}:netherite_plate")
    shaped("crafting/netherite/rod", ["   ", "  a", "ha "], {"a": "minecraft:netherite_ingot", "h": "#alltheores:ore_hammers"}, f"{NS}:netherite_rod")
    shapeless("crafting/hammer/netherite/dust_from_ingot", ["#alltheores:ore_hammers", "minecraft:netherite_ingot"], f"{NS}:netherite_dust", 1)
    shapeless("crafting/hammer/netherite/scrap_from_debris", ["#alltheores:ore_hammers", "minecraft:ancient_debris"], "minecraft:netherite_scrap", 2)
    smelt_pair("netherite/dust", f"{NS}:netherite_dust", "minecraft:netherite_ingot", xp=2.0)

    return count


def write_creative_tab() -> int:
    items: list[str] = [f"{NS}:{h}" for h, _ in HAMMERS]
    for name, *_ in INGOTS:
        items.extend(f"{NS}:{p}{name}_ore" for p in ORE_VARIANTS)
        items.extend([
            f"{NS}:{name}_block",
            f"{NS}:raw_{name}_block",
            f"{NS}:raw_{name}",
            f"{NS}:{name}_ingot",
            f"{NS}:{name}_nugget",
            f"{NS}:{name}_dust",
            f"{NS}:{name}_gear",
            f"{NS}:{name}_plate",
            f"{NS}:{name}_rod",
            f"{NS}:dirty_{name}_dust",
            f"{NS}:{name}_clump",
            f"{NS}:{name}_shard",
            f"{NS}:{name}_crystal",
            f"{NS}:molten_{name}_bucket",
        ])
    for name, _ in ALLOYS:
        items.extend([
            f"{NS}:{name}_block",
            f"{NS}:{name}_ingot",
            f"{NS}:{name}_nugget",
            f"{NS}:{name}_dust",
            f"{NS}:{name}_gear",
            f"{NS}:{name}_plate",
            f"{NS}:{name}_rod",
            f"{NS}:molten_{name}_bucket",
        ])
    for name, *_ in GEMS:
        items.extend(f"{NS}:{p}{name}_ore" for p in ORE_VARIANTS)
        items.extend([f"{NS}:{name}_block", f"{NS}:{name}", f"{NS}:{name}_dust"])
    for name, *_ in DUSTS:
        items.extend(f"{NS}:{p}{name}_ore" for p in ORE_VARIANTS)
        items.extend([f"{NS}:{name}_block", f"{NS}:{name}"])
    for name in ("copper", "iron", "gold"):
        items.extend([
            f"{NS}:{name}_dust",
            f"{NS}:{name}_gear",
            f"{NS}:{name}_plate",
            f"{NS}:{name}_rod",
            f"{NS}:dirty_{name}_dust",
            f"{NS}:{name}_clump",
            f"{NS}:{name}_shard",
            f"{NS}:{name}_crystal",
            f"{NS}:molten_{name}_bucket",
        ])
    items.append(f"{NS}:copper_nugget")
    for name in ("diamond", "netherite"):
        items.extend([
            f"{NS}:{name}_dust",
            f"{NS}:{name}_gear",
            f"{NS}:{name}_plate",
            f"{NS}:{name}_rod",
        ])
    items.append(f"{NS}:molten_netherite_bucket")

    cc.write_json(
        DATA_DIR / NS / "horizon" / "creative_tab" / "alltheores.json",
        {
            "title": "AllTheOres",
            "icon": f"{NS}:platinum_ore_hammer",
            "items": items,
        },
    )
    return len(items)


def _jar_names_and_reader():
    import zipfile
    if not JAR_PATH.exists():
        raise SystemExit(f"upstream jar not found for asset resolution: {JAR_PATH}")
    z = zipfile.ZipFile(JAR_PATH)
    return set(z.namelist()), z


def write_assets() -> tuple[int, int]:
    """Clean-room `items/*.json` (26.x item model definitions) + `blocks.json` atlas.

    Models/textures are NOT copied: every `alltheores:item/<id>` model and texture is served by the
    `[[jar]]` layer. NeoForge `fluid_container` bucket models are unsupported by Horizon, so the 23
    molten buckets use the vanilla `minecraft:item/lava_bucket` model.
    """
    names, z = _jar_names_and_reader()
    tab = json.loads((DATA_DIR / NS / "horizon" / "creative_tab" / "alltheores.json").read_text())
    ids = [i.split(":", 1)[1] for i in tab["items"]]
    textures: set[str] = set()

    def walk(model_id: str, owner: str) -> None:
        ns, path = model_id.split(":", 1) if ":" in model_id else ("minecraft", model_id)
        if ns == "minecraft":
            return
        f = f"assets/{ns}/models/{path}.json"
        if f not in names:
            raise SystemExit(f"{owner}: model {model_id} missing from jar ({f})")
        m = json.loads(z.read(f))
        if "loader" in m:
            raise SystemExit(f"{owner}: custom loader model {model_id}")
        if "parent" in m:
            walk(m["parent"], owner)
        for tex in (m.get("textures") or {}).values():
            if tex.startswith("#"):
                continue
            tns, tp = tex.split(":", 1) if ":" in tex else ("minecraft", tex)
            if tns == NS:
                if f"assets/{tns}/textures/{tp}.png" not in names:
                    raise SystemExit(f"{owner}: texture {tex} missing from jar")
                textures.add(f"{tns}:{tp}")

    for i in ids:
        if i.startswith("molten_") and i.endswith("_bucket"):
            model = "minecraft:item/lava_bucket"
        else:
            model = f"{NS}:item/{i}"
            walk(model, i)
        cc.write_json(
            ASSETS_DIR / NS / "items" / f"{i}.json",
            {"model": {"type": "minecraft:model", "model": model}},
        )
    # Molten fluid sprites (still + flowing) come from the jar too.
    textures.update({f"{NS}:block/fluid/molten_metal", f"{NS}:block/fluid/molten_metal_flow"})
    for t in textures:
        if f"assets/{NS}/textures/{t.split(':', 1)[1]}.png" not in names:
            raise SystemExit(f"atlas texture {t} missing from jar")
    cc.write_json(
        ASSETS_DIR / "minecraft" / "atlases" / "blocks.json",
        {"sources": [{"type": "single", "resource": t} for t in sorted(textures)]},
    )
    return len(ids), len(textures)


def write_advancements() -> int:
    """Recipe-unlock advancements (one per recipe), 26.x schema (plural `recipes`, flat item sets)."""
    count = 0
    recipe_root = DATA_DIR / NS / "recipe"
    for f in sorted(recipe_root.rglob("*.json")):
        rel = f.relative_to(recipe_root).with_suffix("").as_posix()
        r = json.loads(f.read_text())
        if "ingredients" in r:
            cands = r["ingredients"]
        elif "key" in r:
            cands = list(r["key"].values())
        else:
            cands = [r["ingredient"]]
        trig = next((c for c in cands if c != "#alltheores:ore_hammers"), cands[0])
        crit = "has_" + trig.split(":")[-1].replace("/", "_")
        cc.write_json(
            DATA_DIR / NS / "advancement" / "recipes" / "misc" / f"{rel}.json",
            {
                "parent": "minecraft:recipes/root",
                "criteria": {
                    crit: {
                        "trigger": "minecraft:inventory_changed",
                        "conditions": {"items": [{"items": trig}]},
                    },
                    "has_the_recipe": {
                        "trigger": "minecraft:recipe_unlocked",
                        "conditions": {"recipes": [f"{NS}:{rel}"]},
                    },
                },
                "requirements": [["has_the_recipe", crit]],
                "rewards": {"recipes": [f"{NS}:{rel}"]},
            },
        )
        count += 1
    return count


def ensure_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" in manifest and JAR_PATH.exists():
        # Stage idempotently inside our port's .work/horizon-home without touching user instances.
        os.environ["HORIZON_HOME"] = str(PORT_DIR / ".work" / "horizon-home")
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/alltheores"])


def main() -> None:
    clean_generated_dirs()
    fluids = write_fluids()
    cf, pf = write_worldgen()
    loot = write_loot_tables()
    tags = write_tags()
    recipes = write_recipes()
    tab_items = write_creative_tab()
    adv = write_advancements()
    items_n, atlas_n = write_assets()
    if JAR_PATH.exists():
        ensure_use_jar()
    print(
        f"[ARR_USE_JAR clean-room] fluids={fluids} cf={cf} pf={pf} "
        f"loot={loot} tags={tags} recipes={recipes} creative_tab_items={tab_items} advancements={adv} item_defs={items_n} atlas_textures={atlas_n}"
    )


if __name__ == "__main__":
    main()
