#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 registration descriptors for Excessive Utilities
and wire the player's local jar as a client-only [[jar]] passive asset layer.

Asset policy: ARR_USE_JAR
- Upstream textures, models, blockstates, sounds, and lang files are NEVER copied
  into mod/assets/ or the .hmod package.
- Client-side assets are layered passively from the player's local jar via
  `cargo-horizon-mod horizon-mod use-jar --take assets/excessive_utilities`.
- `mod/data/excessive_utilities/horizon/{block,item}/*.json` are clean-room
  Horizon 26.4.1 registry descriptors written from scratch.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/excessive-utilities-1.21.1-1.11.0-build.69.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "excessive_utilities"
ASSET_POLICY = "ARR_USE_JAR"

# Real Minecraft block IDs allowed for "sounds" in Horizon 26.4.1 (never sound-group names!)
VALID_SOUND_BLOCKS = {
    "minecraft:stone",
    "minecraft:iron_block",
    "minecraft:gold_block",
    "minecraft:diamond_block",
    "minecraft:netherite_block",
    "minecraft:oak_planks",
    "minecraft:glass",
    "minecraft:obsidian",
    "minecraft:cobblestone",
    "minecraft:dirt",
    "minecraft:grass_block",
    "minecraft:netherrack",
    "minecraft:torch",
    "minecraft:quartz_block",
    "minecraft:anvil",
    "minecraft:chest",
    "minecraft:amethyst_block",
}

# Clean-room block registry specs:
# (id, template, hardness, explosion_resistance, sounds_block, light, occludes, random_ticks, item)
BLOCKS: list[tuple] = [
    # --- Grid Power Mills & Panels (9) ---
    ("manual_mill", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("solar_panel", "minecraft:iron_block", 2.0, 4.0, "minecraft:glass", 0, False, False, True),
    ("lunar_panel", "minecraft:iron_block", 2.0, 4.0, "minecraft:glass", 0, False, False, True),
    ("lava_mill", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 6, False, False, True),
    ("fire_mill", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 4, False, False, True),
    ("water_mill", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("wind_mill", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("dragon_egg_mill", "minecraft:obsidian", 5.0, 1200.0, "minecraft:obsidian", 8, False, False, True),
    ("creative_mill", "minecraft:bedrock", -1.0, 3600000.0, "minecraft:amethyst_block", 12, False, False, True),

    # --- Generators (16 non-rainbow + Rainbow) ---
    ("survivalist_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("furnace_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("overclocked_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("culinary_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("disenchantment_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("ender_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("explosive_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("frosty_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("halitosis_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("heated_redstone_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("magmatic_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("nether_star_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 4, True, False, True),
    ("pink_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("potion_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("slimy_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("death_generator", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("rainbow_generator", "minecraft:iron_block", 5.0, 12.0, "minecraft:diamond_block", 15, True, False, True),
    ("rainbow_generator_bottom_slab", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 4, False, False, True),
    ("rainbow_generator_top_slab", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 4, False, False, True),

    # --- Spikes (7 tiers matching bytecode) ---
    ("wooden_spike", "minecraft:oak_planks", 2.0, 3.0, "minecraft:oak_planks", 0, False, False, True),
    ("stone_spike", "minecraft:cobblestone", 2.0, 6.0, "minecraft:cobblestone", 0, False, False, True),
    ("iron_spike", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("golden_spike", "minecraft:gold_block", 3.0, 6.0, "minecraft:gold_block", 0, False, False, True),
    ("diamond_spike", "minecraft:diamond_block", 5.0, 6.0, "minecraft:diamond_block", 0, False, False, True),
    ("netherite_spike", "minecraft:netherite_block", 50.0, 1200.0, "minecraft:netherite_block", 0, False, False, True),
    ("creative_spike", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:obsidian", 0, False, False, True),

    # --- Fluid Drums (5 + creative) ---
    ("stone_drum", "minecraft:stone", 2.5, 6.0, "minecraft:stone", 0, False, False, True),
    ("iron_drum", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("reinforced_large_drum", "minecraft:iron_block", 4.5, 10.0, "minecraft:iron_block", 0, False, False, True),
    ("demonically_gargantuan_drum", "minecraft:iron_block", 5.0, 20.0, "minecraft:netherrack", 0, False, False, True),
    ("bedrockium_drum", "minecraft:obsidian", 50.0, 1200.0, "minecraft:obsidian", 0, False, False, True),
    ("creative_drum", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:amethyst_block", 0, False, False, True),

    # --- Trash Cans (4) ---
    ("trash_can", "minecraft:stone", 2.0, 4.0, "minecraft:stone", 0, False, False, True),
    ("trash_can_fluid", "minecraft:stone", 2.0, 4.0, "minecraft:stone", 0, False, False, True),
    ("trash_can_energy", "minecraft:stone", 2.0, 4.0, "minecraft:stone", 0, False, False, True),
    ("trash_can_chest", "minecraft:chest", 2.5, 4.0, "minecraft:oak_planks", 0, False, False, True),

    # --- Machines & Automation ---
    ("machine_block", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("furnace", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("crusher", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("resonator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("qed", "minecraft:obsidian", 5.0, 20.0, "minecraft:obsidian", 4, True, False, True),
    ("enchanter", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 4, True, False, True),
    ("mechanical_miner", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("mechanical_user", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("ender_quarry", "minecraft:iron_block", 5.0, 12.0, "minecraft:obsidian", 0, True, False, True),
    ("quantum_quarry", "minecraft:iron_block", 6.0, 20.0, "minecraft:diamond_block", 4, True, False, True),
    ("quantum_quarry_actuator", "minecraft:iron_block", 4.0, 10.0, "minecraft:iron_block", 0, True, False, True),
    ("ender_marker", "minecraft:torch", 0.0, 0.0, "minecraft:torch", 7, False, False, True),
    ("ender_flux_crystal", "minecraft:glass", 2.0, 4.0, "minecraft:amethyst_block", 6, False, False, True),
    ("ender_core", "minecraft:obsidian", 4.0, 12.0, "minecraft:obsidian", 4, True, False, True),
    ("ender_thermic_pump", "minecraft:iron_block", 4.0, 10.0, "minecraft:iron_block", 0, True, False, True),
    ("wireless_fe_transmitter", "minecraft:iron_block", 2.5, 4.0, "minecraft:iron_block", 4, False, False, True),
    ("wireless_fe_battery", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 2, True, False, True),

    # --- Transfer System ---
    ("transfer_pipe", "minecraft:glass", 0.5, 1.0, "minecraft:stone", 0, False, False, True),
    ("item_transfer_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    ("item_retrieval_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    ("fluid_transfer_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    ("fluid_retrieval_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    ("energy_transfer_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),
    ("energy_retrieval_node", "minecraft:iron_block", 1.5, 3.0, "minecraft:stone", 0, False, False, True),

    # --- Redstone, Utility & World Control ---
    ("redstone_clock", "minecraft:stone", 2.0, 4.0, "minecraft:stone", 2, True, False, True),
    ("redstone_lantern", "minecraft:iron_block", 1.5, 4.0, "minecraft:glass", 7, False, False, True),
    ("angel_block", "minecraft:obsidian", 0.5, 1.0, "minecraft:stone", 0, True, False, True),
    ("chandelier", "minecraft:torch", 0.5, 0.5, "minecraft:torch", 14, False, False, True),
    ("magnum_torch", "minecraft:torch", 1.5, 3.0, "minecraft:oak_planks", 14, False, False, True),
    ("sound_muffler", "minecraft:white_wool", 0.8, 0.8, "minecraft:stone", 0, True, False, True),
    ("conveyor_belt", "minecraft:iron_block", 1.0, 2.0, "minecraft:iron_block", 0, False, False, True),
    ("cursed_earth", "minecraft:grass_block", 0.6, 0.6, "minecraft:grass_block", 0, True, True, True),
    ("peaceful_table", "minecraft:oak_planks", 2.5, 3.0, "minecraft:oak_planks", 0, False, False, True),
    ("trading_post", "minecraft:oak_planks", 2.5, 3.0, "minecraft:oak_planks", 0, True, False, True),
    ("resturbed_mob_spawner", "minecraft:obsidian", 5.0, 6.0, "minecraft:iron_block", 0, False, False, True),
    ("mini_chest", "minecraft:oak_planks", 1.5, 2.0, "minecraft:oak_planks", 0, False, False, True),
    ("slightly_larger_chest", "minecraft:oak_planks", 2.5, 3.0, "minecraft:oak_planks", 0, True, False, True),
    ("filing_cabinet", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("advanced_filing_cabinet", "minecraft:iron_block", 4.0, 8.0, "minecraft:iron_block", 0, True, False, True),
    ("scanner", "minecraft:stone", 2.5, 4.0, "minecraft:stone", 0, True, False, True),
    ("ender_collector", "minecraft:obsidian", 3.0, 6.0, "minecraft:obsidian", 0, False, False, True),
    ("ender_porcupine", "minecraft:obsidian", 3.0, 6.0, "minecraft:obsidian", 0, True, False, True),
    ("magical_snow_globe", "minecraft:glass", 1.5, 2.0, "minecraft:glass", 8, False, False, True),
    ("creative_energy_source", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:amethyst_block", 12, True, False, True),
    ("creative_chest", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:amethyst_block", 8, True, False, True),
    ("creative_harvest", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:amethyst_block", 8, True, False, True),

    # --- Materials, Ores, Glass & Storage Blocks ---
    ("magical_wood", "minecraft:oak_planks", 2.5, 3.0, "minecraft:oak_planks", 4, True, False, True),
    ("magical_planks", "minecraft:oak_planks", 2.0, 3.0, "minecraft:oak_planks", 2, True, False, True),
    ("block_of_bedrockium", "minecraft:obsidian", 50.0, 1200.0, "minecraft:obsidian", 0, True, False, True),
    ("block_of_demon_metal", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", 4, True, False, True),
    ("block_of_enchanted_metal", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", 6, True, False, True),
    ("block_of_evil_infused_iron", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("block_of_unstable_ingot", "minecraft:iron_block", 5.0, 6.0, "minecraft:iron_block", 6, True, False, True),
    ("moon_stone_ore", "minecraft:stone", 3.0, 3.0, "minecraft:stone", 2, True, False, True),
    ("deepslate_moon_stone_ore", "minecraft:deepslate", 4.5, 3.0, "minecraft:stone", 2, True, False, True),
    ("thickened_glass", "minecraft:glass", 1.5, 3.0, "minecraft:glass", 0, False, False, True),
    ("dark_glass", "minecraft:glass", 1.5, 3.0, "minecraft:glass", 0, False, False, True),
    ("glowing_glass", "minecraft:glass", 1.0, 2.0, "minecraft:glass", 15, False, False, True),
    ("reinforced_glass", "minecraft:glass", 10.0, 1200.0, "minecraft:glass", 0, False, False, True),
    ("reinforced_dark_glass", "minecraft:glass", 10.0, 1200.0, "minecraft:glass", 0, False, False, True),
    ("obsidian_glass", "minecraft:glass", 10.0, 1200.0, "minecraft:glass", 0, False, False, True),
    ("redstone_glass", "minecraft:glass", 1.0, 2.0, "minecraft:glass", 4, False, False, True),
    ("golden_edged_glass", "minecraft:glass", 1.0, 2.0, "minecraft:glass", 0, False, False, True),
    ("blackout_curtain", "minecraft:white_wool", 0.5, 0.5, "minecraft:stone", 0, False, False, True),
    ("border_stone", "minecraft:stone", 2.0, 6.0, "minecraft:stone", 0, True, False, True),
    ("stoneburnt", "minecraft:stone", 2.0, 6.0, "minecraft:stone", 0, True, False, True),
    ("quartzburnt", "minecraft:quartz_block", 2.0, 6.0, "minecraft:quartz_block", 0, True, False, True),
    ("rainbow_stone", "minecraft:stone", 3.0, 6.0, "minecraft:quartz_block", 8, True, False, True),
    ("ender_lily", "minecraft:wheat", 0.0, 0.0, "minecraft:grass_block", 0, False, True, True),
    ("red_orchid", "minecraft:wheat", 0.0, 0.0, "minecraft:grass_block", 0, False, True, True),
    ("depths_portal", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:obsidian", 11, False, False, True),
    ("last_millennium_portal", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:obsidian", 11, False, False, True),
]

# Clean-room compressed cobblestone tiers (1..8)
for tier, prefix in enumerate([
    "compressed",
    "double_compressed",
    "triple_compressed",
    "quadruple_compressed",
    "quintuple_compressed",
    "sextuple_compressed",
    "septuple_compressed",
    "octuple_compressed",
], start=1):
    BLOCKS.append((
        f"{prefix}_cobblestone",
        "minecraft:cobblestone",
        round(2.0 * (1.4 ** tier), 1),
        round(6.0 * (1.8 ** tier), 1),
        "minecraft:cobblestone",
        0,
        True,
        False,
        True,
    ))

# Clean-room pure item registry specs: (id, template, max_stack)
ITEMS: list[tuple[str, str, int]] = [
    # Rings & Flight
    ("angel_ring", "minecraft:iron_ingot", 1),
    ("angel_ring_bat", "minecraft:iron_ingot", 1),
    ("angel_ring_butterfly", "minecraft:iron_ingot", 1),
    ("angel_ring_demon", "minecraft:iron_ingot", 1),
    ("angel_ring_feather", "minecraft:iron_ingot", 1),
    ("angel_ring_gold", "minecraft:iron_ingot", 1),
    ("angel_ring_invisible", "minecraft:iron_ingot", 1),
    ("chicken_wing_ring", "minecraft:iron_ingot", 1),
    ("ring_of_the_flying_squid", "minecraft:iron_ingot", 1),
    # Signature EU items
    ("unstable_ingot", "minecraft:iron_ingot", 1),
    ("semi_unstable_nugget", "minecraft:iron_nugget", 64),
    ("division_sigil", "minecraft:iron_ingot", 1),
    ("drop_of_evil", "minecraft:ender_pearl", 64),
    ("soul_fragment", "minecraft:iron_ingot", 64),
    ("power_manager", "minecraft:iron_ingot", 1),
    ("bag_of_holding", "minecraft:iron_ingot", 1),
    ("red_coal", "minecraft:coal", 64),
    ("heating_coil", "minecraft:iron_ingot", 1),
    ("watering_can", "minecraft:iron_ingot", 1),
    ("reinforced_watering_can", "minecraft:iron_ingot", 1),
    ("builders_wand", "minecraft:stick", 1),
    ("creative_builders_wand", "minecraft:stick", 1),
    ("destruction_wand", "minecraft:stick", 1),
    ("creative_destruction_wand", "minecraft:stick", 1),
    ("glass_cutter", "minecraft:shears", 1),
    ("precision_shears", "minecraft:shears", 1),
    ("pipe_wrench", "minecraft:iron_ingot", 1),
    ("paintbrush", "minecraft:stick", 1),
    ("trowel", "minecraft:iron_ingot", 1),
    ("golden_lasso", "minecraft:lead", 1),
    ("cursed_lasso", "minecraft:lead", 1),
    ("biome_marker", "minecraft:paper", 1),
    ("portable_scanner", "minecraft:compass", 1),
    ("indexer_remote", "minecraft:ender_pearl", 1),
    ("magical_apple", "minecraft:golden_apple", 64),
    ("magical_boomerang", "minecraft:stick", 1),
    ("sonar_goggles", "minecraft:iron_helmet", 1),
    # Tools & Weapons
    ("healing_axe", "minecraft:iron_axe", 1),
    ("fire_axe", "minecraft:iron_axe", 1),
    ("destruction_pickaxe", "minecraft:diamond_pickaxe", 1),
    ("erosion_shovel", "minecraft:diamond_shovel", 1),
    ("reversing_hoe", "minecraft:diamond_hoe", 1),
    ("etheric_sword", "minecraft:diamond_sword", 1),
    ("kikoku", "minecraft:netherite_sword", 1),
    ("compound_bow", "minecraft:bow", 1),
    ("wooden_sickle", "minecraft:wooden_hoe", 1),
    ("stone_sickle", "minecraft:stone_hoe", 1),
    ("iron_sickle", "minecraft:iron_hoe", 1),
    ("golden_sickle", "minecraft:golden_hoe", 1),
    ("diamond_sickle", "minecraft:diamond_hoe", 1),
    ("netherite_sickle", "minecraft:netherite_hoe", 1),
    # Upgrades (exact bytecode stack limits: basic=4, magical=16, ultimate=64)
    ("upgrade_base", "minecraft:iron_ingot", 64),
    ("speed_upgrade", "minecraft:iron_ingot", 4),
    ("speed_upgrade_magical", "minecraft:iron_ingot", 16),
    ("speed_upgrade_ultimate", "minecraft:iron_ingot", 64),
    ("stack_upgrade", "minecraft:iron_ingot", 64),
    ("world_interaction_upgrade", "minecraft:iron_ingot", 64),
    ("breadth_first_search_upgrade", "minecraft:iron_ingot", 64),
    ("depth_first_search_upgrade", "minecraft:iron_ingot", 64),
    ("pseudo_round_robin_upgrade", "minecraft:iron_ingot", 64),
    ("creative_upgrade", "minecraft:iron_ingot", 64),
    # Crafting Components & Ingots
    ("bedrockium_ingot", "minecraft:iron_ingot", 64),
    ("demon_ingot", "minecraft:iron_ingot", 64),
    ("demon_nugget", "minecraft:iron_nugget", 64),
    ("enchanted_ingot", "minecraft:iron_ingot", 64),
    ("evil_infused_iron_ingot", "minecraft:iron_ingot", 64),
    ("evil_infused_iron_nugget", "minecraft:iron_nugget", 64),
    ("moon_stone", "minecraft:quartz", 64),
    ("lunar_reactive_dust", "minecraft:redstone", 64),
    ("eye_of_redstone", "minecraft:ender_eye", 64),
    ("redstone_gear", "minecraft:iron_ingot", 64),
    ("resonating_redstone_crystal", "minecraft:diamond_block", 64),
    ("sun_crystal", "minecraft:diamond_block", 1),
    ("ender_shard", "minecraft:ender_pearl", 64),
    ("opinium_core", "minecraft:nether_star", 16),
    ("item_filter", "minecraft:paper", 64),
    ("fluid_filter", "minecraft:paper", 64),
    ("ender_receiver", "minecraft:ender_pearl", 64),
    ("ender_transmitter", "minecraft:ender_pearl", 64),
    ("tesseract", "minecraft:ender_eye", 64),
    ("wardens_wake", "minecraft:echo_shard", 1),
]


def ensure_no_upstream_assets() -> None:
    """Strictly enforce ARR_USE_JAR: mod/assets must not contain copied upstream assets."""
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)
    assets_dir.mkdir(parents=True, exist_ok=True)


def build_horizon_descriptors() -> tuple[int, int]:
    """Emit clean-room Horizon 26.4.1 block and item registration JSON descriptors."""
    data_root = MOD_DIR / "data" / NS / "horizon"
    if data_root.exists():
        shutil.rmtree(data_root)

    block_dir = data_root / "block"
    item_dir = data_root / "item"
    block_dir.mkdir(parents=True, exist_ok=True)
    item_dir.mkdir(parents=True, exist_ok=True)

    for (bid, template, hardness, blast, sounds, light, occludes, random_ticks, has_item) in BLOCKS:
        assert sounds in VALID_SOUND_BLOCKS, f"Invalid sound block {sounds!r} for {bid}"
        props: dict = {
            "hardness": hardness,
            "explosion_resistance": blast,
            "sounds": sounds,
        }
        if light > 0:
            props["light"] = light
        if not occludes:
            props["occludes"] = False
        spec: dict = {
            "template": template,
            "properties": props,
            "item": has_item,
        }
        # Templates minecraft:grass_block / minecraft:wheat already inherit random ticking.
        cc.write_json(block_dir / f"{bid}.json", spec)

    for (iid, template, max_stack) in ITEMS:
        spec = {
            "template": template,
            "max_stack_size": max_stack,
        }
        cc.write_json(item_dir / f"{iid}.json", spec)

    return len(BLOCKS), len(ITEMS)


def main() -> None:
    ensure_no_upstream_assets()
    n_blocks, n_items = build_horizon_descriptors()

    # Wire player's local jar as a client-only [[jar]] passive asset layer (idempotent).
    if JAR_PATH.exists():
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/excessive_utilities"])
        jar_status = "wired client-only [[jar]] (assets/excessive_utilities)"
    else:
        jar_status = "jar not present at build time"

    print(f"[{ASSET_POLICY}] Clean-room descriptors: blocks={n_blocks}, items={n_items}; {jar_status}")


if __name__ == "__main__":
    main()
