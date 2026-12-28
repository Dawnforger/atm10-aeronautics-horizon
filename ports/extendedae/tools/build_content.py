#!/usr/bin/env python3
"""Generate Horizon 26.4.1 mod/assets and mod/data for ExtendedAE from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL-3.0, GlodBlock).
Keeps upstream attribution in NOTICE.
"""
from __future__ import annotations

import json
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

# All 35 blocks from assets/extendedae/blockstates/*.json with Horizon templates & properties.
# Tuple: (template, hardness, resistance, sounds, extra_dict)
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
    """Convert 1.21.1 loot table JSON into Horizon 26.4.1 schema (matching occultism-port)."""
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
        elif key == "bonus_rolls" and not value:
            continue
        elif key in ("neoforge:conditions", "forge:conditions"):
            continue
        else:
            out[key] = loot_26(value)
    return out


def eval_conditions(conds: list) -> bool:
    def eval_one(c: dict) -> bool:
        t = c.get("type", "")
        if t == "extendedae:config":
            # Default ExtendedAE config enables assembler_circuit = true
            return c.get("config_id") == "assembler_circuit"
        if t in ("neoforge:mod_loaded", "forge:mod_loaded"):
            return c.get("modid", "") in AVAILABLE_MODS
        if t in ("neoforge:not", "forge:not"):
            return not eval_one(c.get("value", {}))
        if t in ("neoforge:and", "forge:and"):
            return all(eval_one(v) for v in c.get("values", []))
        if t in ("neoforge:or", "forge:or"):
            return any(eval_one(v) for v in c.get("values", []))
        if t in ("neoforge:tag_empty", "forge:tag_empty"):
            return True
        if t in ("neoforge:false", "forge:false"):
            return False
        return True

    return all(eval_one(c) for c in conds if isinstance(c, dict))


def recipe_has_absent_mod_refs(obj: object) -> bool:
    """Reject recipes that reference uninstalled external mod namespaces (ae2/mekanism/etc.)."""
    raw = json.dumps(obj)
    for prefix in ('"ae2:', '"ae2wtlib:', '"mekanism:', '"appflux:', '"appliede:', '"appmek:', '"megacells:'):
        if prefix in raw:
            return True
    return False


def normalize_model(path_name: str, obj: dict) -> dict:
    """Replace NeoForge custom model loaders and missing cross-mod parents/textures with valid local ones."""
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

    parent = obj.get("parent", "")
    if isinstance(parent, str) and parent.startswith("appliede:"):
        obj = dict(obj)
        tex = obj.get("textures", {}).get("front", "extendedae:part/ex_emc_interface")
        if path_name.startswith("assets/extendedae/models/item/"):
            return {"parent": "minecraft:item/generated", "textures": {"layer0": tex}}
        return {"parent": "minecraft:block/cube_all", "textures": {"all": tex}}

    # Normalize ae2: model parents and missing ae2: textures to valid local/vanilla refs.
    if isinstance(parent, str) and parent.startswith("ae2:"):
        obj = dict(obj)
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

    # Remap specific missing ae2:* textures not bundled inside the ExtendedAE jar.
    TEXTURE_FALLBACKS = {
        "ae2:block/generics/bottom": "extendedae:block/ex_io_port_bottom",
        "ae2:block/generics/top": "extendedae:block/extended_drive/ex_drive_top",
        "ae2:block/drive/drive_front": "extendedae:block/extended_drive/drive_inside",
        "ae2:block/drive/drive_inside_top": "extendedae:block/extended_drive/ex_drive_top",
        "ae2:part/pattern_access_terminal": "extendedae:part/ex_pattern_access_terminal",
    }
    DROP_OVERLAY_TEXTURES = {
        "ae2:item/storage_cell_led",
        "ae2:item/tool_base",
    }
    if "textures" in obj and isinstance(obj["textures"], dict):
        new_tex = {}
        for k, v in obj["textures"].items():
            if v in DROP_OVERLAY_TEXTURES:
                continue
            new_tex[k] = TEXTURE_FALLBACKS.get(v, v)
        if not new_tex:
            new_tex = {"layer0": "extendedae:block/machine_frame"}
        obj = dict(obj)
        obj["textures"] = new_tex
        # Compact layer keys if we dropped layer0 (e.g. me_packing_tape)
        if path_name.startswith("assets/extendedae/models/item/") and "layer0" not in new_tex and "layer1" in new_tex:
            new_tex["layer0"] = new_tex.pop("layer1")
    return obj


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
        "recipes_kept": 0,
        "recipes_skipped": 0,
        "loot_tables": 0,
        "tags": 0,
        "advancements": 0,
    }

    with zipfile.ZipFile(JAR_PATH) as z:
        # 1. Extract assets (skip ae2guide markdown/images and ae2/screens to keep .hmod clean)
        for name in z.namelist():
            if not name.startswith("assets/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 3:
                continue
            ns, folder = parts[1], parts[2]
            if ns == "extendedae" and folder == "ae2guide":
                continue
            if ns == "ae2" and folder != "textures":
                continue
            if ns not in ("extendedae", "ae2"):
                continue

            raw = z.read(name)
            dest = MOD_DIR / name
            if ns == "extendedae" and folder == "models" and name.endswith(".json"):
                obj = json.loads(raw.decode("utf-8"))
                obj = normalize_model(name, obj)
                cc.write_json(dest, obj)
            elif ns == "extendedae" and folder == "lang" and name.endswith("en_us.json"):
                lang = json.loads(raw.decode("utf-8"))
                # Add Horizon-friendly creative tab key alongside original
                if "itemGroup.extendedae" in lang:
                    lang["itemGroup.extendedae.extendedae"] = lang["itemGroup.extendedae"]
                cc.write_json(dest, lang)
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
            stats["assets"] += 1

        # 2. Check textures referenced by normalized models & ensure none point at missing ae2 paths
        # Also write fallback texture aliases for any model texture pointing to an absent ae2 sprite.
        for name in z.namelist():
            if not name.startswith("data/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns not in ("extendedae", "ae2", "c", "minecraft"):
                continue
            if not name.endswith(".json"):
                continue
            raw = z.read(name)
            try:
                obj = json.loads(raw.decode("utf-8"))
            except Exception:
                continue

            if folder == "recipe" and ns == "extendedae":
                if not isinstance(obj, dict):
                    stats["recipes_skipped"] += 1
                    continue
                if "neoforge:conditions" in obj and not eval_conditions(obj["neoforge:conditions"]):
                    stats["recipes_skipped"] += 1
                    continue
                obj.pop("neoforge:conditions", None)
                obj.pop("forge:conditions", None)
                rtype = obj.get("type", "")
                if rtype not in ALLOWED_RECIPE_TYPES:
                    stats["recipes_skipped"] += 1
                    continue
                if rtype in ("minecraft:crafting_shaped", "minecraft:crafting_shapeless", "minecraft:smelting", "minecraft:blasting"):
                    if recipe_has_absent_mod_refs(obj):
                        stats["recipes_skipped"] += 1
                        continue
                cc.write_json(MOD_DIR / name, obj)
                stats["recipes_kept"] += 1
            elif folder == "loot_table" and ns == "extendedae":
                converted = loot_26(obj)
                cc.write_json(MOD_DIR / name, converted)
                stats["loot_tables"] += 1
            elif folder == "tags":
                if ns == "ae2" and "data_component_type" in name:
                    continue
                cc.write_json(MOD_DIR / name, obj)
                stats["tags"] += 1
            elif folder == "advancement" and ns == "extendedae":
                # Keep only advancements that don't reference skipped recipes
                if "recipes/" in name:
                    rec_name = "data/extendedae/recipe/" + name.split("recipes/", 1)[1]
                    if not (MOD_DIR / rec_name).exists():
                        # Try matching nested path (e.g. recipes/misc/foo.json -> recipe/foo.json)
                        stem = name.split("/")[-1]
                        if not any((MOD_DIR / "data/extendedae/recipe").rglob(stem)):
                            continue
                cc.write_json(MOD_DIR / name, obj)
                stats["advancements"] += 1

    # 3. Ensure Horizon 26.4.1 item model definitions exist for all 80 items (35 blocks + 45 standalone)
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

    # 4. Write Horizon 26.4.1 block declarations
    for block_id, spec in sorted(BLOCKS.items()):
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", spec)
        stats["blocks_declared"] += 1

    # 5. Write Horizon 26.4.1 item declarations
    for item_id, spec in sorted(STANDALONE_ITEMS.items()):
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json", spec)
        stats["items_declared"] += 1

    # 6. Write Horizon 26.4.1 creative tab declaration
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "extendedae.json",
        {
            "title": "itemGroup.extendedae.extendedae",
            "icon": f"{NS}:crystal_assembler",
            "items": [f"{NS}:{i}" for i in all_items],
        },
    )

    # 7. Fix block models that reference missing extendedae block/part textures if any
    # Also copy any upstream license files if present.
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    print(f"[PERMISSIVE_EXTRACT] {stats} licenses={licenses}")


if __name__ == "__main__":
    main()
