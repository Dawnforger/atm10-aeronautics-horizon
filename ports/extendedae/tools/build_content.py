#!/usr/bin/env python3
"""Generate Horizon 26.4.1 mod/assets, mod/data, and mod/src/optional_data.rs for ExtendedAE.

Asset policy: PERMISSIVE_EXTRACT (LGPL-3.0, GlodBlock).
Keeps upstream attribution in NOTICE (bundled into mod/NOTICE and mod/src/notice.rs).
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

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ExtendedAE-1.21-2.2.35-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "extendedae"

# Recipe types registered natively by ExtendedAE or vanilla Minecraft.
ALLOWED_RECIPE_TYPES = {
    "minecraft:crafting_shaped",
    "minecraft:crafting_shapeless",
    "minecraft:smelting",
    "minecraft:blasting",
    "extendedae:crystal_assembler",
    "extendedae:circuit_cutter",
    "extendedae:crystal_fixer",
}

# Namespaces present when ExtendedAE runs standalone on Horizon.
AVAILABLE_MODS = {"minecraft", "extendedae", "c"}

# External mod namespaces whose references must be gated in optional_data.rs.
FOREIGN_MOD_NS = ("ae2", "ae2wtlib", "mekanism", "appflux", "appliede", "appmek", "megacells")

# Common tags that are only populated when AE2 is installed (unresolved standalone on Horizon).
AE2_COMMON_TAGS = ("#c:gems/fluix", "#c:dusts/fluix", "#c:dusts/quartz")

# All 35 blocks from assets/extendedae/blockstates/*.json with Horizon templates & properties.
FACING_6 = {"facing": {"type": "enum", "values": ["north", "south", "east", "west", "up", "down"]}}
FACING_4 = {"facing": {"type": "enum", "values": ["north", "south", "east", "west"]}}
SPIN_4 = {"spin": {"type": "enum", "values": ["0", "1", "2", "3"]}}
COLOR_17 = {"color": {"type": "enum", "values": [str(i) for i in range(17)]}}
PUSH_DIR = {"push_direction": {"type": "enum", "values": ["all", "down", "east", "north", "south", "up", "west"]}}
FRAME_SHAPE = {"shape": {"type": "enum", "values": ["block", "column_x", "column_y", "column_z"]}}

BLOCKS: dict[str, dict] = {
    # Assembler Matrix multiblock blocks
    "assembler_matrix_frame": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
        "state_properties": {**FRAME_SHAPE, "powered": {"type": "boolean"}},
        "default_state": {"shape": "block", "powered": "false"},
    },
    "assembler_matrix_wall": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
    },
    "assembler_matrix_glass": {
        "template": "minecraft:glass",
        "properties": {
            "hardness": 2.2,
            "explosion_resistance": 11.9,
            "sounds": "minecraft:glass",
            "occludes": False,
            "skip_same_block_faces": True,
        },
    },
    "assembler_matrix_pattern": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
    },
    "assembler_matrix_crafter": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
    },
    "assembler_matrix_speed": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
    },
    # ExtendedAE crafting & processing machines
    "crystal_assembler": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
        "state_properties": {**FACING_6, **SPIN_4, "working": {"type": "boolean"}},
        "default_state": {"facing": "north", "spin": "0", "working": "false"},
    },
    "circuit_cutter": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
        "state_properties": {**FACING_6, **SPIN_4, "working": {"type": "boolean"}},
        "default_state": {"facing": "north", "spin": "0", "working": "false"},
    },
    "crystal_fixer": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block", "occludes": False},
        "state_properties": FACING_6,
        "default_state": {"facing": "north"},
    },
    "caner": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
        "state_properties": {**FACING_6, **SPIN_4},
        "default_state": {"facing": "north", "spin": "0"},
    },
    "ingredient_buffer": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
    },
    "machine_frame": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
    },
    # Extended AE2 machines
    "ex_charger": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block", "occludes": False},
        "state_properties": {**FACING_6, **SPIN_4},
        "default_state": {"facing": "north", "spin": "0"},
    },
    "ex_drive": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
        "state_properties": {**FACING_6, **SPIN_4},
        "default_state": {"facing": "north", "spin": "0"},
    },
    "ex_inscriber": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block", "occludes": False},
        "state_properties": {**FACING_6, **SPIN_4},
        "default_state": {"facing": "north", "spin": "0"},
    },
    "ex_io_port": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
        "state_properties": {**FACING_6, **SPIN_4, "powered": {"type": "boolean"}},
        "default_state": {"facing": "north", "spin": "0", "powered": "false"},
    },
    "ex_molecular_assembler": {
        "template": "minecraft:glass",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block", "occludes": False},
    },
    "ex_interface": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
    },
    "ex_emc_interface": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
    },
    "oversize_interface": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
    },
    "ex_pattern_provider": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
        "state_properties": PUSH_DIR,
        "default_state": {"push_direction": "all"},
    },
    # Wireless networking blocks
    "wireless_connect": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
        "state_properties": {**COLOR_17, "connected": {"type": "boolean"}},
        "default_state": {"color": "16", "connected": "false"},
    },
    "wireless_hub": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 2.2, "explosion_resistance": 11.9, "sounds": "minecraft:iron_block"},
        "state_properties": {**COLOR_17, "connected": {"type": "boolean"}},
        "default_state": {"color": "16", "connected": "false"},
    },
    # Entro storage & budding blocks
    "entro_block": {
        "template": "minecraft:amethyst_block",
        "properties": {"hardness": 3.0, "explosion_resistance": 8.0, "sounds": "minecraft:amethyst_block"},
    },
    "silicon_block": {
        "template": "minecraft:iron_block",
        "properties": {"hardness": 3.0, "explosion_resistance": 8.0, "sounds": "minecraft:iron_block"},
    },
    "entro_budding_fully": {
        "template": "minecraft:budding_amethyst",
        "properties": {"hardness": 3.0, "explosion_resistance": 8.0, "sounds": "minecraft:amethyst_block", "random_ticks": True, "push_reaction": "POPPED"},
    },
    "entro_budding_mostly": {
        "template": "minecraft:budding_amethyst",
        "properties": {"hardness": 3.0, "explosion_resistance": 8.0, "sounds": "minecraft:amethyst_block", "random_ticks": True, "push_reaction": "POPPED"},
    },
    "entro_budding_half": {
        "template": "minecraft:budding_amethyst",
        "properties": {"hardness": 3.0, "explosion_resistance": 8.0, "sounds": "minecraft:amethyst_block", "random_ticks": True, "push_reaction": "POPPED"},
    },
    "entro_budding_hardly": {
        "template": "minecraft:budding_amethyst",
        "properties": {"hardness": 3.0, "explosion_resistance": 8.0, "sounds": "minecraft:amethyst_block", "random_ticks": True, "push_reaction": "POPPED"},
    },
    # Entro clusters & buds (amethyst cluster template already has facing + waterlogged)
    "entro_cluster": {
        "template": "minecraft:amethyst_cluster",
        "properties": {"hardness": 1.5, "light": 5, "sounds": "minecraft:amethyst_cluster", "occludes": False},
    },
    "entro_cluster_large": {
        "template": "minecraft:large_amethyst_bud",
        "properties": {"hardness": 1.5, "light": 4, "sounds": "minecraft:large_amethyst_bud", "occludes": False},
    },
    "entro_cluster_medium": {
        "template": "minecraft:medium_amethyst_bud",
        "properties": {"hardness": 1.5, "light": 2, "sounds": "minecraft:medium_amethyst_bud", "occludes": False},
    },
    "entro_cluster_small": {
        "template": "minecraft:small_amethyst_bud",
        "properties": {"hardness": 1.5, "light": 1, "sounds": "minecraft:small_amethyst_bud", "occludes": False},
    },
    # Easter-egg decorative blocks
    "fishbig": {
        "template": "minecraft:stone",
        "properties": {"hardness": 1.0, "explosion_resistance": 3.0, "sounds": "minecraft:white_wool", "occludes": False},
        "state_properties": FACING_4,
        "default_state": {"facing": "north"},
    },
    "mddyue": {
        "template": "minecraft:stone",
        "properties": {"hardness": 1.0, "explosion_resistance": 3.0, "sounds": "minecraft:white_wool", "occludes": False},
        "state_properties": FACING_4,
        "default_state": {"facing": "north"},
    },
}

# All 45 standalone items from assets/extendedae/models/item/*.json (minus the 35 block items).
STANDALONE_ITEMS: dict[str, dict] = {
    # Materials & processors
    "entro_crystal": {"template": "minecraft:amethyst_shard"},
    "entro_dust": {"template": "minecraft:glowstone_dust"},
    "entro_ingot": {"template": "minecraft:iron_ingot"},
    "entro_seed": {"template": "minecraft:wheat_seeds"},
    "entro_shard": {"template": "minecraft:amethyst_shard"},
    "quartz_blend": {"template": "minecraft:sugar"},
    "concurrent_processor": {"template": "minecraft:paper"},
    "concurrent_processor_press": {"template": "minecraft:iron_ingot", "max_stack_size": 1},
    "concurrent_processor_print": {"template": "minecraft:paper"},
    # Tools & utility items
    "me_packing_tape": {"template": "minecraft:paper", "max_stack_size": 1, "components": {"minecraft:max_damage": 64}},
    "package": {"template": "minecraft:paper", "max_stack_size": 1},
    "pattern_modifier": {"template": "minecraft:paper", "max_stack_size": 1},
    "config_modifier": {"template": "minecraft:paper", "max_stack_size": 1},
    "wireless_tool": {"template": "minecraft:compass", "max_stack_size": 1},
    "wireless_ex_pat": {"template": "minecraft:compass", "max_stack_size": 1, "rarity": "uncommon"},
    # Storage cells
    "infinity_cobblestone_cell": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "infinity_water_cell": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "void_cell": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "uncommon"},
    # Upgrade items
    "drive_upgrade": {"template": "minecraft:paper"},
    "interface_upgrade": {"template": "minecraft:paper"},
    "io_bus_upgrade": {"template": "minecraft:paper"},
    "pattern_provider_upgrade": {"template": "minecraft:paper"},
    "pattern_terminal_upgrade": {"template": "minecraft:paper"},
    "wireless_connector_upgrade": {"template": "minecraft:paper"},
    "emc_interface_upgrade": {"template": "minecraft:paper"},
    "emc_io_bus_upgrade": {"template": "minecraft:paper"},
    # Cable parts
    "ex_interface_part": {"template": "minecraft:paper"},
    "ex_emc_interface_part": {"template": "minecraft:paper"},
    "oversize_interface_part": {"template": "minecraft:paper"},
    "ex_pattern_provider_part": {"template": "minecraft:paper"},
    "ex_pattern_access_part": {"template": "minecraft:paper"},
    "ex_export_bus_part": {"template": "minecraft:paper"},
    "ex_import_bus_part": {"template": "minecraft:paper"},
    "ex_emc_export_bus_part": {"template": "minecraft:paper"},
    "ex_emc_import_bus_part": {"template": "minecraft:paper"},
    "active_formation_plane": {"template": "minecraft:paper"},
    "smart_annihilation_plane": {"template": "minecraft:paper"},
    "mod_export_bus": {"template": "minecraft:paper"},
    "mod_storage_bus": {"template": "minecraft:paper"},
    "tag_export_bus": {"template": "minecraft:paper"},
    "tag_storage_bus": {"template": "minecraft:paper"},
    "precise_export_bus": {"template": "minecraft:paper"},
    "precise_storage_bus": {"template": "minecraft:paper"},
    "threshold_export_bus": {"template": "minecraft:paper"},
    "threshold_level_emitter": {"template": "minecraft:paper"},
}

# Explicit lang entries missing as flat keys in upstream (upstream uses infinity_cell_name format string).
EXTRA_LANG = {
    "item.extendedae.infinity_cobblestone_cell": "ME Infinity Cobblestone Cell",
    "item.extendedae.infinity_water_cell": "ME Infinity Water Cell",
}


def loot_condition_26(condition: dict) -> dict | str:
    kind = condition.get("condition")
    if kind == "minecraft:match_tool":
        predicate = condition.get("predicate", {})
        if predicate.get("items") in ("minecraft:shears", ["minecraft:shears"]):
            return "minecraft:tool/can_shear"
        if "minecraft:silk_touch" in json.dumps(predicate):
            return "minecraft:tool/can_silk_touch"
    if kind == "minecraft:block_state_property":
        return {
            "type": "minecraft:match_block",
            "blocks": condition["block"],
            "state": condition.get("properties", {}),
        }
    out: dict = {"type": kind}
    for k, v in condition.items():
        if k == "term":
            out[k] = loot_condition_26(v)
        elif k == "terms":
            out[k] = [loot_condition_26(c) for c in v]
        elif k != "condition":
            out[k] = loot_26(v)
    return out


def loot_26(node):
    """Convert 1.21.1 loot table JSON into Horizon 26.4.1 schema (int rolls/count, condition, modifier)."""
    if isinstance(node, list):
        return [loot_26(n) for n in node]
    if not isinstance(node, dict):
        return node
    out: dict = {}
    for key, value in node.items():
        if key == "conditions":
            if not value:
                continue
            conds = [loot_condition_26(c) for c in value]
            out["condition"] = conds[0] if len(conds) == 1 else {"type": "minecraft:all_of", "terms": conds}
        elif key == "functions":
            if not value:
                continue
            out["modifier"] = [
                loot_26({("type" if k == "function" else k): v for k, v in f.items()}) for f in value
            ]
        elif key in ("rolls", "count") and isinstance(value, float) and value.is_integer():
            out[key] = int(value)
        elif key == "bonus_rolls" and not value:
            continue
        elif key in ("neoforge:conditions", "forge:conditions"):
            continue
        else:
            out[key] = loot_26(value)
    return out


def flatten_ingredient_26(ing: object) -> object:
    """Convert MC 1.21.1 crafting ingredient objects to MC 26.4.1 flat string format."""
    if isinstance(ing, list):
        return [flatten_ingredient_26(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and len(ing) == 1:
            return ing["item"]
        if "tag" in ing and len(ing) == 1:
            tag = ing["tag"]
            return tag if tag.startswith("#") else f"#{tag}"
    return ing


def flatten_recipe_26(obj: dict) -> dict:
    """Convert MC 1.21.1 vanilla crafting/smelting/blasting recipes to MC 26.4.1 flat strings."""
    rtype = obj.get("type", "")
    if rtype not in (
        "minecraft:crafting_shaped",
        "minecraft:crafting_shapeless",
        "minecraft:smelting",
        "minecraft:blasting",
    ):
        return obj
    out = dict(obj)
    if "key" in out and isinstance(out["key"], dict):
        out["key"] = {k: flatten_ingredient_26(v) for k, v in out["key"].items()}
    if "ingredients" in out and isinstance(out["ingredients"], list):
        out["ingredients"] = [flatten_ingredient_26(x) for x in out["ingredients"]]
    if "ingredient" in out:
        out["ingredient"] = flatten_ingredient_26(out["ingredient"])
    return out


def convert_advancement_26(obj: dict) -> dict:
    """Convert MC 1.21.1 advancement JSON to MC 26.4.1 (`recipe_unlocked.conditions.recipe` -> `recipes`)."""
    out = dict(obj)
    criteria = out.get("criteria")
    if isinstance(criteria, dict):
        new_crit = {}
        for k, v in criteria.items():
            if isinstance(v, dict) and v.get("trigger") == "minecraft:recipe_unlocked":
                nv = dict(v)
                cond = nv.get("conditions")
                if isinstance(cond, dict) and "recipe" in cond:
                    ncond = dict(cond)
                    ncond["recipes"] = ncond.pop("recipe")
                    nv["conditions"] = ncond
                new_crit[k] = nv
            else:
                new_crit[k] = v
        out["criteria"] = new_crit
    return out


def collect_required_mods(obj: object, conds: list | None = None) -> list[str]:
    """Return sorted list of external mod IDs referenced by `obj` or its `neoforge:conditions`."""
    mods: set[str] = set()

    def scan_cond(c: dict) -> None:
        t = c.get("type", "")
        if t in ("neoforge:mod_loaded", "forge:mod_loaded"):
            mid = c.get("modid", "")
            if mid and mid not in AVAILABLE_MODS:
                mods.add(mid)
        elif t in ("neoforge:and", "forge:and", "neoforge:or", "forge:or"):
            for v in c.get("values", []):
                if isinstance(v, dict):
                    scan_cond(v)

    for c in conds or []:
        if isinstance(c, dict):
            scan_cond(c)

    raw = json.dumps(obj)
    for ns in FOREIGN_MOD_NS:
        if f'"{ns}:' in raw or f'"#{ns}:' in raw:
            mods.add(ns)
    for tag in AE2_COMMON_TAGS:
        if f'"{tag}"' in raw:
            mods.add("ae2")
    return sorted(mods)


def eval_config_conditions(conds: list) -> bool:
    """Evaluate non-mod-loaded conditions (e.g. `extendedae:config`, `neoforge:false`)."""
    for c in conds:
        if not isinstance(c, dict):
            continue
        t = c.get("type", "")
        if t == "extendedae:config":
            if c.get("config_id") != "assembler_circuit":
                return False
        elif t in ("neoforge:false", "forge:false"):
            return False
    return True


def normalize_model(path_name: str, obj: dict) -> dict:
    """Normalize NeoForge custom loaders, missing namespaces, and cross-mod parents/textures."""
    if path_name == "assets/extendedae/models/item/me_packing_tape.json":
        return {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": "extendedae:item/packing_tool"},
        }

    loader = obj.get("loader")
    if loader == "extendedae:assembler_matrix_glass":
        return {
            "parent": "minecraft:block/cube_all",
            "textures": {"all": "extendedae:block/assembler_matrix/glass/full"},
        }
    if loader == "extendedae:ex_drive":
        return {
            "parent": "minecraft:block/orientable",
            "textures": {
                "front": "extendedae:block/extended_drive/drive_inside",
                "side": "extendedae:block/extended_drive/ex_drive_side",
                "top": "extendedae:block/extended_drive/ex_drive_top",
            },
        }
    if loader in (
        "extendedae:active_formation_plane",
        "extendedae:active_formation_plane_on",
        "extendedae:smart_annihilation_plane",
        "extendedae:smart_annihilation_plane_on",
    ):
        obj = dict(obj)
        obj.pop("loader", None)
        obj.pop("base", None)
        obj.pop("plane", None)
        if not obj.get("parent"):
            obj["parent"] = "minecraft:block/cube_all"
        return obj

    obj = dict(obj)
    obj.pop("render_type", None)

    parent = obj.get("parent", "")
    if isinstance(parent, str) and parent.startswith("appliede:"):
        tex = obj.get("textures", {}).get("front", "extendedae:part/ex_emc_interface")
        if path_name.startswith("assets/extendedae/models/item/"):
            return {"parent": "minecraft:item/generated", "textures": {"layer0": tex}}
        return {"parent": "minecraft:block/cube_all", "textures": {"all": tex}}

    # Normalize ae2: model parents and missing ae2: textures to valid local/vanilla refs.
    if isinstance(parent, str) and parent.startswith("ae2:"):
        if "spatial_io_port" in parent:
            obj["parent"] = "minecraft:block/cube_bottom_top"
        elif "molecular_assembler" in parent:
            obj["parent"] = "minecraft:block/cube_all"
            if "all" not in obj.get("textures", {}):
                obj["textures"] = {"all": "extendedae:block/ex_molecular_assembler"}
        elif "block/cube" in parent or "block/orientable" in parent:
            obj["parent"] = "minecraft:block/cube_all"
            if "all" not in obj.get("textures", {}):
                texs = obj.get("textures", {})
                first = next((v for v in texs.values() if isinstance(v, str)), "extendedae:block/machine_frame")
                obj["textures"] = {"all": first}
        elif "item/generated" in parent or path_name.startswith("assets/extendedae/models/item/"):
            texs = obj.get("textures", {})
            first = next((v for v in texs.values() if isinstance(v, str) and v.startswith("extendedae:")), None)
            if first:
                return {"parent": "minecraft:item/generated", "textures": {"layer0": first}}
        elif path_name.startswith("assets/extendedae/models/part/"):
            texs = obj.get("textures", {})
            first = next((v for v in texs.values() if isinstance(v, str) and v.startswith("extendedae:")), "extendedae:block/machine_frame")
            return {"parent": "minecraft:block/cube_all", "textures": {"all": first}}

    # Prefix bare vanilla parents (e.g. "block/block", "block/orientable", "block/cube") with "minecraft:".
    parent = obj.get("parent")
    if isinstance(parent, str) and parent and ":" not in parent:
        obj["parent"] = f"minecraft:{parent}"

    # Remap specific missing ae2:* textures not bundled inside the ExtendedAE jar.
    texture_fallbacks = {
        "ae2:block/generics/bottom": "extendedae:block/ex_io_port_bottom",
        "ae2:block/generics/top": "extendedae:block/extended_drive/ex_drive_top",
        "ae2:block/drive/drive_front": "extendedae:block/extended_drive/drive_inside",
        "ae2:block/drive/drive_inside_top": "extendedae:block/extended_drive/ex_drive_top",
        "ae2:part/pattern_access_terminal": "extendedae:part/ex_pattern_access_terminal",
    }
    drop_overlay_textures = {
        "ae2:item/storage_cell_led",
        "ae2:item/tool_base",
    }
    if "textures" in obj and isinstance(obj["textures"], dict):
        new_tex = {}
        for k, v in obj["textures"].items():
            if v in drop_overlay_textures:
                continue
            new_tex[k] = texture_fallbacks.get(v, v)
        if not new_tex:
            new_tex = {"layer0": "extendedae:block/machine_frame"}
        obj["textures"] = new_tex
        if path_name.startswith("assets/extendedae/models/item/") and "layer0" not in new_tex and "layer1" in new_tex:
            new_tex["layer0"] = new_tex.pop("layer1")
    return obj


def rust_raw_str(text: str) -> str:
    """Wrap arbitrary UTF-8 text in a Rust raw string literal with enough `#` delimiters."""
    hashes = 1
    while f'"{"#" * hashes}' in text:
        hashes += 1
    fence = "#" * hashes
    return f'r{fence}"{text}"{fence}'


def write_optional_data_rs(entries: list[tuple[str, list[str], str]]) -> None:
    """Emit mod/src/optional_data.rs inlining cross-mod recipes and advancements."""
    lines = [
        "//! Cross-mod recipes and advancements gated on optional mod dependencies.",
        "//!",
        "//! Generated by `tools/build_content.py`. Inline literals keep `.hmod` self-contained",
        "//! with zero `include_bytes!` escapes and zero foreign namespace leaks in active `data/`.",
        "",
        "/// One gated datapack file contributed via `Hooks::data_pack_files`.",
        "pub struct OptionalDataEntry {",
        "    /// Horizon overlay key (`<kind>/<namespace>:<path>`, without `.json`).",
        "    pub path: &'static str,",
        "    /// Every mod ID in this list must be loaded for the entry to be contributed.",
        "    pub required_mods: &'static [&'static str],",
        "    /// Normalized JSON payload.",
        "    pub json: &'static str,",
        "}",
        "",
        "/// All cross-mod ExtendedAE recipes and dependent advancements.",
        "pub const ENTRIES: &[OptionalDataEntry] = &[",
    ]
    for overlay_key, req_mods, payload in entries:
        mods_lit = ", ".join(f'"{m}"' for m in req_mods)
        lines.append("    OptionalDataEntry {")
        lines.append(f'        path: "{overlay_key}",')
        lines.append(f"        required_mods: &[{mods_lit}],")
        lines.append(f"        json: {rust_raw_str(payload)},")
        lines.append("    },")
    lines.extend([
        "];",
        "",
        "/// Return `(overlay_key, json_bytes)` for every entry whose `required_mods` are all loaded.",
        "pub fn entries_for_mods(loaded_mod_ids: &[&str]) -> Vec<(String, Vec<u8>)> {",
        "    ENTRIES",
        "        .iter()",
        "        .filter(|e| e.required_mods.iter().all(|m| loaded_mod_ids.contains(m)))",
        "        .map(|e| (e.path.to_string(), e.json.as_bytes().to_vec()))",
        "        .collect()",
        "}",
        "",
    ])
    out_path = MOD_DIR / "src" / "optional_data.rs"
    out_path.write_text("\n".join(lines), encoding="utf-8")


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    assets_dir = MOD_DIR / "assets"
    data_dir = MOD_DIR / "data"
    clean_dir(assets_dir)
    clean_dir(data_dir)

    stats = {
        "assets": 0,
        "item_defs": 0,
        "blocks_declared": 0,
        "items_declared": 0,
        "recipes_active": 0,
        "recipes_gated": 0,
        "recipes_dropped": 0,
        "loot_tables": 0,
        "tags": 0,
        "advancements_active": 0,
        "advancements_gated": 0,
    }

    active_recipe_ids: set[str] = set()
    gated_recipe_mods: dict[str, list[str]] = {}
    optional_entries: list[tuple[str, list[str], str]] = []

    with zipfile.ZipFile(JAR_PATH) as z:
        # 1. Extract ExtendedAE assets only (skip ae2guide and unused ae2 textures).
        for name in z.namelist():
            if not name.startswith("assets/extendedae/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 3:
                continue
            folder = parts[2]
            if folder == "ae2guide":
                continue
            raw = z.read(name)
            dest = MOD_DIR / name
            if folder == "models" and name.endswith(".json"):
                obj = json.loads(raw.decode("utf-8"))
                obj = normalize_model(name, obj)
                cc.write_json(dest, obj)
            elif folder == "lang" and name.endswith("en_us.json"):
                lang = json.loads(raw.decode("utf-8"))
                if "itemGroup.extendedae" in lang:
                    lang["itemGroup.extendedae.extendedae"] = lang["itemGroup.extendedae"]
                lang.update(EXTRA_LANG)
                cc.write_json(dest, lang)
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
            stats["assets"] += 1

        # 2. Emit blocks atlas covering block/, item/, and part/ textures (for all 19 part sprites).
        cc.write_json(
            MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
            {
                "sources": [
                    {"type": "directory", "source": "block", "prefix": "block/"},
                    {"type": "directory", "source": "item", "prefix": "item/"},
                    {"type": "directory", "source": "part", "prefix": "part/"},
                ]
            },
        )
        stats["assets"] += 1

        # 3. Pass 1: Loot tables, tags, and recipes (separating standalone vs gated cross-mod).
        advancement_blobs: list[tuple[str, dict]] = []
        for name in sorted(z.namelist()):
            if not name.startswith("data/") or name.endswith("/") or not name.endswith(".json"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns not in ("extendedae", "ae2", "c", "minecraft"):
                continue
            try:
                obj = json.loads(z.read(name).decode("utf-8"))
            except Exception:
                continue

            if folder == "recipe" and ns == "extendedae":
                if not isinstance(obj, dict):
                    stats["recipes_dropped"] += 1
                    continue
                conds = obj.pop("neoforge:conditions", None) or []
                obj.pop("forge:conditions", None)
                if not eval_config_conditions(conds):
                    stats["recipes_dropped"] += 1
                    continue
                rtype = obj.get("type", "")
                if rtype not in ALLOWED_RECIPE_TYPES:
                    stats["recipes_dropped"] += 1
                    continue
                obj = flatten_recipe_26(obj)
                rec_rel = name.removeprefix("data/extendedae/recipe/").removesuffix(".json")
                rec_id = f"extendedae:{rec_rel}"
                req_mods = collect_required_mods(obj, conds)
                if req_mods:
                    overlay_key = f"recipe/{rec_id}"
                    payload = json.dumps(obj, separators=(",", ":"), ensure_ascii=False)
                    optional_entries.append((overlay_key, req_mods, payload))
                    gated_recipe_mods[rec_id] = req_mods
                    stats["recipes_gated"] += 1
                else:
                    cc.write_json(MOD_DIR / name, obj)
                    active_recipe_ids.add(rec_id)
                    stats["recipes_active"] += 1
            elif folder == "loot_table" and ns == "extendedae":
                cc.write_json(MOD_DIR / name, loot_26(obj))
                stats["loot_tables"] += 1
            elif folder == "tags":
                if ns == "ae2":
                    if "data_component_type" in name:
                        continue
                    tag_rel = name.removeprefix("data/ae2/tags/").removesuffix(".json")
                    payload = json.dumps(obj, separators=(",", ":"), ensure_ascii=False)
                    optional_entries.append((f"tags/ae2:{tag_rel}", ["ae2"], payload))
                    continue
                cc.write_json(MOD_DIR / name, obj)
                stats["tags"] += 1
            elif folder == "advancement" and ns == "extendedae":
                advancement_blobs.append((name, obj))

        # 4. Pass 2: Advancements (after all recipes are classified).
        for name, obj in advancement_blobs:
            conds = obj.pop("neoforge:conditions", None) or []
            obj.pop("forge:conditions", None)
            obj = convert_advancement_26(obj)
            adv_rel = name.removeprefix("data/extendedae/advancement/").removesuffix(".json")
            adv_id = f"extendedae:{adv_rel}"
            rewards_recipes = (obj.get("rewards") or {}).get("recipes") or []
            if rewards_recipes:
                rec_id = rewards_recipes[0]
                if rec_id in active_recipe_ids:
                    req_mods = collect_required_mods(obj, conds)
                    if req_mods:
                        payload = json.dumps(obj, separators=(",", ":"), ensure_ascii=False)
                        optional_entries.append((f"advancement/{adv_id}", req_mods, payload))
                        stats["advancements_gated"] += 1
                    else:
                        cc.write_json(MOD_DIR / name, obj)
                        stats["advancements_active"] += 1
                elif rec_id in gated_recipe_mods:
                    req_mods = sorted(set(gated_recipe_mods[rec_id]) | set(collect_required_mods(obj, conds)))
                    payload = json.dumps(obj, separators=(",", ":"), ensure_ascii=False)
                    optional_entries.append((f"advancement/{adv_id}", req_mods, payload))
                    stats["advancements_gated"] += 1
                # else: recipe was dropped (unsupported foreign recipe type), drop its unlock advancement too.
            else:
                req_mods = collect_required_mods(obj, conds)
                if req_mods:
                    payload = json.dumps(obj, separators=(",", ":"), ensure_ascii=False)
                    optional_entries.append((f"advancement/{adv_id}", req_mods, payload))
                    stats["advancements_gated"] += 1
                else:
                    cc.write_json(MOD_DIR / name, obj)
                    stats["advancements_active"] += 1

    # 5. Write inline optional_data.rs for cross-mod recipes and advancements.
    optional_entries.sort(key=lambda e: e[0])
    write_optional_data_rs(optional_entries)

    # 6. Ensure Horizon 26.4.1 item model definitions exist for all 80 items (35 blocks + 45 standalone).
    all_items = sorted(set(BLOCKS.keys()) | set(STANDALONE_ITEMS.keys()))
    for item_id in all_items:
        model_path = MOD_DIR / "assets" / NS / "models" / "item" / f"{item_id}.json"
        if not model_path.exists():
            cc.write_json(
                model_path,
                {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/{item_id}"}},
            )
        cc.write_item_definition(MOD_DIR, NS, item_id, f"{NS}:item/{item_id}")
        stats["item_defs"] += 1

    # 7. Write Horizon 26.4.1 block declarations.
    for block_id, spec in sorted(BLOCKS.items()):
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", spec)
        stats["blocks_declared"] += 1

    # 8. Write Horizon 26.4.1 item declarations.
    for item_id, spec in sorted(STANDALONE_ITEMS.items()):
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json", spec)
        stats["items_declared"] += 1

    # 9. Write Horizon 26.4.1 creative tab declaration.
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "extendedae.json",
        {
            "title": "itemGroup.extendedae.extendedae",
            "icon": f"{NS}:crystal_assembler",
            "items": [f"{NS}:{i}" for i in all_items],
        },
    )

    # 10. Copy NOTICE into mod/ and embed mod/src/notice.rs so attribution ships inside .hmod.
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.exists():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")
        (MOD_DIR / "src" / "notice.rs").write_text(
            '//! Upstream attribution bundled inside `.hmod`.\n\n'
            '/// Full `NOTICE` text for ExtendedAE (LGPL-3.0, GlodBlock).\n'
            'pub const NOTICE: &str = include_str!("../NOTICE");\n',
            encoding="utf-8",
        )

    # Confirm no foreign namespace leaked into active data/ and no 1.21.1 `recipe` key in advancements.
    leaks = []
    for p in sorted((MOD_DIR / "data").rglob("*.json")):
        txt = p.read_text(encoding="utf-8")
        for ns in FOREIGN_MOD_NS:
            if f'"{ns}:' in txt or f'"#{ns}:' in txt:
                leaks.append((str(p.relative_to(MOD_DIR)), ns))
        if "/advancement/" in str(p) and '"recipe":' in txt:
            raise RuntimeError(f"1.21.1 advancement key 'recipe' left in {p}")
    for key, _mods, payload in optional_entries:
        if key.startswith("advancement/") and '"recipe":' in payload:
            raise RuntimeError(f"1.21.1 advancement key 'recipe' left in optional_data {key}")
    if leaks:
        raise RuntimeError(f"Foreign namespace leaked into active data/: {leaks[:10]}")

    print(f"[PERMISSIVE_EXTRACT] {stats} licenses={licenses} leaks=0")


if __name__ == "__main__":
    main()
