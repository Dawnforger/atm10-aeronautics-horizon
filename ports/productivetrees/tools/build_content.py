#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations, data, and catalog.rs for Productive Trees.

Asset policy: ARR_USE_JAR
- NEVER copies textures, models, blockstates, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local jar via `[[jar]]` `take = ["assets/productivetrees"]` (client-only layer).
- Reads only factual game mechanics/numbers (trees.json, pollination & sawmill recipe specs)
  to emit clean-room Rust tables (mod/src/catalog.rs) and Horizon 26.4.1 data/ definitions.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/productivetrees-1.21.1-1.1.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
CATALOG_RS = MOD_DIR / "src" / "catalog.rs"
ASSET_POLICY = "ARR_USE_JAR"
NS = "productivetrees"

STANDALONE_ITEMS = [
    "pollen",
    "upgrade_pollen_sieve",
    "sawdust",
    "fustic",
    "haematoxylin",
    "dracaena_sap",
    "rubber",
    "cured_rubber",
    "maple_syrup",
    "sandalwood_oil",
    "date_palm_juice",
    "coffee_bean",
    "carob",
    "allspice",
    "clove",
    "cinnamon",
    "nutmeg",
    "star_anise",
    "bay_leaf",
    "cork",
    "planet_peach",
    "maple_sap_bucket",
]

ROASTED_ITEMS = [
    "roasted_almond",
    "roasted_beechnut",
    "roasted_brazil_nut",
    "roasted_butternut",
    "roasted_candlenut",
    "roasted_cashew",
    "roasted_chestnut",
    "roasted_coffee_bean",
    "roasted_ginkgo_nut",
    "roasted_hazelnut",
    "roasted_pecan",
    "roasted_pistachio",
    "roasted_walnut",
]

# Vanilla block IDs used strictly as sound sets (never sound-group names like "wood"/"metal").
SOUND_WOOD = "minecraft:oak_planks"
SOUND_LOG = "minecraft:oak_log"
SOUND_LEAVES = "minecraft:oak_leaves"
SOUND_SAPLING = "minecraft:oak_sapling"
SOUND_METAL = "minecraft:iron_block"
SOUND_HONEY = "minecraft:honey_block"

# Upstream trees.json references `minecraft:firework`, which does not exist in MC 1.21.1 / 26.4.1.
FRUIT_ITEM_REMAPPING = {
    "minecraft:firework": "minecraft:firework_rocket",
}


def remap_fruit_item(item_id: str) -> str:
    return FRUIT_ITEM_REMAPPING.get(item_id, item_id)


def parse_hex_color(s: str | None) -> int:
    if not s:
        return 0xFFFFFF
    raw = s.lstrip("#")
    try:
        return int(raw, 16) & 0xFFFFFF
    except ValueError:
        return 0xFFFFFF


def rust_str(s: str) -> str:
    return json.dumps(s)


def rust_opt_str(s: str | None) -> str:
    return f"Some({rust_str(s)})" if s else "None"


def expand_ingredient(entry: object) -> list[str]:
    if isinstance(entry, dict):
        if "item" in entry:
            return [entry["item"]]
        if "tag" in entry:
            return ["#" + entry["tag"]]
    if isinstance(entry, list):
        out: list[str] = []
        for sub in entry:
            out.extend(expand_ingredient(sub))
        return out
    return []


def load_facts(jar_path: Path) -> tuple[dict, list[dict], list[dict]]:
    with zipfile.ZipFile(jar_path) as z:
        trees = json.loads(z.read("data/productivetrees/trees.json"))
        poll_recipes = []
        for name in sorted(z.namelist()):
            if name.startswith("data/productivetrees/recipe/pollination/") and name.endswith(".json"):
                rec = json.loads(z.read(name))
                la = expand_ingredient(rec.get("leafA"))
                lb = expand_ingredient(rec.get("leafB"))
                res = rec.get("result", {})
                res_id = res.get("id", "")
                chance = float(rec.get("chance", 0.0))
                if la and lb and res_id:
                    poll_recipes.append(
                        {
                            "id": Path(name).stem,
                            "leaf_a": la,
                            "leaf_b": lb,
                            "result": res_id,
                            "count": int(res.get("count", 1)),
                            "chance": chance,
                        }
                    )
        saw_recipes = []
        for name in sorted(z.namelist()):
            if name.startswith("data/productivetrees/recipe/sawmill/") and name.endswith(".json"):
                rec = json.loads(z.read(name))
                inp = rec.get("input", {})
                in_id = ""
                if "tag" in inp:
                    in_id = "#" + inp["tag"]
                elif "item" in inp:
                    in_id = inp["item"]
                out = rec.get("output", {}) or {}
                sec = rec.get("secondary", {}) or {}
                tert = rec.get("tertiary", {}) or {}
                if in_id and out.get("id"):
                    saw_recipes.append(
                        {
                            "id": Path(name).stem,
                            "input": in_id,
                            "output": out["id"],
                            "output_count": int(out.get("count", 1)),
                            "secondary": sec.get("id"),
                            "secondary_count": int(sec.get("count", 0)) if sec.get("id") else 0,
                            "tertiary": tert.get("id"),
                            "tertiary_count": int(tert.get("count", 0)) if tert.get("id") else 0,
                        }
                    )
    return trees, poll_recipes, saw_recipes


def generate_catalog_rs(trees: dict, poll_recipes: list[dict], saw_recipes: list[dict]) -> None:
    lines: list[str] = [
        "// @generated by tools/build_content.py — clean-room factual catalog (zero Horizon types, zero ARR assets).",
        "",
        "/// Fruit metadata for a fruiting Productive Trees species.",
        "#[derive(Debug, Clone, Copy, PartialEq)]",
        "pub struct FruitSpec {",
        "    pub item: &'static str,",
        "    pub count: u8,",
        "    pub growth_speed: f32,",
        "    pub unripe_color: u32,",
        "    pub ripe_color: u32,",
        "}",
        "",
        "/// Factual definition of one Productive Trees species.",
        "#[derive(Debug, Clone, Copy, PartialEq)]",
        "pub struct TreeSpec {",
        "    pub id: &'static str,",
        "    pub leaf_color: u32,",
        "    pub log_color: u32,",
        "    pub plank_color: u32,",
        "    pub fireproof: bool,",
        "    pub falling_leaves: bool,",
        "    pub strip_drop: Option<&'static str>,",
        "    pub mutation_target: Option<&'static str>,",
        "    pub mutation_chance: f32,",
        "    pub fruit: Option<FruitSpec>,",
        "}",
        "",
        "/// Cross-pollination recipe mapping two leaves to a sapling result.",
        "#[derive(Debug, Clone, Copy, PartialEq)]",
        "pub struct PollinationSpec {",
        "    pub id: &'static str,",
        "    pub leaf_a: &'static [&'static str],",
        "    pub leaf_b: &'static [&'static str],",
        "    pub result: &'static str,",
        "    pub count: u8,",
        "    pub chance: f32,",
        "}",
        "",
        "/// Sawmill processing recipe turning a log tag/item into planks + sawdust (+ optional dye).",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
        "pub struct SawmillSpec {",
        "    pub id: &'static str,",
        "    pub input: &'static str,",
        "    pub output: &'static str,",
        "    pub output_count: u8,",
        "    pub secondary: Option<&'static str>,",
        "    pub secondary_count: u8,",
        "    pub tertiary: Option<&'static str>,",
        "    pub tertiary_count: u8,",
        "}",
        "",
        f"pub const TREES: &[TreeSpec] = &[",
    ]
    for tid in sorted(trees.keys()):
        data = trees[tid]
        colors = data.get("colors", {}) or {}
        leaf_c = parse_hex_color(colors.get("leafColor"))
        log_c = parse_hex_color(colors.get("logColor"))
        plank_c = parse_hex_color(colors.get("plankColor"))
        fireproof = bool(data.get("fireproof", False))
        falling = bool(data.get("fallingLeaves", False))
        strip_drop = data.get("stripDrop")
        mut = data.get("mutation_info") or {}
        mut_target = mut.get("target")
        mut_chance = float(mut.get("chance", 0.0)) if mut_target else 0.0
        fruit_raw = data.get("fruit")
        if isinstance(fruit_raw, dict) and fruit_raw.get("item") and fruit_raw["item"] != "minecraft:air":
            f_item = remap_fruit_item(fruit_raw["item"])
            f_count = int(fruit_raw.get("count", 1))
            f_speed = float(fruit_raw.get("growthSpeed", 0.5))
            f_unripe = parse_hex_color(fruit_raw.get("unripeColor"))
            f_ripe = parse_hex_color(fruit_raw.get("ripeColor"))
            fruit_expr = (
                f"Some(FruitSpec {{ item: {rust_str(f_item)}, count: {f_count}, "
                f"growth_speed: {f_speed:.4f}_f32, unripe_color: 0x{f_unripe:06x}, ripe_color: 0x{f_ripe:06x} }})"
            )
        else:
            fruit_expr = "None"
        lines.append(
            f"    TreeSpec {{ id: {rust_str(tid)}, leaf_color: 0x{leaf_c:06x}, log_color: 0x{log_c:06x}, "
            f"plank_color: 0x{plank_c:06x}, fireproof: {'true' if fireproof else 'false'}, "
            f"falling_leaves: {'true' if falling else 'false'}, strip_drop: {rust_opt_str(strip_drop)}, "
            f"mutation_target: {rust_opt_str(mut_target)}, mutation_chance: {mut_chance:.4f}_f32, "
            f"fruit: {fruit_expr} }},"
        )
    lines.append("];")
    lines.append("")
    lines.append("pub const POLLINATION_RECIPES: &[PollinationSpec] = &[")
    for p in poll_recipes:
        la = ", ".join(rust_str(x) for x in p["leaf_a"])
        lb = ", ".join(rust_str(x) for x in p["leaf_b"])
        lines.append(
            f"    PollinationSpec {{ id: {rust_str(p['id'])}, leaf_a: &[{la}], leaf_b: &[{lb}], "
            f"result: {rust_str(p['result'])}, count: {p['count']}, chance: {p['chance']:.4f}_f32 }},"
        )
    lines.append("];")
    lines.append("")
    lines.append("pub const SAWMILL_RECIPES: &[SawmillSpec] = &[")
    for s in saw_recipes:
        lines.append(
            f"    SawmillSpec {{ id: {rust_str(s['id'])}, input: {rust_str(s['input'])}, "
            f"output: {rust_str(s['output'])}, output_count: {s['output_count']}, "
            f"secondary: {rust_opt_str(s['secondary'])}, secondary_count: {s['secondary_count']}, "
            f"tertiary: {rust_opt_str(s['tertiary'])}, tertiary_count: {s['tertiary_count']} }},"
        )
    lines.append("];")
    lines.append("")
    CATALOG_RS.write_text("\n".join(lines), encoding="utf-8")


def write_loot_simple(block_id: str, drop_id: str | None = None) -> None:
    item = drop_id or f"{NS}:{block_id}"
    table = {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [{"type": "minecraft:item", "name": item}],
                "condition": {"type": "minecraft:survives_explosion"},
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_id}",
    }
    cc.write_json(DATA_DIR / NS / "loot_table" / "blocks" / f"{block_id}.json", table)


def write_loot_slab(block_id: str) -> None:
    item = f"{NS}:{block_id}"
    table = {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": item,
                        "modifier": [
                            {
                                "type": "minecraft:set_count",
                                "count": 2,
                                "condition": {
                                    "type": "minecraft:match_block",
                                    "blocks": item,
                                    "state": {"type": "double"},
                                },
                            },
                            {"type": "minecraft:explosion_decay"},
                        ],
                    }
                ],
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_id}",
    }
    cc.write_json(DATA_DIR / NS / "loot_table" / "blocks" / f"{block_id}.json", table)


def write_loot_door(block_id: str) -> None:
    item = f"{NS}:{block_id}"
    table = {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": item,
                        "condition": {
                            "type": "minecraft:match_block",
                            "blocks": item,
                            "state": {"half": "lower"},
                        },
                    }
                ],
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_id}",
    }
    cc.write_json(DATA_DIR / NS / "loot_table" / "blocks" / f"{block_id}.json", table)


def write_loot_fruit(block_id: str, leaf_drop: str, fruit_item: str, fruit_count: int) -> None:
    pools: list[dict] = [
        {
            "rolls": 1,
            "entries": [{"type": "minecraft:item", "name": leaf_drop}],
            "condition": {"type": "minecraft:survives_explosion"},
        }
    ]
    if fruit_item != "minecraft:air":
        pools.append(
            {
                "rolls": 1,
                "condition": {
                    "type": "minecraft:match_block",
                    "blocks": f"{NS}:{block_id}",
                    "state": {"age": "7"},
                },
                "entries": [{"type": "minecraft:item", "name": fruit_item}],
                "modifier": [{"type": "minecraft:set_count", "count": fruit_count}],
            }
        )
    table = {
        "type": "minecraft:block",
        "pools": pools,
        "random_sequence": f"{NS}:blocks/{block_id}",
    }
    cc.write_json(DATA_DIR / NS / "loot_table" / "blocks" / f"{block_id}.json", table)


def generate_horizon_data(trees: dict) -> dict[str, int]:
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    block_dir = DATA_DIR / NS / "horizon" / "block"
    item_dir = DATA_DIR / NS / "horizon" / "item"
    recipe_dir = DATA_DIR / NS / "recipe"
    mc_block_tags = DATA_DIR / "minecraft" / "tags" / "block"
    mc_item_tags = DATA_DIR / "minecraft" / "tags" / "item"

    counts = {"blocks": 0, "items": 0, "recipes": 0, "loot": 0, "tags": 0}

    def add_block(name: str, spec: dict, loot_drop: str | None = None) -> None:
        cc.write_json(block_dir / f"{name}.json", spec)
        counts["blocks"] += 1
        if loot_drop != "":
            write_loot_simple(name, loot_drop)
            counts["loot"] += 1

    def add_item(name: str, template: str = "minecraft:paper", **extra: object) -> None:
        spec = {"template": template, **extra}
        cc.write_json(item_dir / f"{name}.json", spec)
        counts["items"] += 1

    # 1. Core machines & special blocks
    for machine in ("sawmill", "stripper", "pollen_sifter", "wood_worker"):
        add_block(
            machine,
            {
                "template": "minecraft:oak_planks",
                "item": True,
                "properties": {"hardness": 2.0, "explosion_resistance": 3.0, "sounds": SOUND_WOOD},
            },
        )
    add_block(
        "pollinated_leaves",
        {
            "template": "minecraft:oak_leaves",
            "item": False,
            "properties": {"hardness": 0.2, "sounds": SOUND_LEAVES, "occludes": False},
        },
        loot_drop="",
    )
    add_block(
        "entity_spawner",
        {
            "template": "minecraft:spawner",
            "item": True,
            "properties": {"hardness": 5.0, "explosion_resistance": 5.0, "sounds": SOUND_METAL, "occludes": False},
        },
    )
    add_block(
        "time_traveller_display",
        {
            "template": "minecraft:oak_log",
            "item": True,
            "properties": {"hardness": 2.0, "sounds": SOUND_LOG},
        },
    )
    add_block(
        "brown_amber_puddle",
        {
            "template": "minecraft:snow",
            "item": True,
            "properties": {"hardness": 0.1, "sounds": SOUND_HONEY, "occludes": False},
        },
    )
    add_block(
        "coconut_sprout",
        {
            "template": "minecraft:oak_sapling",
            "item": True,
            "properties": {"hardness": 0.0, "sounds": SOUND_SAPLING, "occludes": False},
        },
    )

    # 2. All 163 tree wood sets + leaves + saplings + fruit blocks
    tags_blocks: dict[str, list[str]] = {
        "logs": [],
        "planks": [],
        "leaves": [],
        "saplings": [],
        "fences": [],
        "wooden_fences": [],
        "fence_gates": [],
        "doors": [],
        "wooden_doors": [],
        "trapdoors": [],
        "wooden_trapdoors": [],
        "stairs": [],
        "wooden_stairs": [],
        "slabs": [],
        "wooden_slabs": [],
        "buttons": [],
        "wooden_buttons": [],
        "pressure_plates": [],
        "wooden_pressure_plates": [],
        "mineable/axe": [
            f"{NS}:sawmill",
            f"{NS}:stripper",
            f"{NS}:pollen_sifter",
            f"{NS}:wood_worker",
            f"{NS}:time_traveller_display",
        ],
        "mineable/pickaxe": [f"{NS}:entity_spawner"],
    }
    tags_items: dict[str, list[str]] = {
        "logs": [],
        "planks": [],
        "leaves": [],
        "saplings": [],
        "wooden_fences": [],
        "fence_gates": [],
        "wooden_doors": [],
        "wooden_trapdoors": [],
        "wooden_stairs": [],
        "wooden_slabs": [],
        "wooden_buttons": [],
        "wooden_pressure_plates": [],
    }
    fruit_item_ids: set[str] = set()

    wood_parts = [
        ("log", "minecraft:oak_log", SOUND_LOG, 2.0, "logs"),
        ("wood", "minecraft:oak_wood", SOUND_LOG, 2.0, "logs"),
        ("stripped_log", "minecraft:stripped_oak_log", SOUND_LOG, 2.0, "logs"),
        ("stripped_wood", "minecraft:stripped_oak_wood", SOUND_LOG, 2.0, "logs"),
        ("planks", "minecraft:oak_planks", SOUND_WOOD, 2.0, "planks"),
        ("stairs", "minecraft:oak_stairs", SOUND_WOOD, 2.0, "wooden_stairs"),
        ("slab", "minecraft:oak_slab", SOUND_WOOD, 2.0, "wooden_slabs"),
        ("fence", "minecraft:oak_fence", SOUND_WOOD, 2.0, "wooden_fences"),
        ("fence_gate", "minecraft:oak_fence_gate", SOUND_WOOD, 2.0, "fence_gates"),
        ("door", "minecraft:oak_door", SOUND_WOOD, 3.0, "wooden_doors"),
        ("trapdoor", "minecraft:oak_trapdoor", SOUND_WOOD, 3.0, "wooden_trapdoors"),
        ("pressure_plate", "minecraft:oak_pressure_plate", SOUND_WOOD, 0.5, "wooden_pressure_plates"),
        ("button", "minecraft:oak_button", SOUND_WOOD, 0.5, "wooden_buttons"),
        ("leaves", "minecraft:oak_leaves", SOUND_LEAVES, 0.2, "leaves"),
        ("sapling", "minecraft:oak_sapling", SOUND_SAPLING, 0.0, "saplings"),
    ]

    for tid in sorted(trees.keys()):
        data = trees[tid]
        for suffix, template, sound, hardness, tag in wood_parts:
            bid = f"{tid}_{suffix}"
            props: dict[str, object] = {"hardness": hardness, "sounds": sound}
            if suffix in ("leaves", "sapling", "door", "trapdoor", "fence", "fence_gate"):
                props["occludes"] = False
            if suffix == "slab":
                add_block(bid, {"template": template, "item": True, "properties": props}, loot_drop="")
                write_loot_slab(bid)
                counts["loot"] += 1
            elif suffix == "door":
                add_block(bid, {"template": template, "item": True, "properties": props}, loot_drop="")
                write_loot_door(bid)
                counts["loot"] += 1
            else:
                add_block(bid, {"template": template, "item": True, "properties": props})
            fq = f"{NS}:{bid}"
            tags_blocks[tag].append(fq)
            tags_items[tag].append(fq)
            if suffix == "stairs":
                tags_blocks["stairs"].append(fq)
            elif suffix in ("fence", "door", "trapdoor", "slab", "button", "pressure_plate"):
                tags_blocks[f"{suffix}s"].append(fq)
            if suffix not in ("leaves", "sapling"):
                tags_blocks["mineable/axe"].append(fq)

        # Clean-room wood set crafting recipes (planks from log, slab, stairs, fence, wood)
        cc.write_json(
            recipe_dir / f"{tid}_planks.json",
            {
                "type": "minecraft:crafting_shapeless",
                "ingredients": [f"{NS}:{tid}_log"],
                "result": {"id": f"{NS}:{tid}_planks", "count": 4},
            },
        )
        cc.write_json(
            recipe_dir / f"{tid}_slab.json",
            {
                "type": "minecraft:crafting_shaped",
                "pattern": ["###"],
                "key": {"#": f"{NS}:{tid}_planks"},
                "result": {"id": f"{NS}:{tid}_slab", "count": 6},
            },
        )
        cc.write_json(
            recipe_dir / f"{tid}_stairs.json",
            {
                "type": "minecraft:crafting_shaped",
                "pattern": ["#  ", "## ", "###"],
                "key": {"#": f"{NS}:{tid}_planks"},
                "result": {"id": f"{NS}:{tid}_stairs", "count": 4},
            },
        )
        cc.write_json(
            recipe_dir / f"{tid}_wood.json",
            {
                "type": "minecraft:crafting_shaped",
                "pattern": ["##", "##"],
                "key": {"#": f"{NS}:{tid}_log"},
                "result": {"id": f"{NS}:{tid}_wood", "count": 3},
            },
        )
        counts["recipes"] += 4

        fruit_raw = data.get("fruit")
        if isinstance(fruit_raw, dict) and fruit_raw.get("item"):
            f_item = remap_fruit_item(fruit_raw["item"])
            f_count = int(fruit_raw.get("count", 1))
            if f_item.startswith(f"{NS}:"):
                fruit_item_ids.add(f_item.split(":", 1)[1])
            fid = f"{tid}_fruit"
            add_block(
                fid,
                {
                    "template": "minecraft:oak_leaves",
                    "item": False,
                    "properties": {"hardness": 0.2, "sounds": SOUND_LEAVES, "occludes": False},
                    "state_properties": {
                        "age": {"type": "enum", "values": ["0", "1", "2", "3", "4", "5", "6", "7"]}
                    },
                    "default_state": {"age": "0"},
                },
                loot_drop="",
            )
            write_loot_fruit(fid, f"{NS}:{tid}_leaves", f_item, f_count)
            counts["loot"] += 1
            tags_blocks["leaves"].append(f"{NS}:{fid}")

    # 3. Standalone items + unique fruit items + roasted nuts
    declared_items: set[str] = set()
    for name in STANDALONE_ITEMS:
        if name in declared_items:
            continue
        declared_items.add(name)
        if name == "maple_sap_bucket":
            add_item(name, template="minecraft:water_bucket")
        elif name in ("maple_syrup", "date_palm_juice", "sandalwood_oil", "dracaena_sap"):
            add_item(name, template="minecraft:honey_bottle")
        else:
            add_item(name, template="minecraft:paper")

    for name in sorted(fruit_item_ids):
        if name in declared_items:
            continue
        declared_items.add(name)
        add_item(name, template="minecraft:apple")

    for name in ROASTED_ITEMS:
        if name in declared_items:
            continue
        declared_items.add(name)
        add_item(name, template="minecraft:baked_potato")

    # 4. Core clean-room crafting & smelting recipes (26.4.1 string ingredient format)
    core_recipes = {
        "sawmill": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["#S#", "III", "###"],
            "key": {"#": "#minecraft:planks", "I": "minecraft:iron_ingot", "S": "minecraft:stonecutter"},
            "result": {"id": f"{NS}:sawmill", "count": 1},
        },
        "stripper": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["#L#", "III", "###"],
            "key": {"#": "#minecraft:planks", "I": "minecraft:iron_ingot", "L": "#minecraft:logs"},
            "result": {"id": f"{NS}:stripper", "count": 1},
        },
        "pollen_sifter": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["#S#", "IBI", "###"],
            "key": {
                "#": "#minecraft:planks",
                "I": "minecraft:iron_ingot",
                "S": "minecraft:sticky_piston",
                "B": "minecraft:brush",
            },
            "result": {"id": f"{NS}:pollen_sifter", "count": 1},
        },
        "time_traveller_display": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["###", "SGS", "###"],
            "key": {
                "#": f"{NS}:time_traveller_planks",
                "G": "minecraft:glass",
                "S": "minecraft:string",
            },
            "result": {"id": f"{NS}:time_traveller_display", "count": 1},
        },
        "cured_rubber": {
            "type": "minecraft:smelting",
            "ingredient": f"{NS}:rubber",
            "result": {"id": f"{NS}:cured_rubber", "count": 1},
            "experience": 0.1,
            "cookingtime": 120,
        },
        "maple_syrup": {
            "type": "minecraft:smelting",
            "ingredient": f"{NS}:maple_sap_bucket",
            "result": {"id": f"{NS}:maple_syrup", "count": 1},
            "experience": 0.15,
            "cookingtime": 200,
        },
        "sugar_from_maple_syrup": {
            "type": "minecraft:crafting_shapeless",
            "ingredients": [f"{NS}:maple_syrup"],
            "result": {"id": "minecraft:sugar", "count": 3},
        },
        "blue_dye_from_haematoxylin": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["##"],
            "key": {"#": f"{NS}:haematoxylin"},
            "result": {"id": "minecraft:blue_dye", "count": 2},
        },
        "purple_dye_from_haematoxylin": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["#", "#"],
            "key": {"#": f"{NS}:haematoxylin"},
            "result": {"id": "minecraft:purple_dye", "count": 2},
        },
        "sawdust_to_paper": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["###", "#W#", "###"],
            "key": {"#": f"{NS}:sawdust", "W": "minecraft:water_bucket"},
            "result": {"id": "minecraft:paper", "count": 3},
        },
    }
    for rname, rdata in core_recipes.items():
        cc.write_json(recipe_dir / f"{rname}.json", rdata)
        counts["recipes"] += 1

    # 4b. Roasting recipes (13 smelting + 13 smoking) for all declared `roasted_*` items
    for roasted in ROASTED_ITEMS:
        raw_item = roasted.removeprefix("roasted_")
        cc.write_json(
            recipe_dir / f"{roasted}_smelting.json",
            {
                "type": "minecraft:smelting",
                "category": "food",
                "ingredient": f"{NS}:{raw_item}",
                "result": {"id": f"{NS}:{roasted}", "count": 1},
                "experience": 0.1,
                "cookingtime": 120,
            },
        )
        cc.write_json(
            recipe_dir / f"{roasted}_smoking.json",
            {
                "type": "minecraft:smoking",
                "category": "food",
                "ingredient": f"{NS}:{raw_item}",
                "result": {"id": f"{NS}:{roasted}", "count": 1},
                "experience": 0.1,
                "cookingtime": 20,
            },
        )
        counts["recipes"] += 2

    # 5. Vanilla block & item tags
    for tname, values in tags_blocks.items():
        cc.write_json(mc_block_tags / f"{tname}.json", {"replace": False, "values": sorted(set(values))})
        counts["tags"] += 1
    for tname, values in tags_items.items():
        cc.write_json(mc_item_tags / f"{tname}.json", {"replace": False, "values": sorted(set(values))})
        counts["tags"] += 1

    return counts


def ensure_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" not in manifest:
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/productivetrees"])


def generate_cleanroom_assets() -> dict[str, int]:
    """Emit clean-room MC 26.4.1 items/*.json and minimal unqualified-ref model fixes (zero ARR PNGs)."""
    assets_ns = MOD_DIR / "assets" / NS
    items_out = assets_ns / "items"
    models_blk = assets_ns / "models" / "block"
    models_itm = assets_ns / "models" / "item"

    item_defs = 0
    item_model_overrides = {
        "brown_amber_puddle": f"{NS}:block/brown_amber/puddle2",
        "entity_spawner": f"{NS}:block/entity_spawner",
    }

    declared_block_items = [
        p.stem
        for p in sorted((DATA_DIR / NS / "horizon" / "block").glob("*.json"))
        if json.loads(p.read_text(encoding="utf-8")).get("item", True) is not False
    ]
    declared_standalone_items = [
        p.stem for p in sorted((DATA_DIR / NS / "horizon" / "item").glob("*.json"))
    ]
    for name in sorted(set(declared_block_items) | set(declared_standalone_items)):
        model_ref = item_model_overrides.get(name, f"{NS}:item/{name}")
        cc.write_json(
            items_out / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": model_ref}},
        )
        item_defs += 1

    model_fixes = 0

    def write_model(path: Path, data: dict) -> None:
        nonlocal model_fixes
        cc.write_json(path, data)
        model_fixes += 1

    # Clean-room snow-height puddle models with qualified minecraft: parent
    for height in (2, 4, 6, 8, 10, 12, 14):
        write_model(
            models_blk / "brown_amber" / f"puddle{height}.json",
            {
                "parent": f"minecraft:block/snow_height{height}",
                "textures": {
                    "particle": f"{NS}:block/leaves/brown_amber",
                    "texture": f"{NS}:block/leaves/brown_amber",
                },
            },
        )

    # Clean-room entity spawner model with qualified minecraft: parent
    write_model(
        models_blk / "entity_spawner.json",
        {
            "parent": "minecraft:block/cube_all",
            "textures": {"all": f"{NS}:block/empty"},
        },
    )

    # Clean-room tinted cube_column / cube_column_horizontal parents (preserving #end / #side vars)
    cube_faces_vertical = {
        "down": {"texture": "#down", "cullface": "down", "tintindex": 0},
        "up": {"texture": "#up", "cullface": "up", "tintindex": 0},
        "north": {"texture": "#north", "cullface": "north", "tintindex": 0},
        "south": {"texture": "#south", "cullface": "south", "tintindex": 0},
        "west": {"texture": "#west", "cullface": "west", "tintindex": 0},
        "east": {"texture": "#east", "cullface": "east", "tintindex": 0},
    }
    write_model(
        models_blk / "cube_column.json",
        {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": "#side",
                "down": "#end",
                "up": "#end",
                "north": "#side",
                "east": "#side",
                "south": "#side",
                "west": "#side",
            },
            "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": cube_faces_vertical}],
        },
    )
    cube_faces_horiz = {
        **cube_faces_vertical,
        "up": {"texture": "#up", "rotation": 180, "cullface": "up", "tintindex": 0},
    }
    write_model(
        models_blk / "cube_column_horizontal.json",
        {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": "#side",
                "down": "#end",
                "up": "#end",
                "north": "#side",
                "east": "#side",
                "south": "#side",
                "west": "#side",
            },
            "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": cube_faces_horiz}],
        },
    )

    # Clean-room two-layer fruiting leaves base model (preserving #all / #plant vars)
    write_model(
        models_blk / "fruit" / "base_fruit.json",
        {
            "parent": "minecraft:block/block",
            "textures": {"fruit": "#plant", "particle": "#all"},
            "elements": [
                {
                    "from": [0, 0, 0],
                    "to": [16, 16, 16],
                    "faces": {
                        d: {"uv": [0, 0, 16, 16], "texture": "#all", "cullface": d}
                        for d in ("down", "up", "north", "south", "west", "east")
                    },
                },
                {
                    "from": [0, 0, 0],
                    "to": [16, 16, 16],
                    "faces": {
                        d: {"uv": [0, 0, 16, 16], "texture": "#fruit", "tintindex": 1, "cullface": d}
                        for d in ("down", "up", "north", "south", "west", "east")
                    },
                },
            ],
        },
    )

    # Clean-room machine block models fixing unqualified vanilla texture refs in jar
    write_model(
        models_blk / "stripper.json",
        {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {
                "bottom": "minecraft:block/beehive_end",
                "side": "minecraft:block/stripped_spruce_log",
                "top": "minecraft:block/cauldron_top",
            },
        },
    )
    write_model(
        models_blk / "pollen_sifter.json",
        {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {
                "bottom": "minecraft:block/beehive_end",
                "side": "minecraft:block/cauldron_side",
                "top": "minecraft:block/piston_top_sticky",
            },
        },
    )

    # Clean-room generated item models fixing unqualified `item/generated` parent in jar
    for item_name, tex_name in (
        ("pollen", "pollen"),
        ("sawdust", "sawdust"),
        ("upgrade_pollen_sieve", "pollen_sieve"),
    ):
        write_model(
            models_itm / f"{item_name}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{tex_name}"},
            },
        )

    # Clean-room MC 26.4.1 block/item texture atlas listing all referenced jar textures
    atlas_textures = collect_referenced_textures(items_out)
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": res}
                for res in atlas_textures
            ]
        },
    )

    return {"item_defs": item_defs, "model_fixes": model_fixes, "atlas_sprites": len(atlas_textures)}


def collect_referenced_textures(items_out: Path) -> list[str]:
    """Walk all declared blockstates and item defs (preferring mod/ overrides over jar) to list referenced sprites."""
    used_models: set[str] = set()
    sprites: set[str] = set()
    with zipfile.ZipFile(JAR_PATH) as zf:
        znames = set(zf.namelist())

        def walk_model(mref: str) -> None:
            ns, path = mref.split(":", 1) if ":" in mref else (NS, mref)
            if ns != NS or path.startswith("builtin/") or path in used_models:
                return
            used_models.add(path)
            mod_p = MOD_DIR / "assets" / NS / "models" / f"{path}.json"
            if mod_p.is_file():
                mj = json.loads(mod_p.read_text(encoding="utf-8"))
            elif f"assets/{NS}/models/{path}.json" in znames:
                mj = json.loads(zf.read(f"assets/{NS}/models/{path}.json"))
            else:
                return
            parent = mj.get("parent")
            if isinstance(parent, str):
                walk_model(parent)
            for tv in (mj.get("textures") or {}).values():
                if isinstance(tv, str) and not tv.startswith("#"):
                    tns, tpath = tv.split(":", 1) if ":" in tv else ("minecraft", tv)
                    if tns == NS and (tpath.startswith("block/") or tpath.startswith("item/")):
                        if f"assets/{NS}/textures/{tpath}.png" in znames:
                            sprites.add(f"{NS}:{tpath}")

        for bf in sorted((DATA_DIR / NS / "horizon" / "block").glob("*.json")):
            bsp = f"assets/{NS}/blockstates/{bf.stem}.json"
            if bsp not in znames:
                continue
            bs = json.loads(zf.read(bsp))
            for v in (bs.get("variants") or {}).values():
                for it in (v if isinstance(v, list) else [v]):
                    if isinstance(it, dict) and isinstance(it.get("model"), str):
                        walk_model(it["model"])
            for p in bs.get("multipart") or []:
                app = p.get("apply")
                for it in (app if isinstance(app, list) else [app]):
                    if isinstance(it, dict) and isinstance(it.get("model"), str):
                        walk_model(it["model"])

        for itf in sorted(items_out.glob("*.json")):
            idef = json.loads(itf.read_text(encoding="utf-8"))
            model_obj = idef.get("model")
            if isinstance(model_obj, dict) and isinstance(model_obj.get("model"), str):
                walk_model(model_obj["model"])

    return sorted(sprites)


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    # Rebuild mod/assets/ from scratch with strictly clean-room JSON definitions (zero ARR PNGs/lang/sounds)
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)
    assets_dir.mkdir(parents=True, exist_ok=True)

    trees, poll_recipes, saw_recipes = load_facts(JAR_PATH)
    generate_catalog_rs(trees, poll_recipes, saw_recipes)
    counts = generate_horizon_data(trees)
    asset_counts = generate_cleanroom_assets()
    ensure_use_jar()
    print(
        f"[ARR_USE_JAR] catalog: trees={len(trees)} pollination={len(poll_recipes)} "
        f"sawmill={len(saw_recipes)} | data={counts} | cleanroom_assets={asset_counts} | jar=assets/productivetrees"
    )


if __name__ == "__main__":
    main()
