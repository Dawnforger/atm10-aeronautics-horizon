#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Advanced AE from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL-3.0)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/AdvancedAE-1.6.12-1.21.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["advanced_ae", "ae2", "curios"]
AVAILABLE_NAMESPACES = {"minecraft", "advanced_ae", "c"}
ALLOWED_RECIPE_TYPES = {
    "minecraft:crafting_shaped",
    "minecraft:crafting_shapeless",
    "minecraft:stonecutting",
    "advanced_ae:reaction",
}

BLOCKS = [
    "adv_pattern_provider",
    "data_entangler",
    "quantum_accelerator",
    "quantum_alloy_block",
    "quantum_alloy_slab",
    "quantum_alloy_stairs",
    "quantum_alloy_wall",
    "quantum_core",
    "quantum_crafter",
    "quantum_infusion_block",
    "quantum_multi_threader",
    "quantum_storage_128",
    "quantum_storage_256",
    "quantum_structure",
    "quantum_unit",
    "reaction_chamber",
    "small_adv_pattern_provider",
]

STANDALONE_ITEMS = [
    "adv_pattern_encoder",
    "adv_pattern_provider_capacity_upgrade",
    "adv_pattern_provider_part",
    "adv_pattern_provider_upgrade",
    "adv_processing_pattern",
    "advanced_io_bus_part",
    "attack_speed_card",
    "auto_feeding_card",
    "auto_stock_card",
    "camo_card",
    "evasion_card",
    "flight_card",
    "flight_drift_card",
    "hp_buffer_card",
    "import_export_bus_part",
    "jump_height_card",
    "lava_immunity_card",
    "luck_card",
    "magnet_card",
    "night_vision_card",
    "pick_craft_card",
    "portable_workbench_card",
    "printed_quantum_processor",
    "quantum_alloy",
    "quantum_alloy_plate",
    "quantum_boots",
    "quantum_chestplate",
    "quantum_crafter_terminal",
    "quantum_helmet",
    "quantum_infused_dust",
    "quantum_infusion_bucket",
    "quantum_leggings",
    "quantum_processor",
    "quantum_processor_press",
    "quantum_storage_component",
    "quantum_upgrade_base",
    "reach_card",
    "recharging_card",
    "regeneration_card",
    "shattered_singularity",
    "small_adv_pattern_provider_part",
    "sprint_speed_card",
    "step_assist_card",
    "stock_export_bus_part",
    "strength_card",
    "swim_speed_card",
    "throughput_monitor",
    "throughput_monitor_configurator",
    "walk_speed_card",
    "water_breathing_card",
    "wireless_quantum_crafter_terminal",
]

# Quantum Alloy armor piece definitions (equippable + Netherite-tier+ stats).
ARMOR_SPECS = {
    "quantum_helmet": ("minecraft:netherite_helmet", "head", "helmet", 4.0, 4.0, 0.1, 600),
    "quantum_chestplate": ("minecraft:netherite_chestplate", "chest", "chestplate", 9.0, 4.0, 0.1, 880),
    "quantum_leggings": ("minecraft:netherite_leggings", "legs", "leggings", 7.0, 4.0, 0.1, 825),
    "quantum_boots": ("minecraft:netherite_boots", "feet", "boots", 4.0, 4.0, 0.1, 715),
}

PUSH_DIRS = ["all", "north", "south", "east", "west", "up", "down"]
FACING_DIRS = ["north", "south", "east", "west", "up", "down"]


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_horizon_blocks() -> int:
    out_dir = MOD_DIR / "data" / "advanced_ae" / "horizon" / "block"
    out_dir.mkdir(parents=True, exist_ok=True)
    for b in BLOCKS:
        if b == "quantum_alloy_slab":
            spec = {"template": "minecraft:waxed_cut_copper_slab", "item": True}
        elif b == "quantum_alloy_stairs":
            spec = {"template": "minecraft:waxed_cut_copper_stairs", "item": True}
        elif b == "quantum_alloy_wall":
            spec = {
                "template": "minecraft:cobblestone_wall",
                "item": True,
                "properties": {"hardness": 5.0, "explosion_resistance": 6.0, "requires_tool": True},
            }
        elif b == "quantum_infusion_block":
            spec = {
                "template": "minecraft:glass",
                "item": False,
                "properties": {
                    "hardness": 100.0,
                    "explosion_resistance": 100.0,
                    "occludes": False,
                    "replaceable": True,
                },
            }
        elif b == "quantum_structure":
            spec = {
                "template": "minecraft:glass",
                "item": True,
                "properties": {
                    "hardness": 3.0,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:glass",
                    "occludes": False,
                    "requires_tool": False,
                },
            }
        elif b == "quantum_core":
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 3.0,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:iron_block",
                    "occludes": False,
                    "requires_tool": False,
                },
                "state_properties": {
                    "formed": {"type": "boolean", "default": False},
                    "powered": {"type": "boolean", "default": False},
                    "multiblocked": {"type": "boolean", "default": False},
                },
            }
        elif b in {
            "data_entangler",
            "quantum_accelerator",
            "quantum_multi_threader",
            "quantum_storage_128",
            "quantum_storage_256",
            "quantum_unit",
        }:
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 3.0,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": False,
                },
                "state_properties": {
                    "formed": {"type": "boolean", "default": False},
                },
            }
        elif b == "reaction_chamber":
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 3.5,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:iron_block",
                    "occludes": False,
                    "requires_tool": False,
                },
                "state_properties": {
                    "working": {"type": "boolean", "default": False},
                },
            }
        elif b == "quantum_crafter":
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 3.5,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": False,
                },
                "state_properties": {
                    "facing": {"type": "enum", "values": FACING_DIRS, "default": "north"},
                    "spin": {"type": "enum", "values": ["0", "1", "2", "3"], "default": "0"},
                    "working": {"type": "boolean", "default": False},
                },
            }
        elif b in {"adv_pattern_provider", "small_adv_pattern_provider"}:
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 3.0,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": False,
                },
                "state_properties": {
                    "push_direction": {"type": "enum", "values": PUSH_DIRS, "default": "all"},
                },
            }
        else:
            # quantum_alloy_block
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 5.0,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
            }
        cc.write_json(out_dir / f"{b}.json", spec)
    return len(BLOCKS)


def write_horizon_items() -> int:
    out_dir = MOD_DIR / "data" / "advanced_ae" / "horizon" / "item"
    out_dir.mkdir(parents=True, exist_ok=True)
    for item in STANDALONE_ITEMS:
        if item in ARMOR_SPECS:
            template, slot, attr_suffix, armor, toughness, kb_res, max_dmg = ARMOR_SPECS[item]
            spec = {
                "template": template,
                "rarity": "epic",
                "components": {
                    "minecraft:max_damage": max_dmg,
                    "minecraft:enchantable": {"value": 15},
                    "minecraft:repairable": {"items": "advanced_ae:quantum_alloy_plate"},
                    "minecraft:attribute_modifiers": [
                        {
                            "type": "minecraft:armor",
                            "amount": armor,
                            "id": f"minecraft:armor.{attr_suffix}",
                            "operation": "add_value",
                            "slot": slot,
                        },
                        {
                            "type": "minecraft:armor_toughness",
                            "amount": toughness,
                            "id": f"minecraft:armor.{attr_suffix}",
                            "operation": "add_value",
                            "slot": slot,
                        },
                        {
                            "type": "minecraft:knockback_resistance",
                            "amount": kb_res,
                            "id": f"minecraft:armor.{attr_suffix}",
                            "operation": "add_value",
                            "slot": slot,
                        },
                    ],
                    "minecraft:equippable": {
                        "equip_sound": "minecraft:item.armor.equip_netherite",
                        "slot": slot,
                    },
                },
            }
        elif item == "quantum_infusion_bucket":
            spec = {"template": "minecraft:water_bucket"}
        elif item.endswith("_card") or item == "quantum_upgrade_base":
            spec = {"template": "minecraft:paper", "max_stack_size": 1}
        elif item in {
            "adv_pattern_encoder",
            "quantum_crafter_terminal",
            "wireless_quantum_crafter_terminal",
            "throughput_monitor_configurator",
        }:
            spec = {"template": "minecraft:compass", "max_stack_size": 1}
        elif item in {"quantum_alloy", "quantum_alloy_plate"}:
            spec = {"template": "minecraft:netherite_ingot", "rarity": "rare"}
        elif item in {"shattered_singularity", "quantum_infused_dust"}:
            spec = {"template": "minecraft:glowstone_dust", "rarity": "uncommon"}
        else:
            spec = {"template": "minecraft:iron_ingot"}
        cc.write_json(out_dir / f"{item}.json", spec)
    return len(STANDALONE_ITEMS)


def write_creative_tab() -> None:
    all_items = [f"advanced_ae:{b}" for b in BLOCKS if b != "quantum_infusion_block"] + [
        f"advanced_ae:{i}" for i in STANDALONE_ITEMS
    ]
    cc.write_json(
        MOD_DIR / "data" / "advanced_ae" / "horizon" / "creative_tab" / "advanced_ae.json",
        {
            "title": "itemGroup.advanced_ae.advanced_ae",
            "icon": "advanced_ae:quantum_core",
            "items": all_items,
        },
    )


def patch_lang_and_models() -> None:
    # Ensure creative tab title exists in en_us.json.
    en_us = MOD_DIR / "assets" / "advanced_ae" / "lang" / "en_us.json"
    if en_us.exists():
        data = json.loads(en_us.read_text(encoding="utf-8"))
        data.setdefault("itemGroup.advanced_ae.advanced_ae", "Advanced AE")
        cc.write_json(en_us, data)

    # Strip Athena CTM keys from quantum_alloy_block blockstate.
    qab_bs = MOD_DIR / "assets" / "advanced_ae" / "blockstates" / "quantum_alloy_block.json"
    if qab_bs.exists():
        d = json.loads(qab_bs.read_text(encoding="utf-8"))
        d.pop("athena:loader", None)
        d.pop("ctm_textures", None)
        cc.write_json(qab_bs, d)

    # Strip non-vanilla `ae2:z` key from quantum_crafter blockstate variants.
    qc_bs = MOD_DIR / "assets" / "advanced_ae" / "blockstates" / "quantum_crafter.json"
    if qc_bs.exists():
        d = json.loads(qc_bs.read_text(encoding="utf-8"))
        variants = d.get("variants", {})
        for v in variants.values():
            if isinstance(v, dict):
                v.pop("ae2:z", None)
        cc.write_json(qc_bs, d)

    # Fix missing `quantum_core_formed` model ref in quantum_core blockstate.
    qcore_bs = MOD_DIR / "assets" / "advanced_ae" / "blockstates" / "quantum_core.json"
    if qcore_bs.exists():
        d = json.loads(qcore_bs.read_text(encoding="utf-8"))
        for v in d.get("variants", {}).values():
            if isinstance(v, dict) and v.get("model") == "advanced_ae:block/crafting/quantum_core_formed":
                v["model"] = "advanced_ae:block/quantum_core"
        cc.write_json(qcore_bs, d)

    # Replace NeoForge fluid_container loader on quantum_infusion_bucket with vanilla bucket model.
    bucket_model = MOD_DIR / "assets" / "advanced_ae" / "models" / "item" / "quantum_infusion_bucket.json"
    cc.write_json(bucket_model, {"parent": "minecraft:item/water_bucket"})

    # Rewrite AE2-parented item models to self-contained models using extracted/vanilla assets.
    ae2_part_fallbacks = {
        "adv_pattern_provider_part": {"parent": "advanced_ae:block/adv_pattern_provider"},
        "small_adv_pattern_provider_part": {"parent": "advanced_ae:block/small_adv_pattern_provider"},
        "advanced_io_bus_part": {"parent": "minecraft:item/iron_ingot"},
        "import_export_bus_part": {"parent": "minecraft:item/iron_ingot"},
        "stock_export_bus_part": {"parent": "minecraft:item/iron_ingot"},
        "quantum_crafter_terminal": {"parent": "minecraft:item/compass"},
        "throughput_monitor": {"parent": "minecraft:item/compass"},
    }
    for name, model_json in ae2_part_fallbacks.items():
        cc.write_json(MOD_DIR / "assets" / "advanced_ae" / "models" / "item" / f"{name}.json", model_json)

    # Drop unreferenced part models that inherit missing `ae2:` cable base models/textures.
    part_dir = MOD_DIR / "assets" / "advanced_ae" / "models" / "part"
    if part_dir.exists():
        shutil.rmtree(part_dir)

    # Provide empty fallback for `#ae2:glass_cable` referenced by `largeappupgrade.json` when AE2 is absent.
    cc.write_json(
        MOD_DIR / "data" / "ae2" / "tags" / "item" / "glass_cable.json",
        {"replace": False, "values": []},
    )

    # Write Horizon 26.4.1 item model definitions for all 67 items (16 block items + 51 standalone).
    for b in BLOCKS:
        if b == "quantum_infusion_block":
            continue
        cc.write_item_definition(MOD_DIR, "advanced_ae", b, f"advanced_ae:item/{b}")
    for item in STANDALONE_ITEMS:
        cc.write_item_definition(MOD_DIR, "advanced_ae", item, f"advanced_ae:item/{item}")


def filter_recipes() -> int:
    """Keep only recipe types supported natively (vanilla + advanced_ae:reaction)."""
    rec_dir = MOD_DIR / "data" / "advanced_ae" / "recipe"
    if not rec_dir.exists():
        return 0
    removed = 0
    for p in list(rec_dir.rglob("*.json")):
        try:
            d = json.loads(p.read_text(encoding="utf-8"))
        except Exception:
            p.unlink(missing_ok=True)
            removed += 1
            continue
        if isinstance(d, dict) and d.get("type") not in ALLOWED_RECIPE_TYPES:
            p.unlink(missing_ok=True)
            removed += 1
    return removed


def main() -> None:
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        NAMESPACES,
        available_namespaces=AVAILABLE_NAMESPACES,
        convert_loot=True,
    )
    removed_recipes = filter_recipes()
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, ["advanced_ae", "ae2"])
    n_blocks = write_horizon_blocks()
    n_items = write_horizon_items()
    write_creative_tab()
    patch_lang_and_models()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    print(
        f"[PERMISSIVE_EXTRACT] data={counts} removed_unsupported_recipes={removed_recipes} "
        f"assets={assets} horizon_blocks={n_blocks} horizon_items={n_items} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
