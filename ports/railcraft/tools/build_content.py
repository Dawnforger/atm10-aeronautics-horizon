#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 registry declarations and overrides for Railcraft Reborn.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local jar as a client-only [[jar]] layer via horizon-mod.toml.
- Emits clean-room JSON overrides ONLY:
  - `assets/railcraft/items/<id>.json` for all 168 declared items (97 block items + 71 standalone).
  - `assets/railcraft/models/block/crusher*.json` replacing missing MC 26.4.1 `cube_top` with `cube_bottom_top`.
  - `assets/railcraft/blockstates/<id>.json` matching each block's exact Horizon template properties
    (eliminating silent fallback cubes and unmatched multipart rules).
- Emits clean-room MC 26.4.1 `data/railcraft/`:
  - `horizon/{block,item,creative_tab}` (97 blocks, 71 items, 1 tab)
  - `loot_table/blocks/*.json` (97 blocks; silk-touch + dust drops on sulfur/saltpeter ores)
  - `recipe/*.json` (26 packing/unpacking recipes for declared ingots/nuggets/blocks/coal_coke)
"""
from __future__ import annotations

import hashlib
import json
import shutil
import sys
import zipfile
from pathlib import Path
from typing import Any

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/railcraft-reborn-1.21.1-1.2.16.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MANIFEST = MOD_DIR / "horizon-mod.toml"
NS = "railcraft"

# Clean-room Horizon 26.4.1 block declarations:
# (id, template, hardness, explosion_resistance, sound_block_id, requires_tool, occludes)
BLOCKS: list[tuple[str, str, float, float, str, bool, bool]] = [
    # Tracks (matched with rules.rs::TRACK_SPECS; vanilla minecraft:rail is the base iron track)
    ("strap_iron_track", "minecraft:rail", 0.5, 0.5, "minecraft:iron_block", False, False),
    ("abandoned_track", "minecraft:rail", 0.4, 0.4, "minecraft:iron_block", False, False),
    ("reinforced_track", "minecraft:rail", 2.0, 1200.0, "minecraft:iron_block", True, False),
    ("high_speed_track", "minecraft:rail", 0.9, 1.0, "minecraft:iron_block", False, False),
    ("high_speed_electric_track", "minecraft:rail", 0.9, 1.0, "minecraft:iron_block", False, False),
    ("electric_track", "minecraft:rail", 0.9, 1.0, "minecraft:iron_block", False, False),
    ("iron_activator_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_booster_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("high_speed_booster_track", "minecraft:powered_rail", 0.9, 1.0, "minecraft:iron_block", False, False),
    ("high_speed_transition_track", "minecraft:powered_rail", 0.9, 1.0, "minecraft:iron_block", False, False),
    ("iron_launcher_track", "minecraft:powered_rail", 0.8, 0.8, "minecraft:iron_block", False, False),
    ("iron_one_way_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_locking_track", "minecraft:powered_rail", 0.8, 0.8, "minecraft:iron_block", False, False),
    ("iron_throttle_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_buffer_stop_track", "minecraft:rail", 1.2, 6.0, "minecraft:iron_block", False, False),
    ("iron_detector_track", "minecraft:detector_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_control_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_whistle_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_turnout_track", "minecraft:rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_wye_track", "minecraft:rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_junction_track", "minecraft:rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_coupler_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_disembarking_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_embarking_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_dumping_track", "minecraft:activator_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_gated_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_locomotive_track", "minecraft:powered_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("iron_routing_track", "minecraft:detector_rail", 0.7, 0.7, "minecraft:iron_block", False, False),
    ("elevator_track", "minecraft:powered_rail", 0.8, 0.8, "minecraft:iron_block", False, False),
    ("force_track", "minecraft:powered_rail", 1.2, 6.0, "minecraft:iron_block", False, False),
    # Machines & multiblocks (non-full-cube models strictly set occludes=False)
    ("coke_oven_bricks", "minecraft:bricks", 2.0, 6.0, "minecraft:stone", True, True),
    ("blast_furnace_bricks", "minecraft:bricks", 3.0, 10.0, "minecraft:stone", True, True),
    ("crusher", "minecraft:iron_block", 3.5, 10.0, "minecraft:iron_block", True, True),
    ("manual_rolling_machine", "minecraft:crafting_table", 2.5, 6.0, "minecraft:oak_planks", False, True),
    ("powered_rolling_machine", "minecraft:iron_block", 3.0, 8.0, "minecraft:iron_block", True, True),
    ("steam_oven", "minecraft:iron_block", 3.0, 8.0, "minecraft:iron_block", True, True),
    ("steam_turbine", "minecraft:iron_block", 3.5, 10.0, "minecraft:iron_block", True, True),
    ("water_tank_siding", "minecraft:oak_planks", 2.0, 4.0, "minecraft:oak_planks", False, True),
    ("low_pressure_steam_boiler_tank", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, False),
    ("high_pressure_steam_boiler_tank", "minecraft:iron_block", 4.0, 12.0, "minecraft:iron_block", True, False),
    ("solid_fueled_firebox", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("fluid_fueled_firebox", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("void_chest", "minecraft:obsidian", 5.0, 1200.0, "minecraft:stone", True, False),
    ("world_spike", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("personal_world_spike", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("chimney", "minecraft:bricks", 2.0, 6.0, "minecraft:stone", True, False),
    # Signals & detectors (non-full-cube signal posts/boxes/actuators set occludes=False)
    ("block_signal", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("distant_signal", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("token_signal", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_controller_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_receiver_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_capacitor_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_interlock_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_sequencer_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("train_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("item_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("tank_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("mob_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("player_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("empty_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("any_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("locomotive_detector", "minecraft:iron_block", 2.5, 6.0, "minecraft:iron_block", True, True),
    ("switch_track_lever", "minecraft:iron_block", 1.5, 4.0, "minecraft:iron_block", False, False),
    ("switch_track_motor", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    # Ores & storage blocks
    ("lead_ore", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_lead_ore", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("nickel_ore", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_nickel_ore", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("silver_ore", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_silver_ore", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("sulfur_ore", "minecraft:coal_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_sulfur_ore", "minecraft:deepslate_coal_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("tin_ore", "minecraft:copper_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_tin_ore", "minecraft:deepslate_copper_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("zinc_ore", "minecraft:iron_ore", 3.0, 3.0, "minecraft:stone", True, True),
    ("deepslate_zinc_ore", "minecraft:deepslate_iron_ore", 4.5, 3.0, "minecraft:deepslate", True, True),
    ("saltpeter_ore", "minecraft:sandstone", 1.5, 1.5, "minecraft:stone", True, True),
    ("firestone_ore", "minecraft:netherrack", 3.0, 6.0, "minecraft:stone", True, True),
    ("coal_coke_block", "minecraft:coal_block", 5.0, 6.0, "minecraft:stone", True, True),
    ("brass_block", "minecraft:iron_block", 4.0, 6.0, "minecraft:iron_block", True, True),
    ("bronze_block", "minecraft:iron_block", 4.0, 6.0, "minecraft:iron_block", True, True),
    ("invar_block", "minecraft:iron_block", 5.0, 8.0, "minecraft:iron_block", True, True),
    ("lead_block", "minecraft:iron_block", 4.0, 6.0, "minecraft:iron_block", True, True),
    ("nickel_block", "minecraft:iron_block", 4.0, 6.0, "minecraft:iron_block", True, True),
    ("silver_block", "minecraft:iron_block", 4.0, 6.0, "minecraft:iron_block", True, True),
    ("steel_block", "minecraft:iron_block", 5.0, 10.0, "minecraft:iron_block", True, True),
    ("tin_block", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True),
    ("zinc_block", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True),
    ("crushed_obsidian", "minecraft:obsidian", 10.0, 1200.0, "minecraft:stone", True, True),
    ("quarried_stone", "minecraft:stone", 1.5, 6.0, "minecraft:stone", True, True),
    ("abyssal_stone", "minecraft:deepslate", 2.0, 6.0, "minecraft:deepslate", True, True),
    ("white_iron_tank_wall", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("white_iron_tank_valve", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("white_iron_tank_gauge", "minecraft:glass", 3.0, 10.0, "minecraft:glass", True, False),
    ("white_steel_tank_wall", "minecraft:iron_block", 4.5, 16.0, "minecraft:iron_block", True, True),
    ("white_steel_tank_valve", "minecraft:iron_block", 4.5, 16.0, "minecraft:iron_block", True, True),
    ("white_steel_tank_gauge", "minecraft:glass", 4.5, 16.0, "minecraft:glass", True, False),
]

# Clean-room Horizon 26.4.1 item declarations: (id, vanilla_template)
ITEMS: list[tuple[str, str]] = [
    # Tools & instruments
    ("iron_crowbar", "minecraft:iron_shovel"),
    ("steel_crowbar", "minecraft:iron_shovel"),
    ("diamond_crowbar", "minecraft:diamond_shovel"),
    ("seasons_crowbar", "minecraft:diamond_shovel"),
    ("signal_tuner", "minecraft:compass"),
    ("signal_block_surveyor", "minecraft:compass"),
    ("whistle_tuner", "minecraft:goat_horn"),
    ("charge_meter", "minecraft:clock"),
    # Fuels & byproducts
    ("coal_coke", "minecraft:coal"),
    ("slag", "minecraft:flint"),
    ("creosote_bucket", "minecraft:water_bucket"),
    ("raw_firestone", "minecraft:blaze_powder"),
    ("cut_firestone", "minecraft:blaze_powder"),
    ("refined_firestone", "minecraft:fire_charge"),
    ("cracked_firestone", "minecraft:blaze_powder"),
    # Ingots, nuggets, plates, gears
    ("steel_ingot", "minecraft:iron_ingot"),
    ("steel_nugget", "minecraft:iron_nugget"),
    ("steel_plate", "minecraft:iron_ingot"),
    ("steel_gear", "minecraft:iron_ingot"),
    ("bronze_ingot", "minecraft:copper_ingot"),
    ("bronze_nugget", "minecraft:iron_nugget"),
    ("bronze_plate", "minecraft:copper_ingot"),
    ("bronze_gear", "minecraft:copper_ingot"),
    ("brass_ingot", "minecraft:gold_ingot"),
    ("brass_nugget", "minecraft:gold_nugget"),
    ("brass_plate", "minecraft:gold_ingot"),
    ("brass_gear", "minecraft:gold_ingot"),
    ("invar_ingot", "minecraft:iron_ingot"),
    ("lead_ingot", "minecraft:iron_ingot"),
    ("nickel_ingot", "minecraft:iron_ingot"),
    ("silver_ingot", "minecraft:iron_ingot"),
    ("tin_ingot", "minecraft:iron_ingot"),
    ("zinc_ingot", "minecraft:iron_ingot"),
    # Rail parts
    ("standard_rail", "minecraft:stick"),
    ("advanced_rail", "minecraft:stick"),
    ("high_speed_rail", "minecraft:stick"),
    ("reinforced_rail", "minecraft:stick"),
    ("wooden_rail", "minecraft:stick"),
    ("electric_rail", "minecraft:stick"),
    ("wooden_tie", "minecraft:stick"),
    ("stone_tie", "minecraft:brick"),
    ("wooden_railbed", "minecraft:stick"),
    ("stone_railbed", "minecraft:brick"),
    ("rebar", "minecraft:iron_ingot"),
    # Dusts
    ("sulfur_dust", "minecraft:glowstone_dust"),
    ("saltpeter_dust", "minecraft:sugar"),
    ("coal_dust", "minecraft:gunpowder"),
    ("charcoal_dust", "minecraft:gunpowder"),
    ("obsidian_dust", "minecraft:gunpowder"),
    # Turbine & bore heads
    ("turbine_blade", "minecraft:iron_ingot"),
    ("turbine_disk", "minecraft:iron_ingot"),
    ("turbine_rotor", "minecraft:iron_ingot"),
    ("iron_tunnel_bore_head", "minecraft:iron_pickaxe"),
    ("bronze_tunnel_bore_head", "minecraft:iron_pickaxe"),
    ("steel_tunnel_bore_head", "minecraft:iron_pickaxe"),
    ("diamond_tunnel_bore_head", "minecraft:diamond_pickaxe"),
    ("netherite_tunnel_bore_head", "minecraft:netherite_pickaxe"),
    # Tickets & routing
    ("ticket", "minecraft:paper"),
    ("golden_ticket", "minecraft:paper"),
    ("routing_table_book", "minecraft:writable_book"),
    # Steel tools & armor
    ("steel_sword", "minecraft:iron_sword"),
    ("steel_pickaxe", "minecraft:iron_pickaxe"),
    ("steel_axe", "minecraft:iron_axe"),
    ("steel_shovel", "minecraft:iron_shovel"),
    ("steel_hoe", "minecraft:iron_hoe"),
    ("steel_helmet", "minecraft:iron_helmet"),
    ("steel_chestplate", "minecraft:iron_chestplate"),
    ("steel_leggings", "minecraft:iron_leggings"),
    ("steel_boots", "minecraft:iron_boots"),
    ("goggles", "minecraft:leather_helmet"),
    ("overalls", "minecraft:leather_leggings"),
]

ITEM_COMPONENTS: dict[str, dict] = {
    "coal_coke": {"minecraft:cooking_fuel": {"burn_time": 3200, "speed_multiplier": 1.0}},
    "creosote_bucket": {"minecraft:cooking_fuel": {"burn_time": 800, "speed_multiplier": 1.0}},
    "steel_sword": {"minecraft:max_damage": 500},
    "steel_pickaxe": {"minecraft:max_damage": 500},
    "steel_axe": {"minecraft:max_damage": 500},
    "steel_shovel": {"minecraft:max_damage": 500},
    "steel_hoe": {"minecraft:max_damage": 500},
}

ITEM_CRAFTING_REMAINDERS: dict[str, str] = {
    "creosote_bucket": "minecraft:bucket",
}

BLOCK_COMPONENTS: dict[str, dict] = {
    "coal_coke_block": {"minecraft:cooking_fuel": {"burn_time": 32000, "speed_multiplier": 1.0}},
}

# Single-state blockstate overrides for property-less Horizon templates (`iron_block`, `bricks`, `glass`).
SINGLE_STATE_MODEL_OVERRIDES: dict[str, str] = {
    "any_detector": "railcraft:block/any_detector",
    "blast_furnace_bricks": "railcraft:block/blast_furnace_bricks",
    "block_signal": "railcraft:block/signal_inventory",
    "coke_oven_bricks": "railcraft:block/coke_oven_bricks",
    "crusher": "railcraft:block/crusher",
    "distant_signal": "railcraft:block/distant_signal_inventory",
    "empty_detector": "railcraft:block/empty_detector",
    "fluid_fueled_firebox": "railcraft:block/fluid_fueled_firebox",
    "high_pressure_steam_boiler_tank": "railcraft:block/high_pressure_steam_boiler_tank",
    "item_detector": "railcraft:block/item_detector",
    "locomotive_detector": "railcraft:block/locomotive_detector",
    "low_pressure_steam_boiler_tank": "railcraft:block/low_pressure_steam_boiler_tank",
    "mob_detector": "railcraft:block/mob_detector",
    "player_detector": "railcraft:block/player_detector",
    "signal_capacitor_box": "railcraft:block/signal_capacitor_box",
    "signal_controller_box": "railcraft:block/signal_controller_box",
    "signal_interlock_box": "railcraft:block/signal_interlock_box",
    "signal_receiver_box": "railcraft:block/signal_receiver_box",
    "signal_sequencer_box": "railcraft:block/signal_sequencer_box",
    "solid_fueled_firebox": "railcraft:block/solid_fueled_firebox",
    "steam_oven": "railcraft:block/steam_oven",
    "steam_turbine": "railcraft:block/steam_turbine_side",
    "switch_track_lever": "railcraft:block/switch_track_lever_inventory",
    "switch_track_motor": "railcraft:block/switch_track_motor_inventory",
    "tank_detector": "railcraft:block/tank_detector",
    "token_signal": "railcraft:block/token_signal_inventory",
    "train_detector": "railcraft:block/train_detector",
    "white_iron_tank_gauge": "railcraft:block/white_iron_tank_gauge_single",
    "white_iron_tank_valve": "railcraft:block/white_iron_tank_valve",
    "white_steel_tank_gauge": "railcraft:block/white_steel_tank_gauge_single",
    "white_steel_tank_valve": "railcraft:block/white_steel_tank_valve",
}

# Clean-room crusher cube_top -> cube_bottom_top overrides (MC 26.4.1 dropped `cube_top`).
CRUSHER_TOP_MODELS: list[str] = [
    "crusher",
    "crusher_top_north",
    "crusher_top_north_east",
    "crusher_top_north_west",
    "crusher_top_south",
    "crusher_top_south_east",
    "crusher_top_south_west",
]

# Multipart outfitted tracks filtered strictly to their Horizon rail template properties.
MULTIPART_TRACK_DEFAULTS: dict[str, dict[str, str]] = {
    "high_speed_transition_track": {"reversed": "false"},
    "iron_buffer_stop_track": {"reversed": "false"},
    "iron_control_track": {"reversed": "false"},
    "iron_coupler_track": {"mode": "coupler"},
    "iron_detector_track": {"mode": "bi_directional"},
    "iron_disembarking_track": {"mirrored": "false"},
    "iron_gated_track": {"one_way": "true", "reversed": "false", "in_wall": "false", "open": "false"},
    "iron_locking_track": {"locking_mode": "boarding"},
    "iron_locomotive_track": {"locomotive_mode": "running"},
    "iron_one_way_track": {"reversed": "false"},
    "iron_throttle_track": {"locomotive_speed": "normal", "reverse": "false"},
}

ALL_RAIL_SHAPES = (
    "north_south",
    "east_west",
    "ascending_east",
    "ascending_west",
    "ascending_north",
    "ascending_south",
    "south_east",
    "south_west",
    "north_west",
    "north_east",
)

TEMPLATE_PROPS: dict[str, set[str]] = {
    "minecraft:rail": {"shape", "waterlogged"},
    "minecraft:powered_rail": {"powered", "shape", "waterlogged"},
    "minecraft:activator_rail": {"powered", "shape", "waterlogged"},
    "minecraft:detector_rail": {"powered", "shape", "waterlogged"},
}

# Clean-room MC 26.4.1 packing/unpacking recipes (flat item IDs, no unresolved #c: tags).
STORAGE_BLOCK_RECIPES: list[tuple[str, str]] = [
    ("coal_coke", "coal_coke_block"),
    ("steel_ingot", "steel_block"),
    ("bronze_ingot", "bronze_block"),
    ("brass_ingot", "brass_block"),
    ("invar_ingot", "invar_block"),
    ("lead_ingot", "lead_block"),
    ("nickel_ingot", "nickel_block"),
    ("silver_ingot", "silver_block"),
    ("tin_ingot", "tin_block"),
    ("zinc_ingot", "zinc_block"),
    ("steel_nugget", "steel_ingot"),
    ("bronze_nugget", "bronze_ingot"),
    ("brass_nugget", "brass_ingot"),
]

# Ore silk-touch -> dust drop overrides (only for ores whose drop item is declared).
ORE_DUST_DROPS: dict[str, str] = {
    "sulfur_ore": "railcraft:sulfur_dust",
    "deepslate_sulfur_ore": "railcraft:sulfur_dust",
    "saltpeter_ore": "railcraft:saltpeter_dust",
}


def ensure_client_jar_layer() -> None:
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar not found at {JAR_PATH}; skipping use-jar.")
        return
    sha512 = hashlib.sha512(JAR_PATH.read_bytes()).hexdigest()
    manifest_text = MANIFEST.read_text(encoding="utf-8") if MANIFEST.exists() else ""
    if sha512 in manifest_text:
        print(f"[ARR] [[jar]] entry for {JAR_PATH.name} already present in horizon-mod.toml.")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/railcraft", "assets/minecraft/atlases"])
    print(f"[ARR] Wired client-only [[jar]] layer for {JAR_PATH.name}.")


def verify_ids_against_jar() -> tuple[set[str], set[str], set[str]]:
    if not JAR_PATH.exists():
        return set(), set(), set()
    with zipfile.ZipFile(JAR_PATH) as z:
        names = set(z.namelist())
    bs = {n.split("/")[-1][:-5] for n in names if n.startswith("assets/railcraft/blockstates/") and n.endswith(".json")}
    im = {n.split("/")[-1][:-5] for n in names if n.startswith("assets/railcraft/models/item/") and n.endswith(".json")}
    bad_blocks = [bid for bid, *_ in BLOCKS if bid not in bs]
    bad_items = [iid for iid, _ in ITEMS if iid not in im]
    if bad_blocks or bad_items:
        raise SystemExit(f"[ARR] ID mismatch against upstream jar! blocks={bad_blocks} items={bad_items}")
    return names, bs, im


def filter_multipart_when(when: dict[str, Any], allowed: set[str], defaults: dict[str, str]) -> dict[str, str] | None:
    """Flatten a multipart `when` clause strictly to `allowed` template properties."""
    merged: dict[str, str] = {}

    def walk(node: Any) -> bool:
        if not isinstance(node, dict):
            return False
        if "AND" in node:
            return all(walk(sub) for sub in node["AND"])
        if "OR" in node:
            # Keep only if at least one branch matches default extra properties.
            return any(walk_or_branch(sub) for sub in node["OR"])
        for k, v in node.items():
            sval = str(v)
            if k in allowed:
                merged[k] = sval
            elif k in defaults:
                if defaults[k] not in sval.split("|"):
                    return False
            else:
                return False
        return True

    def walk_or_branch(sub: Any) -> bool:
        if not isinstance(sub, dict):
            return False
        tmp: dict[str, str] = {}
        for k, v in sub.items():
            sval = str(v)
            if k in allowed:
                tmp[k] = sval
            elif k in defaults:
                if defaults[k] not in sval.split("|"):
                    return False
            else:
                return False
        merged.update(tmp)
        return True

    if not walk(when):
        return None
    return merged


def rail_variants_from_flat(ns_model: str, ew_model: str | None = None, *, powered_variants: tuple[str, str] | None = None) -> dict[str, Any]:
    ew = ew_model or ns_model
    variants: dict[str, Any] = {}
    if powered_variants is not None:
        off_m, on_m = powered_variants
        for pval, model in (("false", off_m), ("true", on_m)):
            for shape in ALL_RAIL_SHAPES:
                rot_y = 90 if shape in ("east_west", "ascending_east", "ascending_west", "south_west", "north_east") else 0
                entry: dict[str, Any] = {"model": model}
                if rot_y:
                    entry["y"] = rot_y
                variants[f"powered={pval},shape={shape}"] = entry
        return variants

    for shape in ALL_RAIL_SHAPES:
        model = ew if shape in ("east_west", "ascending_east", "ascending_west") else ns_model
        entry = {"model": model}
        if ew_model is None and shape in ("east_west", "ascending_east", "ascending_west", "south_west", "north_east"):
            entry["y"] = 90
        variants[f"shape={shape}"] = entry
    return variants


def write_clean_room_asset_overrides(jar_names: set[str]) -> dict[str, int]:
    """Emit clean-room JSON overrides under mod/assets/railcraft/ (ZERO upstream PNG/OGG copies)."""
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)
    assets_dir.mkdir(parents=True, exist_ok=True)

    counts = {"items": 0, "models": 0, "blockstates": 0}

    # 1. MC 26.4.1 item model definitions for ALL 168 declared items (97 block items + 71 standalone).
    for bid, *_ in BLOCKS:
        item_model_ref = f"{NS}:item/{bid}" if f"assets/{NS}/models/item/{bid}.json" in jar_names else f"{NS}:block/{bid}"
        cc.write_item_definition(MOD_DIR, NS, bid, item_model_ref)
        counts["items"] += 1
    for iid, _ in ITEMS:
        cc.write_item_definition(MOD_DIR, NS, iid, f"{NS}:item/{iid}")
        counts["items"] += 1

    # 2. Clean-room crusher model overrides: `minecraft:block/cube_top` -> `minecraft:block/cube_bottom_top`.
    for name in CRUSHER_TOP_MODELS:
        top_tex = "crusher_top" if name == "crusher" else name
        cc.write_json(
            assets_dir / NS / "models" / "block" / f"{name}.json",
            {
                "parent": "minecraft:block/cube_bottom_top",
                "textures": {
                    "bottom": f"{NS}:block/crusher_side",
                    "side": f"{NS}:block/crusher_side",
                    "top": f"{NS}:block/{top_tex}",
                },
            },
        )
        counts["models"] += 1

    # 3. Clean-room blockstate overrides matching exact Horizon template properties.
    block_templates = {bid: tpl for bid, tpl, *_ in BLOCKS}
    bs_dir = assets_dir / NS / "blockstates"
    with zipfile.ZipFile(JAR_PATH) as z:
        # 3a. Single-state blocks (iron_block / bricks / glass)
        for bid, model_ref in sorted(SINGLE_STATE_MODEL_OVERRIDES.items()):
            mp = f"assets/{NS}/models/{model_ref.split(':', 1)[1]}.json"
            if mp not in jar_names:
                raise SystemExit(f"[ARR] Missing target model in jar: {mp}")
            cc.write_json(bs_dir / f"{bid}.json", {"variants": {"": {"model": model_ref}}})
            counts["blockstates"] += 1

        # 3b. Custom rail/track variants whose upstream properties diverge from vanilla rail templates
        cc.write_json(
            bs_dir / "abandoned_track.json",
            {"variants": rail_variants_from_flat(f"{NS}:block/abandoned_track_0")},
        )
        counts["blockstates"] += 1

        cc.write_json(
            bs_dir / "elevator_track.json",
            {"variants": rail_variants_from_flat("", powered_variants=(f"{NS}:block/elevator_track", f"{NS}:block/elevator_track_on"))},
        )
        counts["blockstates"] += 1

        cc.write_json(
            bs_dir / "force_track.json",
            {"variants": rail_variants_from_flat("", powered_variants=(f"{NS}:block/force_track", f"{NS}:block/force_track"))},
        )
        counts["blockstates"] += 1

        cc.write_json(
            bs_dir / "iron_turnout_track.json",
            {"variants": rail_variants_from_flat(f"{NS}:block/iron_turnout_track_north")},
        )
        counts["blockstates"] += 1

        cc.write_json(
            bs_dir / "iron_wye_track.json",
            {
                "variants": rail_variants_from_flat(
                    f"{NS}:block/iron_wye_track_west",
                    f"{NS}:block/iron_wye_track_east",
                )
            },
        )
        counts["blockstates"] += 1

        # 3c. Outfitted multipart tracks filtered strictly to template properties (`shape`, `powered`)
        for bid, defaults in sorted(MULTIPART_TRACK_DEFAULTS.items()):
            tpl = block_templates[bid]
            allowed = TEMPLATE_PROPS[tpl] - {"waterlogged"}
            raw_bs = json.loads(z.read(f"assets/{NS}/blockstates/{bid}.json").decode("utf-8"))
            new_rules = []
            for rule in raw_bs.get("multipart", []):
                w = filter_multipart_when(rule.get("when", {}), allowed, defaults)
                if w is None:
                    continue
                new_rules.append({"when": w, "apply": rule["apply"]})
            if not new_rules:
                raise SystemExit(f"[ARR] Multipart filter removed ALL rules for {bid}!")
            cc.write_json(bs_dir / f"{bid}.json", {"multipart": new_rules})
            counts["blockstates"] += 1

    return counts


def verify_arr_zero_leaks() -> None:
    if not JAR_PATH.exists():
        return
    assets_root = MOD_DIR / "assets"
    leaks = []
    with zipfile.ZipFile(JAR_PATH) as z:
        jar_names = set(z.namelist())
        for p in sorted(assets_root.rglob("*")):
            if not p.is_file():
                continue
            rel = p.relative_to(MOD_DIR).as_posix()
            if rel in jar_names:
                if hashlib.sha256(p.read_bytes()).digest() == hashlib.sha256(z.read(rel)).digest():
                    leaks.append(rel)
    if leaks:
        raise SystemExit(f"[ARR] Byte-identical upstream asset leak detected: {leaks}")


def verify_all_blockstate_props(jar_names: set[str]) -> None:
    """Ensure every single one of the 97 declared blocks strictly matches its template properties."""
    errors = []
    with zipfile.ZipFile(JAR_PATH) as z:
        for bid, tpl, *_ in BLOCKS:
            allowed = TEMPLATE_PROPS.get(tpl, set())
            override = MOD_DIR / "assets" / NS / "blockstates" / f"{bid}.json"
            if override.is_file():
                bs = json.loads(override.read_text(encoding="utf-8"))
            else:
                bs = json.loads(z.read(f"assets/{NS}/blockstates/{bid}.json").decode("utf-8"))
            used: set[str] = set()
            if "variants" in bs:
                for k in bs["variants"]:
                    if k:
                        for part in k.split(","):
                            used.add(part.split("=", 1)[0])
            if "multipart" in bs:
                def grab(d: Any) -> None:
                    if isinstance(d, dict):
                        for k, v in d.items():
                            if k in ("AND", "OR"):
                                for sub in v:
                                    grab(sub)
                            else:
                                used.add(k)
                                if not isinstance(v, str):
                                    errors.append(f"{bid}: non-string multipart when value {k}={v!r}")
                for rule in bs["multipart"]:
                    grab(rule.get("when", {}))
            extra = used - allowed
            if extra:
                errors.append(f"{bid} ({tpl}): unmatched properties {sorted(extra)}")
    if errors:
        raise SystemExit("[BLOCKSTATE CHECK FAILED]\n  " + "\n  ".join(errors))


def write_clean_room_data() -> dict[str, int]:
    """Emit clean-room Horizon 26.4.1 registries, block loot tables, and storage recipes."""
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    ns_dir = data_dir / NS
    horizon_dir = ns_dir / "horizon"

    for bid, template, hardness, res, sound_block, requires_tool, occludes in BLOCKS:
        obj: dict[str, Any] = {
            "template": template,
            "item": True,
            "properties": {
                "hardness": hardness,
                "explosion_resistance": res,
                "sounds": sound_block,
                "requires_tool": requires_tool,
                "occludes": occludes,
            },
        }
        if bid in BLOCK_COMPONENTS:
            obj["components"] = BLOCK_COMPONENTS[bid]
        cc.write_json(horizon_dir / "block" / f"{bid}.json", obj)

    for iid, template in ITEMS:
        obj = {"template": template}
        if iid in ITEM_COMPONENTS:
            obj["components"] = ITEM_COMPONENTS[iid]
        if iid in ITEM_CRAFTING_REMAINDERS:
            obj["crafting_remainder"] = ITEM_CRAFTING_REMAINDERS[iid]
        cc.write_json(horizon_dir / "item" / f"{iid}.json", obj)

    tab_items = [f"{NS}:{iid}" for iid, _ in ITEMS] + [f"{NS}:{bid}" for bid, *_ in BLOCKS]
    cc.write_json(
        horizon_dir / "creative_tab" / f"{NS}.json",
        {
            "title": "Railcraft Reborn",
            "icon": f"{NS}:iron_crowbar",
            "items": tab_items,
        },
    )

    # Clean-room MC 26.4.1 block loot tables for ALL 97 declared blocks.
    lt_count = 0
    for bid, *_ in BLOCKS:
        if bid in ORE_DUST_DROPS:
            lt: dict[str, Any] = {
                "type": "minecraft:block",
                "pools": [
                    {
                        "entries": [
                            {
                                "type": "minecraft:alternatives",
                                "children": [
                                    {
                                        "type": "minecraft:item",
                                        "condition": "minecraft:tool/can_silk_touch",
                                        "name": f"{NS}:{bid}",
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
                                        "name": ORE_DUST_DROPS[bid],
                                    },
                                ],
                            }
                        ],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"{NS}:blocks/{bid}",
            }
        else:
            lt = {
                "type": "minecraft:block",
                "pools": [
                    {
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"{NS}:blocks/{bid}",
            }
        cc.write_json(ns_dir / "loot_table" / "blocks" / f"{bid}.json", lt)
        lt_count += 1

    # Clean-room MC 26.4.1 storage block / ingot / nugget packing & unpacking recipes.
    recipe_count = 0
    for small, large in STORAGE_BLOCK_RECIPES:
        cc.write_json(
            ns_dir / "recipe" / f"{large}_from_{small}.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "building" if large.endswith("_block") else "misc",
                "key": {"#": f"{NS}:{small}"},
                "pattern": ["###", "###", "###"],
                "result": {"id": f"{NS}:{large}"},
            },
        )
        cc.write_json(
            ns_dir / "recipe" / f"{small}_from_{large}.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [f"{NS}:{large}"],
                "result": {"count": 9, "id": f"{NS}:{small}"},
            },
        )
        recipe_count += 2

    return {"blocks": len(BLOCKS), "items": len(ITEMS), "loot_tables": lt_count, "recipes": recipe_count}


def main() -> None:
    jar_names, _, _ = verify_ids_against_jar()
    data_counts = write_clean_room_data()
    asset_counts = write_clean_room_asset_overrides(jar_names)
    verify_arr_zero_leaks()
    verify_all_blockstate_props(jar_names)
    ensure_client_jar_layer()
    print(
        f"[ARR] Generated {data_counts['blocks']} blocks, {data_counts['items']} items, 1 creative tab, "
        f"{data_counts['loot_tables']} loot tables, {data_counts['recipes']} recipes; "
        f"clean-room asset overrides: {asset_counts['items']} items, {asset_counts['models']} models, "
        f"{asset_counts['blockstates']} blockstates (arr=0, 97/97 blockstate props verified)."
    )


if __name__ == "__main__":
    main()
