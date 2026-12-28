#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 registry declarations for Railcraft Reborn.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local jar as a client-only [[jar]] layer (`take = ["assets/railcraft"]`)
  via `cargo-horizon-mod horizon-mod use-jar`.
- Emits clean-room `data/railcraft/horizon/{block,item,creative_tab}` JSON declarations
  using real vanilla block IDs for `sounds`.
"""
from __future__ import annotations

import hashlib
import json
import shutil
import sys
import zipfile
from pathlib import Path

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
    ("iron_one_way_track", "minecraft:rail", 0.7, 0.7, "minecraft:iron_block", False, False),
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
    # Machines & multiblocks
    ("coke_oven_bricks", "minecraft:bricks", 2.0, 6.0, "minecraft:stone", True, True),
    ("blast_furnace_bricks", "minecraft:bricks", 3.0, 10.0, "minecraft:stone", True, True),
    ("crusher", "minecraft:iron_block", 3.5, 10.0, "minecraft:iron_block", True, True),
    ("manual_rolling_machine", "minecraft:crafting_table", 2.5, 6.0, "minecraft:oak_planks", False, True),
    ("powered_rolling_machine", "minecraft:iron_block", 3.0, 8.0, "minecraft:iron_block", True, True),
    ("steam_oven", "minecraft:iron_block", 3.0, 8.0, "minecraft:iron_block", True, True),
    ("steam_turbine", "minecraft:iron_block", 3.5, 10.0, "minecraft:iron_block", True, True),
    ("water_tank_siding", "minecraft:oak_planks", 2.0, 4.0, "minecraft:oak_planks", False, True),
    ("low_pressure_steam_boiler_tank", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("high_pressure_steam_boiler_tank", "minecraft:iron_block", 4.0, 12.0, "minecraft:iron_block", True, True),
    ("solid_fueled_firebox", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("fluid_fueled_firebox", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("void_chest", "minecraft:obsidian", 5.0, 1200.0, "minecraft:stone", True, False),
    ("world_spike", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("personal_world_spike", "minecraft:iron_block", 3.0, 10.0, "minecraft:iron_block", True, True),
    ("chimney", "minecraft:bricks", 2.0, 6.0, "minecraft:stone", True, True),
    # Signals & detectors
    ("block_signal", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("distant_signal", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("token_signal", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, False),
    ("signal_controller_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, True),
    ("signal_receiver_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, True),
    ("signal_capacitor_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, True),
    ("signal_interlock_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, True),
    ("signal_sequencer_box", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", True, True),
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


def ensure_client_jar_layer() -> None:
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar not found at {JAR_PATH}; skipping use-jar.")
        return
    sha512 = hashlib.sha512(JAR_PATH.read_bytes()).hexdigest()
    manifest_text = MANIFEST.read_text(encoding="utf-8") if MANIFEST.exists() else ""
    if sha512 in manifest_text:
        print(f"[ARR] [[jar]] entry for {JAR_PATH.name} already present in horizon-mod.toml.")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/railcraft"])
    print(f"[ARR] Wired client-only [[jar]] layer take=['assets/railcraft'] for {JAR_PATH.name}.")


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


def verify_ids_against_jar() -> None:
    if not JAR_PATH.exists():
        return
    with zipfile.ZipFile(JAR_PATH) as z:
        names = z.namelist()
        bs = {n.split("/")[-1][:-5] for n in names if n.startswith("assets/railcraft/blockstates/") and n.endswith(".json")}
        im = {n.split("/")[-1][:-5] for n in names if n.startswith("assets/railcraft/models/item/") and n.endswith(".json")}
    bad_blocks = [bid for bid, *_ in BLOCKS if bid not in bs]
    bad_items = [iid for iid, _ in ITEMS if iid not in im]
    if bad_blocks or bad_items:
        raise SystemExit(f"[ARR] ID mismatch against upstream jar! blocks={bad_blocks} items={bad_items}")


def write_clean_room_registries() -> None:
    verify_ids_against_jar()

    # Ensure we NEVER emit any upstream assets into mod/assets/ (ARR compliance).
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)
    assets_dir.mkdir(parents=True, exist_ok=True)

    # Regenerate data/railcraft/horizon/ cleanly.
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    horizon_dir = data_dir / NS / "horizon"

    for bid, template, hardness, res, sound_block, requires_tool, occludes in BLOCKS:
        obj: dict = {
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

    print(f"[ARR] Generated {len(BLOCKS)} blocks, {len(ITEMS)} items, 1 creative tab under data/{NS}/horizon/.")


def main() -> None:
    write_clean_room_registries()
    ensure_client_jar_layer()


if __name__ == "__main__":
    main()
