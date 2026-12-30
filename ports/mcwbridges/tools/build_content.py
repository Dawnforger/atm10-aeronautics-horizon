#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations for Macaw's Bridges (`mcwbridges`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar` ([[jar]] layer)
  for assets/mcwbridges, data/mcwbridges, and data/minecraft/tags.
- Generates Horizon registry declarations (data/mcwbridges/horizon/{block,item,creative_tab}/),
  thin 26.4.1 item-definition pointers (assets/mcwbridges/items/*.json), and mod/src/catalog.rs.
"""
from __future__ import annotations

import json
import re
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mcw-bridges-3.1.2-mc1.21.1neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "mcwbridges"
TAKE_PREFIXES = [
    "assets/mcwbridges",
    "data/mcwbridges/loot_table",
    "data/mcwbridges/tags",
    "data/minecraft/tags",
]

# ---------------------------------------------------------------------------
# Complete clean-room block/item specification matching ATM10A mcwbridges 3.1.2
# (id, kind, template, is_fuel)
# ---------------------------------------------------------------------------
# Kinds:
#   "bridge"       -> Bridge_Block (11 connection states, stone/glass/balustrade/asian_red)
#   "log_bridge"   -> Log_Bridge (11 connection states)
#   "iron_bridge"  -> Iron_Bridge (11 connection states)
#   "rope_bridge"  -> Bridge_Block_Rope (24 connection states x 2 facing td)
#   "bamboo_bridge"-> Bamboo_Bridge (24 connection states x 2 facing td)
#   "stair"        -> Bridge_Stairs (4 connection states x 4 facing)
#   "rail"         -> Rail_Bridge (4 facing x 2 powered)
#   "pier"         -> Bridge_Support (waterlogged boolean)
#   "light"        -> Bridge_Torch / Bridge_Lantern (4 facing x 2 lightstate, light=15)

BLOCKS: list[tuple[str, str, str, bool]] = [
    # --- Iron bridge family ---
    ("iron_bridge", "iron_bridge", "minecraft:iron_block", False),
    ("iron_bridge_pier", "pier", "minecraft:iron_block", False),
    ("iron_bridge_stair", "stair", "minecraft:iron_block", False),
    # --- Glass bridge family ---
    ("glass_bridge", "log_bridge", "minecraft:glass", False),
    ("glass_bridge_pier", "pier", "minecraft:glass", False),
    ("glass_bridge_stair", "stair", "minecraft:glass", False),
    # --- Asian red bridge family ---
    ("asian_red_bridge", "log_bridge", "minecraft:mangrove_planks", True),
    ("asian_red_bridge_pier", "pier", "minecraft:oak_planks", True),
    ("asian_red_bridge_stair", "stair", "minecraft:oak_planks", True),
    # --- Bridge lights ---
    ("bridge_torch", "light", "minecraft:oak_planks", False),
    ("bridge_lantern", "light", "minecraft:oak_planks", False),
    # --- Wooden families (log, rope, rail, pier, log stair, rope stair) ---
    *[
        entry
        for wood, tpl, fuel in [
            ("oak", "minecraft:oak_planks", True),
            ("birch", "minecraft:birch_planks", True),
            ("acacia", "minecraft:acacia_planks", True),
            ("spruce", "minecraft:spruce_planks", True),
            ("jungle", "minecraft:jungle_planks", True),
            ("dark_oak", "minecraft:dark_oak_planks", True),
            ("crimson", "minecraft:crimson_planks", True),
            ("warped", "minecraft:warped_planks", True),
            ("mangrove", "minecraft:mangrove_planks", True),
            ("cherry", "minecraft:cherry_planks", True),
        ]
        for entry in [
            (f"{wood}_log_bridge_middle", "log_bridge", tpl, fuel),
            (f"rope_{wood}_bridge", "rope_bridge", tpl, fuel),
            (f"{wood}_rail_bridge", "rail", tpl, fuel),
            (f"{wood}_bridge_pier", "pier", "minecraft:warped_planks" if wood == "mangrove" else tpl, fuel),
            (f"{wood}_log_bridge_stair", "stair", tpl, fuel),
            (f"{wood}_rope_bridge_stair", "stair", tpl, fuel),
        ]
    ],
    # --- Bamboo families ---
    ("bamboo_bridge", "bamboo_bridge", "minecraft:bamboo_planks", True),
    ("dry_bamboo_bridge", "bamboo_bridge", "minecraft:bamboo_planks", True),
    ("bamboo_bridge_pier", "pier", "minecraft:bamboo_planks", True),
    ("dry_bamboo_bridge_pier", "pier", "minecraft:bamboo_planks", True),
    ("bamboo_bridge_stair", "stair", "minecraft:bamboo_planks", True),
    ("dry_bamboo_bridge_stair", "stair", "minecraft:bamboo_planks", True),
    # --- Stone / brick families (bridge, balustrade, pier, stair) ---
    *[
        entry
        for base, bal, pier, stair, tpl in [
            ("brick_bridge", "balustrade_bricks_bridge", "brick_bridge_pier", "brick_bridge_stair", "minecraft:bricks"),
            ("sandstone_bridge", "balustrade_sandstone_bridge", "sandstone_bridge_pier", "sandstone_bridge_stair", "minecraft:sandstone"),
            ("stone_brick_bridge", "balustrade_stone_bricks_bridge", "stone_bridge_pier", "stone_brick_bridge_stair", "minecraft:stone_bricks"),
            ("orange_sandstone_bridge", "balustrade_orange_sandstone_bridge", "red_sandstone_bridge_pier", "red_sandstone_bridge_stair", "minecraft:red_sandstone"),
            ("blackstone_bridge", "balustrade_blackstone_bridge", "blackstone_bridge_pier", "blackstone_bridge_stair", "minecraft:blackstone"),
            ("mossy_stone_brick_bridge", "balustrade_mossy_stone_bricks_bridge", "mossy_stone_bridge_pier", "mossy_stone_bridge_stair", "minecraft:mossy_stone_bricks"),
            ("deepslate_brick_bridge", "balustrade_deepslate_bricks_bridge", "deepslate_brick_bridge_pier", "deepslate_brick_bridge_stair", "minecraft:deepslate_bricks"),
            ("deepslate_tile_bridge", "balustrade_deepslate_tiles_bridge", "deepslate_tile_bridge_pier", "deepslate_tile_bridge_stair", "minecraft:deepslate_tiles"),
            ("mud_brick_bridge", "balustrade_mud_bricks_bridge", "mud_brick_bridge_pier", "mud_brick_bridge_stair", "minecraft:mud_bricks"),
            ("cobblestone_bridge", "balustrade_cobblestone_bridge", "cobblestone_bridge_pier", "cobblestone_bridge_stair", "minecraft:cobblestone"),
            ("mossy_cobblestone_bridge", "balustrade_mossy_cobblestone_bridge", "mossy_cobblestone_bridge_pier", "mossy_cobblestone_bridge_stair", "minecraft:mossy_cobblestone"),
            ("andesite_bridge", "balustrade_andesite_bridge", "andesite_bridge_pier", "andesite_bridge_stair", "minecraft:andesite"),
            ("granite_bridge", "balustrade_granite_bridge", "granite_bridge_pier", "granite_bridge_stair", "minecraft:granite"),
            ("diorite_bridge", "balustrade_diorite_bridge", "diorite_bridge_pier", "diorite_bridge_stair", "minecraft:diorite"),
            ("prismarine_bricks_bridge", "balustrade_prismarine_bricks_bridge", "prismarine_bricks_bridge_pier", "prismarine_bricks_bridge_stair", "minecraft:prismarine_bricks"),
            ("nether_bricks_bridge", "balustrade_nether_bricks_bridge", "nether_bricks_bridge_pier", "nether_bricks_bridge_stair", "minecraft:nether_bricks"),
            ("end_stone_bricks_bridge", "balustrade_end_stone_bricks_bridge", "end_stone_bricks_bridge_pier", "end_stone_bricks_bridge_stair", "minecraft:end_stone_bricks"),
        ]
        for entry in [
            (base, "bridge", tpl, False),
            (bal, "bridge", tpl, False),
            (pier, "pier", tpl, False),
            (stair, "stair", tpl, False),
        ]
    ],
]

# Verify cherry_log_bridge_stair & cherry_rope_bridge_stair fuel status matches upstream ItemInit:
# Upstream has cherry_log_bridge_stair and cherry_rope_bridge_stair as FuelBlockItemWithInfo (300 ticks).
# Already True above.

# ---------------------------------------------------------------------------
# Exact VoxelShape builders (pixel coordinates divided by 16.0)
# ---------------------------------------------------------------------------
def b(x0: float, y0: float, z0: float, x1: float, y1: float, z1: float) -> list[float]:
    return [round(v / 16.0, 6) for v in (x0, y0, z0, x1, y1, z1)]


BRIDGE_CONNS = [
    "base", "middle_ns", "middle_ew",
    "corner_ne", "corner_nw", "corner_se", "corner_sw",
    "side_n", "side_e", "side_s", "side_w",
]
ROPE_CONNS = [
    "base", "middle_ns", "middle_ew",
    "middle_end_n", "middle_end_e", "middle_end_s", "middle_end_w",
    "corner_ne", "corner_nw", "corner_se", "corner_sw",
    "side_n", "side_e", "side_s", "side_w",
    "end_n_left", "end_n_right", "end_e_left", "end_e_right",
    "end_s_left", "end_s_right", "end_w_left", "end_w_right",
    "base_toggled",
]
STAIR_CONNS = ["base", "double", "left", "right"]
DIRS = ["north", "south", "east", "west"]
LIGHT_STATES = ["bridge", "stair"]


def make_bridge_shapes(base_box: list[float], side_boxes: dict[str, list[float]]) -> dict:
    s0, s90, s180, s270 = side_boxes["0"], side_boxes["90"], side_boxes["180"], side_boxes["270"]
    return {
        "properties": ["connection"],
        "values": {
            "base": [base_box],
            "corner_ne": [base_box, s0, s90],
            "corner_nw": [base_box, s270, s0],
            "corner_se": [base_box, s180, s90],
            "corner_sw": [base_box, s180, s270],
            "middle_ew": [base_box, s0, s180],
            "middle_ns": [base_box, s90, s270],
            "side_n": [base_box, s0],
            "side_e": [base_box, s90],
            "side_s": [base_box, s180],
            "side_w": [base_box, s270],
        },
        "default": [base_box],
    }


def make_rope_shapes(base_box: list[float], side_boxes: dict[str, list[float]]) -> dict:
    s0, s90, s180, s270 = side_boxes["0"], side_boxes["90"], side_boxes["180"], side_boxes["270"]
    values = {
        "base": [base_box],
        "base_toggled": [base_box],
        "corner_ne": [base_box, s0, s90],
        "corner_nw": [base_box, s270, s0],
        "corner_se": [base_box, s180, s90],
        "corner_sw": [base_box, s180, s270],
        "middle_ew": [base_box, s0, s180],
        "middle_ns": [base_box, s90, s270],
        "middle_end_n": [base_box, s0, s180],
        "middle_end_s": [base_box, s0, s180],
        "middle_end_e": [base_box, s90, s270],
        "middle_end_w": [base_box, s90, s270],
        "side_n": [base_box, s0],
        "side_e": [base_box, s90],
        "side_s": [base_box, s180],
        "side_w": [base_box, s270],
        "end_n_left": [base_box, s0],
        "end_n_right": [base_box, s0],
        "end_e_left": [base_box, s90],
        "end_e_right": [base_box, s90],
        "end_s_left": [base_box, s180],
        "end_s_right": [base_box, s180],
        "end_w_left": [base_box, s270],
        "end_w_right": [base_box, s270],
    }
    return {"properties": ["connection"], "values": values, "default": [base_box]}


BRIDGE_BASE = b(0, 0, 0, 15.99, 4, 15.99)
BRIDGE_COLL_BASE = b(0, 0, 0, 15.99, 3, 15.99)
BRIDGE_COLL_SIDES = {
    "0": b(0, 2, 15, 16, 25, 16),
    "90": b(0, 2, 0, 1, 25, 16),
    "180": b(0, 2, 0, 16, 25, 1),
    "270": b(15, 2, 0, 16, 25, 16),
}

STONE_OUTLINE_SIDES = {
    "0": b(0, 3, 13, 16, 16, 16),
    "90": b(0, 3, 0, 3, 16, 16),
    "180": b(0, 3, 0, 16, 16, 3),
    "270": b(13, 3, 0, 16, 16, 16),
}
LOG_OUTLINE_SIDES = {
    "0": b(0, 2, 14, 16, 15, 16),
    "90": b(0, 2, 0, 2, 15, 16),
    "180": b(0, 2, 0, 16, 15, 2),
    "270": b(14, 2, 0, 16, 15, 16),
}
IRON_OUTLINE_SIDES = {
    "0": b(0, 1, 15, 16, 16, 16),
    "90": b(0, 1, 0, 1, 16, 16),
    "180": b(0, 1, 0, 16, 16, 1),
    "270": b(15, 1, 0, 16, 16, 16),
}
ROPE_OUTLINE_SIDES = {
    "0": b(0, 2, 15, 16, 16, 16),
    "90": b(0, 2, 0, 1, 16, 16),
    "180": b(0, 2, 0, 16, 16, 1),
    "270": b(15, 2, 0, 16, 16, 16),
}

STAIR_BASE_SHAPES = {
    "north": [b(0, 0, 0, 16, 8, 16), b(0, 8, 0, 8, 16, 16)],
    "east": [b(0, 0, 0, 16, 8, 16), b(0, 8, 0, 16, 16, 8)],
    "south": [b(0, 0, 0, 16, 8, 16), b(8, 8, 0, 16, 16, 16)],
    "west": [b(0, 0, 0, 16, 8, 16), b(0, 8, 8, 16, 16, 16)],
}

STAIR_OUTLINE_TABLE = {
    "properties": ["facing"],
    "values": STAIR_BASE_SHAPES,
}

LIGHT_SHAPES = {
    "bridge_torch": {
        "properties": ["facing", "lightstate"],
        "values": {
            "east,bridge": [b(6.2, 0, 0, 9.8, 8, 2.8)],
            "south,bridge": [b(13.2, 0, 6.2, 16, 8, 9.8)],
            "west,bridge": [b(6.2, 0, 13.2, 9.8, 8, 16)],
            "north,bridge": [b(0, 0, 6.2, 2.8, 8, 9.8)],
            "east,stair": [b(6.2, 6, 0, 9.8, 16, 2.8)],
            "south,stair": [b(13.2, 6, 6.2, 16, 16, 9.8)],
            "west,stair": [b(6.2, 6, 13.2, 9.8, 16, 16)],
            "north,stair": [b(0, 6, 6.2, 2.8, 16, 9.8)],
        },
    },
    "bridge_lantern": {
        "properties": ["facing", "lightstate"],
        "values": {
            "east,bridge": [b(5.5, 0, 0, 10.5, 7, 4)],
            "south,bridge": [b(12, 0, 5.5, 16, 7, 10.5)],
            "west,bridge": [b(5.5, 0, 12, 10.5, 7, 16)],
            "north,bridge": [b(0, 0, 5.5, 4, 7, 10.5)],
            "east,stair": [b(5.5, 7, 0, 10.5, 16, 4)],
            "south,stair": [b(12, 7, 5.5, 16, 16, 10.5)],
            "west,stair": [b(5.5, 7, 12, 10.5, 16, 16)],
            "north,stair": [b(0, 7, 5.5, 4, 16, 10.5)],
        },
    },
}


def build_block_decl(block_id: str, kind: str, template: str, is_fuel: bool) -> dict:
    decl: dict = {
        "template": template,
        "properties": {
            "occludes": False,
        },
    }
    if is_fuel:
        decl["components"] = {
            "minecraft:cooking_fuel": {
                "burn_time": 300,
                "speed_multiplier": 1.0,
            }
        }
    if kind in ("bridge", "log_bridge", "iron_bridge"):
        decl["state_properties"] = {
            "connection": {"type": "enum", "values": BRIDGE_CONNS},
        }
        decl["default_state"] = {"connection": "base"}
        sides = (
            STONE_OUTLINE_SIDES if kind == "bridge"
            else LOG_OUTLINE_SIDES if kind == "log_bridge"
            else IRON_OUTLINE_SIDES
        )
        decl["shapes"] = make_bridge_shapes(BRIDGE_BASE, sides)
        decl["collision_shapes"] = make_bridge_shapes(BRIDGE_COLL_BASE, BRIDGE_COLL_SIDES)
    elif kind in ("rope_bridge", "bamboo_bridge"):
        decl["state_properties"] = {
            "connection": {"type": "enum", "values": ROPE_CONNS},
            "facing": {"type": "enum", "values": ["east", "north"]},
        }
        decl["default_state"] = {"connection": "base", "facing": "north"}
        sides = STONE_OUTLINE_SIDES if kind == "bamboo_bridge" else ROPE_OUTLINE_SIDES
        decl["shapes"] = make_rope_shapes(BRIDGE_BASE, sides)
        decl["collision_shapes"] = make_rope_shapes(BRIDGE_COLL_BASE, BRIDGE_COLL_SIDES)
    elif kind == "stair":
        decl["state_properties"] = {
            "connection": {"type": "enum", "values": STAIR_CONNS},
            "facing": {"type": "enum", "values": DIRS},
        }
        decl["default_state"] = {"connection": "base", "facing": "north"}
        decl["shapes"] = STAIR_OUTLINE_TABLE
    elif kind == "rail":
        decl["state_properties"] = {
            "facing": {"type": "enum", "values": DIRS},
            "powered": {"type": "boolean"},
        }
        decl["default_state"] = {"facing": "north", "powered": "false"}
        decl["shapes"] = {"default": [b(0, 0.1, 0, 16, 16, 16)]}
    elif kind == "pier":
        decl["state_properties"] = {
            "waterlogged": {"type": "boolean"},
        }
        decl["default_state"] = {"waterlogged": "false"}
        decl["shapes"] = {"default": [b(0, 0.01, 0, 16, 16, 16)]}
    elif kind == "light":
        decl["properties"].update({
            "hardness": 0.0,
            "explosion_resistance": 2.0,
            "light": 15,
            "sounds": "minecraft:oak_planks",
        })
        decl["state_properties"] = {
            "facing": {"type": "enum", "values": DIRS},
            "lightstate": {"type": "enum", "values": LIGHT_STATES},
        }
        decl["default_state"] = {"facing": "north", "lightstate": "bridge"}
        decl["shapes"] = LIGHT_SHAPES[block_id]
        decl["collision_shapes"] = {"default": []}
    else:
        raise ValueError(f"Unknown block kind: {kind}")
    return decl


def generate_catalog_rs(out_path: Path) -> None:
    variant = {
        "bridge": "BlockKind::Bridge",
        "log_bridge": "BlockKind::LogBridge",
        "iron_bridge": "BlockKind::IronBridge",
        "rope_bridge": "BlockKind::RopeBridge",
        "bamboo_bridge": "BlockKind::BambooBridge",
        "stair": "BlockKind::Stair",
        "rail": "BlockKind::Rail",
        "pier": "BlockKind::Pier",
        "light": "BlockKind::Light",
    }
    lines = [
        "//! Generated by tools/build_content.py — do not edit by hand.",
        "//! Complete catalog of all 145 blocks and 146 items in Macaw's Bridges (`mcwbridges`).",
        "",
        "use crate::rules::BlockKind;",
        "",
        "/// Entry describing one registered Macaw's Bridges block.",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
        "pub struct BlockEntry {",
        "    pub id: &'static str,",
        "    pub kind: BlockKind,",
        "    pub is_fuel: bool,",
        "}",
        "",
        f"/// All {len(BLOCKS)} registered blocks in `mcwbridges`.",
        "pub const ALL_BLOCKS: &[BlockEntry] = &[",
    ]
    for bid, kind, _tpl, is_fuel in BLOCKS:
        lines.append(
            f'    BlockEntry {{ id: "{bid}", kind: {variant[kind]}, is_fuel: {str(is_fuel).lower()} }},'
        )
    lines.append("];")
    lines.append("")
    lines.append("/// The standalone non-block item `mcwbridges:pliers`.")
    lines.append('pub const PLIERS_ID: &str = "pliers";')
    lines.append("")
    lines.append("/// Look up a block entry by bare id (without `mcwbridges:` prefix) or full id.")
    lines.append("pub fn find_block(id: &str) -> Option<&'static BlockEntry> {")
    lines.append('    let bare = id.strip_prefix("mcwbridges:").unwrap_or(id);')
    lines.append("    ALL_BLOCKS.iter().find(|b| b.id == bare)")
    lines.append("}")
    lines.append("")
    out_path.write_text("\n".join(lines), encoding="utf-8")


def convert_ingredient_26_4_1(ing: object) -> object:
    """Convert a 1.21.1 recipe ingredient object into MC 26.4.1 flat string format."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, list):
        return [convert_ingredient_26_4_1(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and len(ing) == 1:
            return str(ing["item"])
        if "tag" in ing and len(ing) == 1:
            tag = str(ing["tag"])
            return tag if tag.startswith("#") else f"#{tag}"
    raise ValueError(f"Unsupported recipe ingredient shape: {ing!r}")


def convert_recipes_and_advancements() -> tuple[int, int]:
    """Generate MC 26.4.1 flat-string recipes and advancements from the upstream jar.

    The upstream jar is kept in [[jar]] for assets, loot_table, and tags, while recipes
    and recipe advancements are excluded from `take` so Horizon only sees valid 26.4.1 JSON.
    """
    recipe_count = 0
    adv_count = 0
    recipe_ids: set[str] = set()
    with zipfile.ZipFile(JAR_PATH, "r") as zf:
        for name in sorted(zf.namelist()):
            if name.startswith(f"data/{NS}/recipe/") and name.endswith(".json"):
                recipe_ids.add(f"{NS}:{Path(name).stem}")
                raw = json.loads(zf.read(name).decode("utf-8"))
                out = dict(raw)
                rtype = out.get("type")
                if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
                    out["key"] = {k: convert_ingredient_26_4_1(v) for k, v in out["key"].items()}
                elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
                    out["ingredients"] = [convert_ingredient_26_4_1(v) for v in out["ingredients"]]
                elif rtype == "minecraft:stonecutting" and "ingredient" in out:
                    out["ingredient"] = convert_ingredient_26_4_1(out["ingredient"])
                rel = name.replace(f"data/{NS}/", "", 1)
                cc.write_json(MOD_DIR / "data" / NS / rel, out)
                recipe_count += 1

        for name in sorted(zf.namelist()):
            if name.startswith(f"data/{NS}/advancement/") and name.endswith(".json"):
                raw = json.loads(zf.read(name).decode("utf-8"))
                out = dict(raw)
                # Fix upstream typo: iron_bridge advancement references mcwbridges:iron_bridge,
                # whereas the actual recipe file is mcwbridges:iron_bridge_middle.
                def fix_recipe_id(rid: str) -> str:
                    if rid == f"{NS}:iron_bridge" and rid not in recipe_ids and f"{NS}:iron_bridge_middle" in recipe_ids:
                        return f"{NS}:iron_bridge_middle"
                    return rid

                rewards = out.get("rewards")
                if isinstance(rewards, dict) and isinstance(rewards.get("recipes"), list):
                    r = dict(rewards)
                    r["recipes"] = [fix_recipe_id(str(x)) for x in r["recipes"]]
                    out["rewards"] = r

                criteria = out.get("criteria")
                if isinstance(criteria, dict):
                    new_criteria = {}
                    for ck, cv in criteria.items():
                        c = dict(cv)
                        if c.get("trigger") == "minecraft:recipe_unlocked" and isinstance(c.get("conditions"), dict):
                            cond = dict(c["conditions"])
                            if "recipe" in cond:
                                cond["recipes"] = fix_recipe_id(str(cond.pop("recipe")))
                            elif "recipes" in cond and isinstance(cond["recipes"], str):
                                cond["recipes"] = fix_recipe_id(cond["recipes"])
                            c["conditions"] = cond
                        new_criteria[ck] = c
                    out["criteria"] = new_criteria

                rel = name.replace(f"data/{NS}/", "", 1)
                cc.write_json(MOD_DIR / "data" / NS / rel, out)
                adv_count += 1

    return recipe_count, adv_count


def ensure_use_jar() -> None:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    desired_take = "take = [" + ", ".join(f'"{p}"' for p in TAKE_PREFIXES) + "]"
    if "[[jar]]" not in text:
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
        print(f"[ARR] Wired [[jar]] for {JAR_PATH.name} with take={TAKE_PREFIXES}")
    elif re.search(r"^take\s*=\s*\[[^\]]*\]", text, re.M):
        new_text = re.sub(r"^take\s*=\s*\[[^\]]*\]", desired_take, text, count=1, flags=re.M)
        if new_text != text:
            manifest.write_text(new_text, encoding="utf-8")
            print(f"[ARR] Updated [[jar]] take={TAKE_PREFIXES}")
        else:
            print(f"[ARR] [[jar]] already configured in horizon-mod.toml")
    else:
        print(f"[ARR] [[jar]] already configured in horizon-mod.toml")


def main() -> None:
    # Sanity check count
    assert len(BLOCKS) == 145, f"Expected 145 blocks, got {len(BLOCKS)}"
    ids = [b[0] for b in BLOCKS]
    assert len(ids) == len(set(ids)), "Duplicate block IDs!"

    # Clean ONLY our own generated directories — never touch upstream jar files
    for rel in (
        f"data/{NS}/horizon",
        f"data/{NS}/recipe",
        f"data/{NS}/advancement",
        f"assets/{NS}/items",
    ):
        d = MOD_DIR / rel
        if d.exists():
            shutil.rmtree(d)

    # Wire external [[jar]] passive layer if absent
    ensure_use_jar()

    # 1. Generate 145 Horizon block declarations
    for bid, kind, tpl, is_fuel in BLOCKS:
        decl = build_block_decl(bid, kind, tpl, is_fuel)
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", decl)

    # 2. Generate standalone item declaration: pliers
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "item" / "pliers.json",
        {"template": "minecraft:iron_ingot", "max_stack_size": 1},
    )

    # 3. Generate creative tab containing all 146 items
    tab_items = [f"{NS}:pliers"] + [f"{NS}:{bid}" for bid, *_ in BLOCKS]
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": "itemGroup.mcwbridges",
            "icon": f"{NS}:iron_bridge",
            "items": tab_items,
        },
    )

    # 4. Generate thin clean-room 26.4.1 item-definition pointers referencing the [[jar]] models
    for item_id in ["pliers"] + ids:
        cc.write_item_definition(MOD_DIR, NS, item_id)

    # 5. Convert 254 recipes and 146 recipe advancements to MC 26.4.1 schema
    recipe_count, adv_count = convert_recipes_and_advancements()

    # 6. Generate mod/src/catalog.rs so Rust rules and registrations stay in exact sync
    generate_catalog_rs(MOD_DIR / "src" / "catalog.rs")

    fuel_count = sum(1 for *_, f in BLOCKS if f)
    print(
        f"[OK] Generated {len(BLOCKS)} blocks ({fuel_count} fuel), 1 item (pliers), "
        f"1 creative tab, {len(tab_items)} 26.4.1 item pointers, {recipe_count} recipes, "
        f"{adv_count} advancements, and catalog.rs"
    )


if __name__ == "__main__":
    main()
