#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 registration descriptors, clean-room asset
overrides, loot tables, and creative tab for Excessive Utilities, and wire the
player's local jar as a client-only [[jar]] passive asset layer.

Asset policy: ARR_USE_JAR
- Upstream textures, models, blockstates, sounds, and lang files are NEVER copied
  into mod/assets/ or the .hmod package.
- Client-side assets are layered passively from the player's local jar via
  `cargo-horizon-mod horizon-mod use-jar --take assets/excessive_utilities`.
- Files emitted under mod/assets/excessive_utilities/ are 100% clean-room JSON:
  * items/*.json: MC 26.4.1 item model definition pointers
  * blockstates/*.json: 9 aliases for compressed cobblestone 1..8 & dark_glass
  * models/block/*.json: clean-room cube/cylinder/spike geometry for reinforced_glass
    and the 6 drums + 7 spikes (replacing neoforge:obj custom loaders)
  * models/item/*.json: 10 item model parents for missing jar item models
  * lang/en_us.json: 16 missing display names only (merged over jar lang)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/excessive-utilities-1.21.1-1.11.0-build.69.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "excessive_utilities"
ASSET_POLICY = "ARR_USE_JAR"

HORIZ_DIRS = ["north", "south", "east", "west"]
ALL_DIRS = ["down", "up", "north", "south", "east", "west"]
AGES_0_7 = [str(i) for i in range(8)]
POWER_0_15 = [str(i) for i in range(16)]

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
# NOTE: Zero minecraft:furnace or minecraft:chest templates!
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

    # --- Generators (16 non-rainbow + Rainbow + 2 slabs) ---
    # All 16 non-rainbow generators use minecraft:iron_block + explicit facing/lit state_properties.
    ("survivalist_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("furnace_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("overclocked_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("culinary_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("disenchantment_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("ender_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("explosive_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("frosty_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("halitosis_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("heated_redstone_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("magmatic_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("nether_star_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 4, True, False, True),
    ("pink_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("potion_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("slimy_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("death_generator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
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
    ("trash_can_chest", "minecraft:oak_planks", 2.5, 4.0, "minecraft:oak_planks", 0, False, False, True),

    # --- Machines & Automation ---
    ("machine_block", "minecraft:iron_block", 3.0, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("furnace", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    ("crusher", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, True, False, True),
    # Resonator is [0,0,0]..[16,15,16] -> occludes=False
    ("resonator", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", 0, False, False, True),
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
    # Ender Porcupine is thin cutout planes -> occludes=False
    ("ender_porcupine", "minecraft:obsidian", 3.0, 6.0, "minecraft:obsidian", 0, False, False, True),
    ("magical_snow_globe", "minecraft:glass", 1.5, 2.0, "minecraft:glass", 8, False, False, True),
    ("creative_energy_source", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:amethyst_block", 12, True, False, True),
    # Creative Chest is [1,0,1]..[15,14,15] -> occludes=False
    ("creative_chest", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:amethyst_block", 8, False, False, True),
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
    # Keep minecraft:poppy so crops can be placed on End Stone / Redstone Ore (non-farmland)
    ("ender_lily", "minecraft:poppy", 0.0, 0.0, "minecraft:grass_block", 0, False, True, True),
    ("red_orchid", "minecraft:poppy", 0.0, 0.0, "minecraft:grass_block", 0, False, True, True),
    ("depths_portal", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:obsidian", 11, False, False, True),
    ("last_millennium_portal", "minecraft:obsidian", -1.0, 3600000.0, "minecraft:obsidian", 11, False, False, True),
]

# Clean-room compressed cobblestone tiers (1..8)
COMPRESSED_PREFIXES = [
    "compressed",
    "double_compressed",
    "triple_compressed",
    "quadruple_compressed",
    "quintuple_compressed",
    "sextuple_compressed",
    "septuple_compressed",
    "octuple_compressed",
]
for tier, prefix in enumerate(COMPRESSED_PREFIXES, start=1):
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

# Exact blockstate property declarations matching every block's blockstate JSON.
def _facing_horiz() -> tuple[dict, dict]:
    return ({"facing": {"type": "enum", "values": HORIZ_DIRS}}, {"facing": "north"})

def _facing_all(default: str = "up") -> tuple[dict, dict]:
    return ({"facing": {"type": "enum", "values": ALL_DIRS}}, {"facing": default})

def _facing_lit() -> tuple[dict, dict]:
    return (
        {
            "facing": {"type": "enum", "values": HORIZ_DIRS},
            "lit": {"type": "boolean"},
        },
        {"facing": "north", "lit": "false"},
    )

def _facing_enabled() -> tuple[dict, dict]:
    return (
        {
            "facing": {"type": "enum", "values": HORIZ_DIRS},
            "enabled": {"type": "boolean"},
        },
        {"facing": "north", "enabled": "false"},
    )

def _transfer_node_props() -> tuple[dict, dict]:
    sp: dict = {"placed_on": {"type": "enum", "values": ALL_DIRS}}
    ds: dict = {"placed_on": "down"}
    for d in ALL_DIRS:
        sp[d] = {"type": "boolean"}
        ds[d] = "false"
    return (sp, ds)

def _transfer_pipe_props() -> tuple[dict, dict]:
    sp: dict = {}
    ds: dict = {}
    for d in ALL_DIRS:
        sp[d] = {"type": "enum", "values": ["blocked", "connected"]}
        ds[d] = "blocked"
    return (sp, ds)

GENERATORS_16 = [
    "survivalist_generator",
    "furnace_generator",
    "overclocked_generator",
    "culinary_generator",
    "disenchantment_generator",
    "ender_generator",
    "explosive_generator",
    "frosty_generator",
    "halitosis_generator",
    "heated_redstone_generator",
    "magmatic_generator",
    "nether_star_generator",
    "pink_generator",
    "potion_generator",
    "slimy_generator",
    "death_generator",
]

BLOCK_STATE_SPECS: dict[str, tuple[dict, dict]] = {}
for g in GENERATORS_16:
    BLOCK_STATE_SPECS[g] = _facing_lit()
BLOCK_STATE_SPECS["furnace"] = _facing_lit()

for b in [
    "advanced_filing_cabinet",
    "conveyor_belt",
    "creative_chest",
    "filing_cabinet",
    "mini_chest",
    "slightly_larger_chest",
    "trash_can",
    "trash_can_chest",
    "trash_can_energy",
    "trash_can_fluid",
]:
    BLOCK_STATE_SPECS[b] = _facing_horiz()

for b in [
    "wooden_spike",
    "stone_spike",
    "iron_spike",
    "golden_spike",
    "diamond_spike",
    "netherite_spike",
    "creative_spike",
    "ender_flux_crystal",
]:
    BLOCK_STATE_SPECS[b] = _facing_all("up")

for b in ["mechanical_miner", "mechanical_user", "quantum_quarry_actuator"]:
    BLOCK_STATE_SPECS[b] = _facing_all("north")

for b in ["crusher", "enchanter"]:
    BLOCK_STATE_SPECS[b] = _facing_enabled()

BLOCK_STATE_SPECS["ender_collector"] = (
    {
        "facing": {"type": "enum", "values": ALL_DIRS},
        "powered": {"type": "boolean"},
    },
    {"facing": "up", "powered": "false"},
)
BLOCK_STATE_SPECS["moon_stone_ore"] = (
    {"visible": {"type": "boolean"}},
    {"visible": "true"},
)
BLOCK_STATE_SPECS["deepslate_moon_stone_ore"] = (
    {"visible": {"type": "boolean"}},
    {"visible": "true"},
)
BLOCK_STATE_SPECS["ender_lily"] = (
    {"age": {"type": "enum", "values": AGES_0_7}},
    {"age": "0"},
)
BLOCK_STATE_SPECS["red_orchid"] = (
    {"age": {"type": "enum", "values": AGES_0_7}},
    {"age": "0"},
)
BLOCK_STATE_SPECS["redstone_clock"] = (
    {
        "enabled": {"type": "boolean"},
        "powered": {"type": "boolean"},
    },
    {"enabled": "true", "powered": "false"},
)
BLOCK_STATE_SPECS["redstone_lantern"] = (
    {"power": {"type": "enum", "values": POWER_0_15}},
    {"power": "0"},
)
BLOCK_STATE_SPECS["blackout_curtain"] = (
    {d: {"type": "boolean"} for d in HORIZ_DIRS},
    {d: "false" for d in HORIZ_DIRS},
)
BLOCK_STATE_SPECS["transfer_pipe"] = _transfer_pipe_props()
for node in [
    "energy_retrieval_node",
    "energy_transfer_node",
    "fluid_retrieval_node",
    "fluid_transfer_node",
    "item_retrieval_node",
    "item_transfer_node",
]:
    BLOCK_STATE_SPECS[node] = _transfer_node_props()

# Clean-room per-state light for lit generators (base light for nether_star_generator handled here too).
STATE_LIGHT_SPECS: dict[str, dict] = {
    g: {
        "properties": ["lit"],
        "values": {"false": 4 if g == "nether_star_generator" else 0, "true": 13},
    }
    for g in GENERATORS_16
}
STATE_LIGHT_SPECS["furnace"] = {"properties": ["lit"], "values": {"false": 0, "true": 13}}

# Clean-room blockstate aliases for the 9 blocks whose upstream IDs differ or are absent.
BLOCKSTATE_ALIASES: dict[str, str] = {
    f"{prefix}_cobblestone": f"{NS}:block/compressed_cobblestone_{tier}"
    for tier, prefix in enumerate(COMPRESSED_PREFIXES, start=1)
}
BLOCKSTATE_ALIASES["dark_glass"] = f"{NS}:block/dark_ineffable_glass"

# Clean-room drum models replacing neoforge:obj loaders (block_id -> texture subdir in jar).
DRUM_TEX_DIRS: dict[str, str] = {
    "stone_drum": "stone",
    "iron_drum": "iron",
    "reinforced_large_drum": "reinforced",
    "demonically_gargantuan_drum": "demonic",
    "bedrockium_drum": "bedrockium",
    "creative_drum": "creative",
}

# Clean-room spike models replacing neoforge:obj loaders (block_id -> texture subdir in jar).
SPIKE_TEX_DIRS: dict[str, str] = {
    "wooden_spike": "wooden",
    "stone_spike": "stone",
    "iron_spike": "iron",
    "golden_spike": "golden",
    "diamond_spike": "diamond",
    "netherite_spike": "netherite",
    "creative_spike": "creative",
}

# Clean-room lang generation: because Horizon/AssetVFS replaces the jar's lang/en_us.json
# when a mod provides the same path, emit a complete clean-room table for all declared
# blocks, items, and the creative tab (never copies upstream lang file bytes).
_ACRONYMS = {"fe": "FE", "qed": "QED", "gp": "GP", "bfs": "BFS", "dfs": "DFS"}
CLEAN_ROOM_LANG_OVERRIDES: dict[str, str] = {
    f"itemGroup.{NS}": "Excessive Utilities",
    "item.excessive_utilities.angel_ring_bat": "Angel Ring (Bat)",
    "item.excessive_utilities.angel_ring_butterfly": "Angel Ring (Butterfly)",
    "item.excessive_utilities.angel_ring_demon": "Angel Ring (Demon)",
    "item.excessive_utilities.angel_ring_feather": "Angel Ring (Feather)",
    "item.excessive_utilities.angel_ring_gold": "Angel Ring (Gold)",
    "item.excessive_utilities.angel_ring_invisible": "Angel Ring (Invisible)",
    "item.excessive_utilities.wardens_wake": "Warden's Wake",
    "item.excessive_utilities.builders_wand": "Builder's Wand",
    "item.excessive_utilities.creative_builders_wand": "Creative Builder's Wand",
    "block.excessive_utilities.block_of_bedrockium": "Block of Bedrockium",
    "block.excessive_utilities.block_of_demon_metal": "Block of Demon Metal",
    "block.excessive_utilities.block_of_enchanted_metal": "Block of Enchanted Metal",
    "block.excessive_utilities.block_of_evil_infused_iron": "Block of Evil Infused Iron",
    "block.excessive_utilities.block_of_unstable_ingot": "Block of Unstable Ingot",
    "block.excessive_utilities.ring_of_the_flying_squid": "Ring of the Flying Squid",
    "item.excessive_utilities.ring_of_the_flying_squid": "Ring of the Flying Squid",
}


def _humanize_id(raw_id: str) -> str:
    words = raw_id.split("_")
    out = []
    for i, w in enumerate(words):
        if w in _ACRONYMS:
            out.append(_ACRONYMS[w])
        elif i > 0 and w in ("of", "the"):
            out.append(w)
        else:
            out.append(w.capitalize())
    return " ".join(out)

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


def _make_drum_model(tex_dir: str) -> dict:
    """Clean-room stepped octagonal/barrel drum model using jar drum textures."""
    top = f"{NS}:block/drum/{tex_dir}/top"
    side = f"{NS}:block/drum/{tex_dir}/center"
    band = f"{NS}:block/drum/center_colored"
    def box(x0: int, y0: int, z0: int, x1: int, y1: int, z1: int, tex_side: str, tex_cap: str) -> dict:
        faces = {
            "north": {"texture": tex_side},
            "south": {"texture": tex_side},
            "east": {"texture": tex_side},
            "west": {"texture": tex_side},
            "up": {"texture": tex_cap},
            "down": {"texture": tex_cap},
        }
        return {"from": [x0, y0, z0], "to": [x1, y1, z1], "faces": faces}
    return {
        "parent": "minecraft:block/block",
        "textures": {
            "particle": top,
            "top": top,
            "side": side,
            "band": band,
        },
        "elements": [
            box(2, 0, 2, 14, 2, 14, "#side", "#top"),
            box(3, 2, 3, 13, 6, 13, "#side", "#top"),
            box(2, 6, 2, 14, 10, 14, "#band", "#top"),
            box(3, 10, 3, 13, 14, 13, "#side", "#top"),
            box(2, 14, 2, 14, 16, 14, "#side", "#top"),
        ],
    }


def _make_spike_model(tier: str) -> dict:
    """Clean-room stepped tapered spike pyramid model using jar spike textures."""
    base = f"{NS}:block/spike/{tier}/base"
    side = f"{NS}:block/spike/{tier}/side"
    def tier_box(inset: int, y0: int, y1: int) -> dict:
        faces = {
            "north": {"texture": "#side"},
            "south": {"texture": "#side"},
            "east": {"texture": "#side"},
            "west": {"texture": "#side"},
            "up": {"texture": "#side"},
        }
        if y0 == 0:
            faces["down"] = {"texture": "#base", "cullface": "down"}
        return {
            "from": [inset, y0, inset],
            "to": [16 - inset, y1, 16 - inset],
            "faces": faces,
        }
    return {
        "parent": "minecraft:block/block",
        "textures": {
            "particle": base,
            "base": base,
            "side": side,
        },
        "elements": [
            tier_box(0, 0, 2),
            tier_box(2, 2, 6),
            tier_box(4, 6, 10),
            tier_box(6, 10, 14),
            tier_box(7, 14, 16),
        ],
    }


def build_clean_room_assets() -> dict[str, int]:
    """Recreate mod/assets/ with 100% clean-room JSON overrides (ZERO upstream bytes)."""
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)
    ns_dir = assets_dir / NS
    (ns_dir / "items").mkdir(parents=True, exist_ok=True)
    (ns_dir / "blockstates").mkdir(parents=True, exist_ok=True)
    (ns_dir / "models" / "block").mkdir(parents=True, exist_ok=True)
    (ns_dir / "models" / "item").mkdir(parents=True, exist_ok=True)
    (ns_dir / "lang").mkdir(parents=True, exist_ok=True)

    # 1. Clean-room blockstate aliases (9 missing blockstates)
    n_bs = 0
    for bid, model_ref in sorted(BLOCKSTATE_ALIASES.items()):
        cc.write_json(
            ns_dir / "blockstates" / f"{bid}.json",
            {"variants": {"": {"model": model_ref}}},
        )
        cc.write_json(
            ns_dir / "models" / "item" / f"{bid}.json",
            {"parent": model_ref},
        )
        n_bs += 1

    # 2. Clean-room reinforced_glass block & item model (missing in upstream 1.11.0 jar)
    cc.write_json(
        ns_dir / "models" / "block" / "reinforced_glass.json",
        {
            "parent": "minecraft:block/cube_all",
            "render_type": "minecraft:translucent",
            "textures": {"all": f"{NS}:block/thickened_glass/particle"},
        },
    )
    cc.write_json(
        ns_dir / "models" / "item" / "reinforced_glass.json",
        {"parent": f"{NS}:block/reinforced_glass"},
    )
    n_models = 1

    # 3. Clean-room drum & spike models (eliminating all 13 neoforge:obj custom loaders)
    for bid, tex_dir in sorted(DRUM_TEX_DIRS.items()):
        cc.write_json(ns_dir / "models" / "block" / f"{bid}.json", _make_drum_model(tex_dir))
        n_models += 1
    for bid, tier in sorted(SPIKE_TEX_DIRS.items()):
        cc.write_json(ns_dir / "models" / "block" / f"{bid}.json", _make_spike_model(tier))
        n_models += 1

    # 3a. Clean-room cube_bottom_top overrides (replacing minecraft:block/cube_top, absent in MC 26.4.1)
    cube_top_overrides: dict[str, dict[str, str]] = {
        "creative_mill": {
            "bottom": f"{NS}:block/creative_mill/side",
            "side": f"{NS}:block/creative_mill/side",
            "top": f"{NS}:block/creative_mill/top",
        },
        "machine_block": {
            "bottom": f"{NS}:block/machine_block/bottom",
            "side": f"{NS}:block/machine_block/side",
            "top": f"{NS}:block/machine_block/top",
        },
        "wireless_fe_battery": {
            "particle": f"{NS}:block/wireless_fe_battery/side",
            "bottom": f"{NS}:block/wireless_fe_battery/side",
            "side": f"{NS}:block/wireless_fe_battery/side",
            "top": f"{NS}:block/wireless_fe_battery/top",
        },
    }
    for bid, textures in sorted(cube_top_overrides.items()):
        cc.write_json(
            ns_dir / "models" / "block" / f"{bid}.json",
            {
                "parent": "minecraft:block/cube_bottom_top",
                "textures": textures,
            },
        )
        n_models += 1

    # 3b. Clean-room transfer_pipe item model (fixes upstream self-parent cycle bug)
    pipe_tex = f"{NS}:block/transfer_pipe/pipe"
    def _pipe_bar(x0: int, y0: int, z0: int, x1: int, y1: int, z1: int) -> dict:
        return {
            "from": [x0, y0, z0],
            "to": [x1, y1, z1],
            "faces": {d: {"texture": "#pipe"} for d in ("north", "south", "east", "west", "up", "down")},
        }
    cc.write_json(
        ns_dir / "models" / "item" / "transfer_pipe.json",
        {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {"particle": pipe_tex, "pipe": pipe_tex},
            "elements": [
                _pipe_bar(6, 0, 6, 10, 16, 10),
                _pipe_bar(0, 6, 6, 16, 10, 10),
                _pipe_bar(6, 6, 0, 10, 10, 16),
            ],
        },
    )

    # 4. Clean-room MC 26.4.1 items/*.json pointers for all jar item models + declared items
    item_ids: set[str] = {b[0] for b in BLOCKS} | {i[0] for i in ITEMS}
    if JAR_PATH.exists():
        prefix = f"assets/{NS}/models/item/"
        with zipfile.ZipFile(JAR_PATH, "r") as zf:
            for name in zf.namelist():
                if name.startswith(prefix) and name.endswith(".json"):
                    rel = name[len(prefix):-5]
                    if "/" not in rel:
                        item_ids.add(rel)
    for iid in sorted(item_ids):
        cc.write_item_definition(MOD_DIR, NS, iid)

    # 5. Complete clean-room lang table for all declared blocks, items, and creative tab
    # (prevents mod lang file from shadowing jar entries).
    lang_out: dict[str, str] = {f"itemGroup.{NS}": "Excessive Utilities"}
    for b in BLOCKS:
        bid = b[0]
        key = f"block.{NS}.{bid}"
        lang_out[key] = CLEAN_ROOM_LANG_OVERRIDES.get(key, _humanize_id(bid))
    for i in ITEMS:
        iid = i[0]
        key = f"item.{NS}.{iid}"
        lang_out[key] = CLEAN_ROOM_LANG_OVERRIDES.get(key, _humanize_id(iid))
    cc.write_json(ns_dir / "lang" / "en_us.json", dict(sorted(lang_out.items())))

    return {"blockstates": n_bs, "block_models": n_models, "item_defs": len(item_ids), "lang_keys": len(lang_out)}


def build_horizon_descriptors() -> tuple[int, int]:
    """Emit clean-room Horizon 26.4.1 block, item, creative_tab, and loot_table JSON."""
    ns_data = MOD_DIR / "data" / NS
    horizon_root = ns_data / "horizon"
    loot_root = ns_data / "loot_table"
    for p in (horizon_root, loot_root):
        if p.exists():
            shutil.rmtree(p)

    block_dir = horizon_root / "block"
    item_dir = horizon_root / "item"
    tab_dir = horizon_root / "creative_tab"
    block_loot_dir = loot_root / "blocks"
    for d in (block_dir, item_dir, tab_dir, block_loot_dir):
        d.mkdir(parents=True, exist_ok=True)

    for (bid, template, hardness, blast, sounds, light, occludes, _random_ticks, has_item) in BLOCKS:
        assert sounds in VALID_SOUND_BLOCKS, f"Invalid sound block {sounds!r} for {bid}"
        assert template not in ("minecraft:furnace", "minecraft:blast_furnace", "minecraft:smoker", "minecraft:barrel", "minecraft:chest", "minecraft:fire"), (
            f"Disallowed template {template!r} for {bid}"
        )
        props: dict = {
            "hardness": hardness,
            "explosion_resistance": blast,
            "sounds": sounds,
        }
        if light > 0 and bid not in STATE_LIGHT_SPECS:
            props["light"] = light
        if not occludes:
            props["occludes"] = False
        spec: dict = {
            "template": template,
            "properties": props,
            "item": has_item,
        }
        if bid in BLOCK_STATE_SPECS:
            sp, ds = BLOCK_STATE_SPECS[bid]
            spec["state_properties"] = sp
            spec["default_state"] = ds
        if bid in STATE_LIGHT_SPECS:
            sl = STATE_LIGHT_SPECS[bid]
            # Validate state_light properties are strictly declared in state_properties.
            for p_name in sl["properties"]:
                assert p_name in spec.get("state_properties", {}), f"state_light prop {p_name} missing on {bid}"
            spec["state_light"] = sl
        cc.write_json(block_dir / f"{bid}.json", spec)

        # Clean-room MC 26.4.1 self-drop loot table (singular condition, int rolls, no bonus_rolls)
        cc.write_json(
            block_loot_dir / f"{bid}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"{NS}:{bid}",
                            }
                        ],
                        "condition": {
                            "type": "minecraft:survives_explosion",
                        },
                    }
                ],
                "random_sequence": f"{NS}:blocks/{bid}",
            },
        )

    for (iid, template, max_stack) in ITEMS:
        cc.write_json(
            item_dir / f"{iid}.json",
            {
                "template": template,
                "max_stack_size": max_stack,
            },
        )

    all_tab_items = [f"{NS}:{b[0]}" for b in BLOCKS] + [f"{NS}:{i[0]}" for i in ITEMS]
    cc.write_json(
        tab_dir / f"{NS}.json",
        {
            "title": f"itemGroup.{NS}",
            "icon": f"{NS}:angel_ring",
            "items": all_tab_items,
        },
    )

    return len(BLOCKS), len(ITEMS)


def main() -> None:
    asset_stats = build_clean_room_assets()
    n_blocks, n_items = build_horizon_descriptors()

    # Wire player's local jar as a client-only [[jar]] passive asset layer (idempotent).
    if JAR_PATH.exists():
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[f"assets/{NS}"])
        jar_status = f"wired client-only [[jar]] (assets/{NS})"
    else:
        jar_status = "jar not present at build time"

    print(
        f"[{ASSET_POLICY}] Clean-room descriptors: blocks={n_blocks}, items={n_items}, "
        f"loot_tables={n_blocks}, creative_tab=1; assets={asset_stats}; {jar_status}"
    )


if __name__ == "__main__":
    main()
