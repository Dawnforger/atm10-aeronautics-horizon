#!/usr/bin/env python3
"""Generate mod/assets, mod/data, and mod/src/optional_data.rs for Advanced AE
from its ATM10A jar, normalized for Horizon 0342a42 (MC 26.4.1).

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
NAMESPACES = ["advanced_ae"]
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


def extract_minecraft_tags() -> int:
    """Extract only `advanced_ae:*` entries from upstream `data/minecraft/tags/`."""
    count = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("data/minecraft/tags/") or not name.endswith(".json"):
                continue
            d = json.loads(z.read(name).decode("utf-8"))
            vals = [v for v in (d.get("values") or []) if isinstance(v, str) and v.startswith("advanced_ae:")]
            if not vals:
                continue
            cc.write_json(MOD_DIR / name, {"replace": False, "values": vals})
            count += 1
    return count


def write_loot_tables_26() -> int:
    """Write all 16 block loot tables in Horizon 26.4.1 schema."""
    lt_dir = MOD_DIR / "data" / "advanced_ae" / "loot_table" / "blocks"
    clean_dir(lt_dir)
    count = 0
    for b in BLOCKS:
        if b == "quantum_infusion_block":
            continue
        if b == "quantum_alloy_slab":
            table = {
                "type": "minecraft:block",
                "pools": [
                    {
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "modifier": [
                                    {
                                        "type": "minecraft:set_count",
                                        "condition": {
                                            "type": "minecraft:match_block",
                                            "blocks": "advanced_ae:quantum_alloy_slab",
                                            "state": {"type": "double"},
                                        },
                                        "count": 2,
                                    },
                                    {
                                        "type": "minecraft:explosion_decay",
                                    },
                                ],
                                "name": "advanced_ae:quantum_alloy_slab",
                            }
                        ],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"advanced_ae:blocks/{b}",
            }
        else:
            table = {
                "type": "minecraft:block",
                "pools": [
                    {
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"advanced_ae:{b}",
                            }
                        ],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"advanced_ae:blocks/{b}",
            }
        cc.write_json(lt_dir / f"{b}.json", table)
        count += 1
    return count


def flatten_ingredient(ing: object) -> object:
    """Convert MC 1.21.1 ingredient object(s) to MC 26.4.1 flat string(s)."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, list):
        return [flatten_ingredient(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            return "#" + ing["tag"].lstrip("#")
    return ing


def normalize_recipe_26(obj: dict) -> dict:
    """Normalize a vanilla recipe dict from MC 1.21.1 to MC 26.4.1 flat-string format."""
    out = dict(obj)
    rtype = out.get("type")
    if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        out["key"] = {k: flatten_ingredient(v) for k, v in out["key"].items()}
    elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        out["ingredients"] = [flatten_ingredient(v) for v in out["ingredients"]]
    elif rtype == "minecraft:stonecutting" and "ingredient" in out:
        out["ingredient"] = flatten_ingredient(out["ingredient"])
    return out


def normalize_advancement_26(obj: dict) -> dict:
    """Normalize an advancement dict from MC 1.21.1 to MC 26.4.1 schema."""
    out = dict(obj)
    if isinstance(out.get("criteria"), dict):
        new_criteria = {}
        for cname, cobj in out["criteria"].items():
            if not isinstance(cobj, dict):
                new_criteria[cname] = cobj
                continue
            c = dict(cobj)
            conds = c.get("conditions")
            if isinstance(conds, dict):
                nc = dict(conds)
                if c.get("trigger") == "minecraft:recipe_unlocked" and "recipe" in nc and "recipes" not in nc:
                    nc["recipes"] = nc.pop("recipe")
                c["conditions"] = nc
            new_criteria[cname] = c
        out["criteria"] = new_criteria
    return out


def collect_foreign_namespaces(obj: object) -> set[str]:
    """Return all non-vanilla/non-self namespaces referenced in a recipe or advancement."""
    found: set[str] = set()

    def walk(node: object) -> None:
        if isinstance(node, str):
            s = node.lstrip("#")
            if ":" in s:
                ns = s.split(":", 1)[0]
                if ns not in AVAILABLE_NAMESPACES:
                    found.add(ns)
        elif isinstance(node, dict):
            for k, v in node.items():
                if k in ("type", "category", "group", "#t"):
                    continue
                walk(v)
        elif isinstance(node, list):
            for x in node:
                walk(x)

    walk(obj)
    return found


def partition_and_write_optional_data() -> tuple[int, int, int, int]:
    """Normalize recipes & advancements to 26.4.1; move cross-mod entries to inline optional_data.rs."""
    optional_entries: list[tuple[str, list[str], str]] = []
    kept_recipes = 0
    gated_recipes = 0
    kept_adv = 0
    gated_adv = 0

    rec_dir = MOD_DIR / "data" / "advanced_ae" / "recipe"
    if rec_dir.exists():
        for p in sorted(rec_dir.rglob("*.json")):
            d = json.loads(p.read_text(encoding="utf-8"))
            if not isinstance(d, dict) or d.get("type") not in ALLOWED_RECIPE_TYPES:
                p.unlink(missing_ok=True)
                continue
            d = normalize_recipe_26(d)
            foreign = sorted(collect_foreign_namespaces(d))
            if foreign:
                rel = p.relative_to(rec_dir).with_suffix("").as_posix()
                key = f"recipe/advanced_ae:{rel}"
                optional_entries.append((key, foreign, json.dumps(d, indent=2, ensure_ascii=False)))
                p.unlink(missing_ok=True)
                gated_recipes += 1
            else:
                cc.write_json(p, d)
                kept_recipes += 1

    adv_dir = MOD_DIR / "data" / "advanced_ae" / "advancement"
    if adv_dir.exists():
        for p in sorted(adv_dir.rglob("*.json")):
            d = json.loads(p.read_text(encoding="utf-8"))
            if not isinstance(d, dict):
                p.unlink(missing_ok=True)
                continue
            d = normalize_advancement_26(d)
            # Gate advancements that reference foreign mods OR recipes that are gated.
            foreign = collect_foreign_namespaces(d)
            for rec_id in (d.get("rewards") or {}).get("recipes") or []:
                if isinstance(rec_id, str) and rec_id.startswith("advanced_ae:"):
                    rpath = rec_id.split(":", 1)[1]
                    if not (rec_dir / f"{rpath}.json").exists():
                        # If the recipe was gated, find its required mods; otherwise drop orphan advancement.
                        hit = next((req for k, req, _ in optional_entries if k == f"recipe/advanced_ae:{rpath}"), None)
                        if hit is not None:
                            foreign.update(hit)
                        else:
                            foreign.add("__missing_recipe__")
            if "__missing_recipe__" in foreign:
                p.unlink(missing_ok=True)
                continue
            if foreign:
                rel = p.relative_to(adv_dir).with_suffix("").as_posix()
                key = f"advancement/advanced_ae:{rel}"
                optional_entries.append((key, sorted(foreign), json.dumps(d, indent=2, ensure_ascii=False)))
                p.unlink(missing_ok=True)
                gated_adv += 1
            else:
                cc.write_json(p, d)
                kept_adv += 1

    # Generate inline mod/src/optional_data.rs (never uses include_bytes!).
    lines = [
        "//! Generated by `tools/build_content.py` — do not edit by hand.",
        "//! Cross-mod recipes and advancements gated at runtime by `Hooks::data_pack_files`.",
        "",
        "/// `(pack_key, required_mods, json_bytes)`.",
        "///",
        "/// `pack_key` uses Horizon's `<kind>/<namespace>:<path>` format without `.json`.",
        "pub const OPTIONAL_DATA_FILES: &[(&str, &[&str], &[u8])] = &[",
    ]
    for key, reqs, body in optional_entries:
        req_list = ", ".join(f'"{r}"' for r in reqs)
        # Escape raw string safely using r##"..."## if needed.
        hashes = "#"
        while f'"{hashes}' in body:
            hashes += "#"
        lines.append(f'    ("{key}", &[{req_list}], r{hashes}"{body}"{hashes}.as_bytes()),')
    lines.append("];")
    lines.append("")
    (MOD_DIR / "src" / "optional_data.rs").write_text("\n".join(lines), encoding="utf-8")
    return kept_recipes, gated_recipes, kept_adv, gated_adv


def patch_lang_and_models() -> int:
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
        for v in d.get("variants", {}).values():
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

    # Qualify `parent: "block/block"` -> `"minecraft:block/block"` so auditors & Horizon resolve cleanly.
    for rel in [
        "assets/advanced_ae/models/block/quantum_core.json",
        "assets/advanced_ae/models/block/quantum_core_formed_on.json",
        "assets/advanced_ae/models/block/reaction_chamber.json",
        "assets/advanced_ae/models/block/reaction_chamber_on.json",
    ]:
        p = MOD_DIR / rel
        if p.exists():
            d = json.loads(p.read_text(encoding="utf-8"))
            if d.get("parent") == "block/block":
                d["parent"] = "minecraft:block/block"
            cc.write_json(p, d)

    # Fix missing `ae2addonlib:block/water_still` texture on quantum_infusion_block.
    cc.write_json(
        MOD_DIR / "assets" / "advanced_ae" / "models" / "block" / "quantum_infusion_block.json",
        {"textures": {"particle": "minecraft:block/water_still"}},
    )

    # Replace empty `{}` built-in AE2 formed models with valid parents/geometry.
    formed_fallbacks = {
        "assets/advanced_ae/models/block/crafting/data_entangler_formed.json": {
            "parent": "advanced_ae:block/crafting/data_entangler"
        },
        "assets/advanced_ae/models/block/crafting/quantum_accelerator_formed.json": {
            "parent": "advanced_ae:block/crafting/quantum_accelerator"
        },
        "assets/advanced_ae/models/block/crafting/quantum_multi_threader_formed.json": {
            "parent": "advanced_ae:block/crafting/quantum_multi_threader"
        },
        "assets/advanced_ae/models/block/crafting/quantum_storage_128_formed.json": {
            "parent": "advanced_ae:block/crafting/quantum_storage_128"
        },
        "assets/advanced_ae/models/block/crafting/quantum_storage_256_formed.json": {
            "parent": "advanced_ae:block/crafting/quantum_storage_256"
        },
        "assets/advanced_ae/models/block/crafting/quantum_structure_formed.json": {
            "parent": "minecraft:block/cube_all",
            "textures": {"all": "advanced_ae:block/crafting/quantum_structure"},
        },
        "assets/advanced_ae/models/block/crafting/quantum_unit_formed.json": {
            "parent": "advanced_ae:block/crafting/quantum_unit"
        },
        "assets/advanced_ae/models/block/quantum_core_formed.json": {
            "parent": "advanced_ae:block/quantum_core"
        },
    }
    for rel, model_json in formed_fallbacks.items():
        cc.write_json(MOD_DIR / rel, model_json)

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

    # Write Horizon 26.4.1 item model definitions for all 67 items (16 block items + 51 standalone).
    for b in BLOCKS:
        if b == "quantum_infusion_block":
            continue
        cc.write_item_definition(MOD_DIR, "advanced_ae", b, f"advanced_ae:item/{b}")
    for item in STANDALONE_ITEMS:
        cc.write_item_definition(MOD_DIR, "advanced_ae", item, f"advanced_ae:item/{item}")

    # Collect all referenced `advanced_ae:*` textures and stitch them into assets/minecraft/atlases/blocks.json.
    atlas_textures: set[str] = set()
    models_root = MOD_DIR / "assets" / "advanced_ae" / "models"
    for p in sorted(models_root.rglob("*.json")):
        d = json.loads(p.read_text(encoding="utf-8"))
        for v in (d.get("textures") or {}).values():
            if isinstance(v, str) and v.startswith("advanced_ae:"):
                atlas_textures.add(v)
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": res}
                for res in sorted(atlas_textures)
            ]
        },
    )

    # Ship LGPL-3.0 attribution NOTICE in mod/ (and assets must only hold plain resource paths).
    notice = PORT_DIR / "NOTICE"
    if notice.is_file():
        (MOD_DIR / "NOTICE").write_bytes(notice.read_bytes())

    return len(atlas_textures)


def main() -> None:
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        NAMESPACES,
        available_namespaces=AVAILABLE_NAMESPACES,
        convert_loot=False,
    )
    n_loot = write_loot_tables_26()
    n_mctags = extract_minecraft_tags()
    kept_r, gated_r, kept_a, gated_a = partition_and_write_optional_data()
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, ["advanced_ae"])
    n_blocks = write_horizon_blocks()
    n_items = write_horizon_items()
    write_creative_tab()
    n_atlas = patch_lang_and_models()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    print(
        f"[PERMISSIVE_EXTRACT] data={counts} loot_26={n_loot} mc_tags={n_mctags} "
        f"recipes={kept_r}+{gated_r}gated adv={kept_a}+{gated_a}gated "
        f"assets={assets} atlas_tex={n_atlas} horizon_blocks={n_blocks} horizon_items={n_items} "
        f"licenses={licenses}"
    )


if __name__ == "__main__":
    main()
