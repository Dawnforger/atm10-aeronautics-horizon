#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Ars Additions from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPLv3)
Also emits Horizon 26.4.1 declarations:
- data/ars_additions/horizon/block/<id>.json (using real block IDs for `sounds`)
- data/ars_additions/horizon/item/<id>.json
- data/ars_additions/horizon/creative_tab/ars_additions.json
- assets/ars_additions/items/<id>.json (item model definitions for every block & item)

Intentionally skips compat/shared namespaces (`curios`, `carryon`, `neoforge`, `ars_nouveau`)
so this mod never collides with other ports.
"""
import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ars_additions-1.21.1-21.3.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "ars_additions"

# Functional + decorative blocks from AddonBlockNames.
# Note: Horizon requires `sounds` to be a real block ID (e.g. "minecraft:stone",
# "minecraft:iron_block", "minecraft:oak_planks", "minecraft:white_wool"),
# NOT sound-group names ("minecraft:iron_block", "minecraft:oak_planks", "minecraft:white_wool").
BLOCKS: dict[str, dict] = {
    # Functional blocks (4)
    "ender_source_jar": {
        "template": "minecraft:glass",
        "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:glass", "requires_tool": False, "occludes": False, "light": 4},
    },
    "warp_nexus": {
        "template": "minecraft:stone",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False},
    },
    "enchanting_wixie_cauldron": {
        "template": "minecraft:cauldron",
        "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True, "occludes": False},
    },
    "source_spawner": {
        "template": "minecraft:spawner",
        "properties": {"hardness": 5.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True, "occludes": False},
    },
    # Cracked decorative sourcestones (6)
    "cracked_sourcestone": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    "cracked_polished_sourcestone": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    "cracked_sourcestone_large_bricks": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    "cracked_polished_sourcestone_large_bricks": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    "cracked_sourcestone_small_bricks": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    "cracked_polished_sourcestone_small_bricks": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    # Chains (4)
    "archwood_chain": {"template": "minecraft:iron_chain", "properties": {"hardness": 2.0, "explosion_resistance": 3.0, "sounds": "minecraft:oak_planks", "occludes": False}},
    "sourcestone_chain": {"template": "minecraft:iron_chain", "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "occludes": False}},
    "polished_sourcestone_chain": {"template": "minecraft:iron_chain", "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "occludes": False}},
    "golden_chain": {"template": "minecraft:iron_chain", "properties": {"hardness": 5.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "occludes": False}},
    # Magelight lanterns (6)
    "magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:iron_block", "light": 15, "occludes": False}},
    "golden_magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:iron_block", "light": 15, "occludes": False}},
    "sourcestone_magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:stone", "light": 15, "occludes": False}},
    "polished_sourcestone_magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:stone", "light": 15, "occludes": False}},
    "archwood_magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:oak_planks", "light": 15, "occludes": False}},
    "soul_magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:iron_block", "light": 15, "occludes": False}},
    # Standard lanterns (4)
    "golden_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:iron_block", "light": 15, "occludes": False}},
    "sourcestone_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:stone", "light": 15, "occludes": False}},
    "polished_sourcestone_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:stone", "light": 15, "occludes": False}},
    "archwood_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:oak_planks", "light": 15, "occludes": False}},
    # Walls (4)
    "sourcestone_wall": {"template": "minecraft:stone_brick_wall", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    "polished_sourcestone_wall": {"template": "minecraft:stone_brick_wall", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    "cracked_sourcestone_wall": {"template": "minecraft:stone_brick_wall", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    "cracked_polished_sourcestone_wall": {"template": "minecraft:stone_brick_wall", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    # Buttons (2)
    "sourcestone_button": {"template": "minecraft:stone_button", "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:stone", "occludes": False}},
    "polished_sourcestone_button": {"template": "minecraft:stone_button", "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:stone", "occludes": False}},
    # Doors (2)
    "sourcestone_door": {"template": "minecraft:iron_door", "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    "polished_sourcestone_door": {"template": "minecraft:iron_door", "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    # Trapdoors (2)
    "sourcestone_trapdoor": {"template": "minecraft:iron_trapdoor", "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    "polished_sourcestone_trapdoor": {"template": "minecraft:iron_trapdoor", "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    # Carpet (1)
    "magebloom_carpet": {"template": "minecraft:purple_carpet", "properties": {"hardness": 0.1, "explosion_resistance": 0.1, "sounds": "minecraft:white_wool", "occludes": False}},
}

# Standalone items and exact durability (max_damage) from CharmRegistry$CharmType.
ITEMS: dict[str, dict] = {
    "warp_index": {"template": "minecraft:book", "max_stack_size": 1},
    "stabilized_warp_index": {"template": "minecraft:book", "max_stack_size": 1, "rarity": "uncommon"},
    "codex_entry": {"template": "minecraft:paper", "rarity": "uncommon"},
    "lost_codex_entry": {"template": "minecraft:paper", "rarity": "rare"},
    "ancient_codex_entry": {"template": "minecraft:paper", "rarity": "epic"},
    "unstable_reliquary": {"template": "minecraft:paper", "max_stack_size": 1, "components": {"minecraft:max_damage": 1000}},
    "exploration_warp_scroll": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "uncommon"},
    "nexus_warp_scroll": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "xp_jar": {"template": "minecraft:glass_bottle", "max_stack_size": 1},
    "handy_haversack": {"template": "minecraft:bundle", "max_stack_size": 1},
    "advanced_dominion_wand": {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "uncommon"},
    "wayfinder": {"template": "minecraft:compass", "max_stack_size": 1},
    "imbued_spell_parchment": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "uncommon"},
    "memory_crystal": {"template": "minecraft:amethyst_shard", "max_stack_size": 1, "rarity": "uncommon"},
    "thread_reach": {"template": "minecraft:string", "max_stack_size": 1},
    "glyph_mark": {"template": "minecraft:paper"},
    "glyph_recall": {"template": "minecraft:paper"},
    "glyph_retaliate": {"template": "minecraft:paper"},
    "ritual_chunk_loading": {"template": "minecraft:paper"},
    "ritual_locate_structure": {"template": "minecraft:paper"},
    # 12 charms matching exact upstream max_charges
    "fire_resistance_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 1000}},
    "undying_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "rarity": "rare", "components": {"minecraft:max_damage": 1}},
    "dispel_protection_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 3}},
    "fall_prevention_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 20}},
    "water_breathing_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 1000}},
    "ender_mask_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 100}},
    "void_protection_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "rarity": "rare", "components": {"minecraft:max_damage": 1}},
    "sonic_boom_protection_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "rarity": "rare", "components": {"minecraft:max_damage": 3}},
    "wither_protection_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 10}},
    "golden_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 1000}},
    "night_vision_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 20}},
    "powdered_snow_walk_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 1000}},
}


def clean_generated():
    for sub in ("assets", "data"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)
        p.mkdir(parents=True, exist_ok=True)


def write_horizon_declarations():
    # Blocks
    for bid, spec in BLOCKS.items():
        decl = {"template": spec["template"], "item": True, "properties": spec["properties"]}
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", decl)
        # Ensure 26.4.1 item model definition exists for the block item
        item_model = f"{NS}:item/{bid}"
        cc.write_item_definition(MOD_DIR, NS, bid, item_model)

    # Items
    for iid, spec in ITEMS.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json", spec)
        cc.write_item_definition(MOD_DIR, NS, iid, f"{NS}:item/{iid}")

    # Creative tab
    tab = {
        "title": "itemGroup.ars_additions.general",
        "icon": f"{NS}:ender_source_jar",
        "items": [f"{NS}:{k}" for k in list(BLOCKS.keys()) + list(ITEMS.keys())],
    }
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json", tab)


def fix_warp_nexus_assets():
    # `warp_nexus` uses a GeckoLib renderer upstream so it has no blockstate JSON in the jar.
    bs_path = MOD_DIR / "assets" / NS / "blockstates" / "warp_nexus.json"
    if not bs_path.exists():
        cc.write_json(
            bs_path,
            {"variants": {"": {"model": f"{NS}:block/cracked_polished_sourcestone"}}},
        )
    item_model_path = MOD_DIR / "assets" / NS / "models" / "item" / "warp_nexus.json"
    if item_model_path.exists():
        # Ensure item definition points to existing model
        cc.write_item_definition(MOD_DIR, NS, "warp_nexus", f"{NS}:item/warp_nexus")


def main():
    clean_generated()

    # Extract only ars_additions namespace (no curios, carryon, neoforge, ars_nouveau collisions)
    # Note: skip advancements/worldgen/loot_modifiers that reference absent NeoForge/ars_nouveau APIs if needed,
    # while keeping recipes, loot_table, tags, enchantment, painting_variant, structure, worldgen.
    counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        [NS],
        available_namespaces={NS, "minecraft"},
        convert_loot=True,
        allowed_folders={"recipe", "loot_table", "tags", "enchantment", "painting_variant", "structure", "worldgen", "advancement"},
    )
    # Remove data/c if any was auto-extracted (not declared in horizon-mod.toml namespaces)
    c_dir = MOD_DIR / "data" / "c"
    if c_dir.exists():
        shutil.rmtree(c_dir)

    assets = cc.extract_assets(JAR_PATH, MOD_DIR, [NS])
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    write_horizon_declarations()
    fix_warp_nexus_assets()

    # Report summary
    print(f"[PERMISSIVE] data={counts} assets={assets} blocks={len(BLOCKS)} items={len(ITEMS)}")


if __name__ == "__main__":
    main()
