#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 registry declarations for Ars Elemental.

Asset policy: ARR_USE_JAR
  - NEVER copies upstream textures, models, sounds, or lang files into mod/assets/.
  - Client visual assets are wired externally via [[jar]] in horizon-mod.toml
    (`take = ["assets/ars_elemental"]`).
  - Only clean-room Horizon data declarations (blocks, items, mob_effects,
    damage_types, enchantments) are written into mod/data/ars_elemental/.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data" / "ars_elemental"

# All 31 blocks from ars_elemental-1.21.1-0.7.10.4.jar
# IMPORTANT: "sounds" MUST be a real block ID (never a sound-group name like "metal"/"wood").
BLOCKS: list[tuple[str, str, dict]] = [
    ("advanced_prism", "minecraft:iron_block", {"hardness": 2.0, "light": 4, "sounds": "minecraft:amethyst_block"}),
    ("air_relay", "minecraft:amethyst_block", {"hardness": 1.5, "light": 3, "sounds": "minecraft:amethyst_block"}),
    ("air_turret", "minecraft:stone", {"hardness": 2.5, "sounds": "minecraft:stone"}),
    ("air_upstream", "minecraft:stone", {"hardness": 2.0, "light": 2, "sounds": "minecraft:stone"}),
    ("arc_prism", "minecraft:iron_block", {"hardness": 2.0, "light": 4, "sounds": "minecraft:amethyst_block"}),
    ("earth_relay", "minecraft:amethyst_block", {"hardness": 1.5, "light": 3, "sounds": "minecraft:amethyst_block"}),
    ("earth_turret", "minecraft:stone", {"hardness": 2.5, "sounds": "minecraft:stone"}),
    ("everfull_urn", "minecraft:cauldron", {"hardness": 2.0, "sounds": "minecraft:stone"}),
    ("fire_relay", "minecraft:amethyst_block", {"hardness": 1.5, "light": 5, "sounds": "minecraft:amethyst_block"}),
    ("fire_turret", "minecraft:stone", {"hardness": 2.5, "light": 4, "sounds": "minecraft:stone"}),
    ("flashpine_pod", "minecraft:cocoa", {"hardness": 0.5, "light": 6, "sounds": "minecraft:oak_planks"}),
    ("homing_prism", "minecraft:iron_block", {"hardness": 2.0, "light": 4, "sounds": "minecraft:amethyst_block"}),
    ("magma_upstream", "minecraft:magma_block", {"hardness": 2.0, "light": 6, "sounds": "minecraft:magma_block"}),
    ("manipulation_turret", "minecraft:stone", {"hardness": 2.5, "sounds": "minecraft:stone"}),
    ("mermaid_rock", "minecraft:prismarine", {"hardness": 2.0, "light": 3, "sounds": "minecraft:prismarine"}),
    ("potted_sparkflower", "minecraft:potted_dandelion", {"hardness": 0.0, "light": 5, "sounds": "minecraft:stone"}),
    ("potted_yellow_archwood_sapling", "minecraft:potted_oak_sapling", {"hardness": 0.0, "sounds": "minecraft:stone"}),
    ("source_vines", "minecraft:cave_vines", {"hardness": 0.2, "light": 7, "sounds": "minecraft:vine"}),
    ("source_vines_plant", "minecraft:cave_vines_plant", {"hardness": 0.2, "light": 7, "sounds": "minecraft:vine"}),
    ("sparkflower", "minecraft:dandelion", {"hardness": 0.0, "light": 6, "sounds": "minecraft:grass_block"}),
    ("spell_mirror", "minecraft:glass", {"hardness": 1.5, "light": 2, "sounds": "minecraft:glass"}),
    ("spore_blossom_up", "minecraft:spore_blossom", {"hardness": 0.0, "sounds": "minecraft:moss_block"}),
    ("stripped_yellow_archwood", "minecraft:stripped_oak_wood", {"hardness": 2.0, "sounds": "minecraft:oak_log"}),
    ("stripped_yellow_archwood_log", "minecraft:stripped_oak_log", {"hardness": 2.0, "sounds": "minecraft:oak_log"}),
    ("water_relay", "minecraft:amethyst_block", {"hardness": 1.5, "light": 3, "sounds": "minecraft:amethyst_block"}),
    ("water_turret", "minecraft:stone", {"hardness": 2.5, "sounds": "minecraft:stone"}),
    ("water_upstream", "minecraft:prismarine", {"hardness": 2.0, "light": 2, "sounds": "minecraft:prismarine"}),
    ("yellow_archwood", "minecraft:oak_wood", {"hardness": 2.0, "sounds": "minecraft:oak_log"}),
    ("yellow_archwood_leaves", "minecraft:oak_leaves", {"hardness": 0.2, "sounds": "minecraft:oak_leaves"}),
    ("yellow_archwood_log", "minecraft:oak_log", {"hardness": 2.0, "sounds": "minecraft:oak_log"}),
    ("yellow_archwood_sapling", "minecraft:oak_sapling", {"hardness": 0.0, "sounds": "minecraft:grass_block"}),
]

# Blocks without a standalone block item of the same name
NO_ITEM_BLOCKS = {
    "potted_sparkflower",
    "potted_yellow_archwood_sapling",
    "source_vines_plant",
    "arc_prism",
    "homing_prism",
}

# Non-block items registered by Ars Elemental (mapped to vanilla templates)
ITEMS: list[tuple[str, str]] = [
    # Foci
    ("fire_focus", "minecraft:amethyst_shard"),
    ("water_focus", "minecraft:amethyst_shard"),
    ("air_focus", "minecraft:amethyst_shard"),
    ("earth_focus", "minecraft:amethyst_shard"),
    ("necrotic_focus", "minecraft:amethyst_shard"),
    ("lesser_fire_focus", "minecraft:quartz"),
    ("lesser_water_focus", "minecraft:quartz"),
    ("lesser_air_focus", "minecraft:quartz"),
    ("lesser_earth_focus", "minecraft:quartz"),
    # Bangles
    ("base_bangle", "minecraft:iron_nugget"),
    ("fire_bangle", "minecraft:gold_ingot"),
    ("water_bangle", "minecraft:gold_ingot"),
    ("air_bangle", "minecraft:gold_ingot"),
    ("earth_bangle", "minecraft:gold_ingot"),
    ("summon_bangle", "minecraft:gold_ingot"),
    ("anima_bangle", "minecraft:gold_ingot"),
    # Prism lenses
    ("homing_prism_lens", "minecraft:glass_pane"),
    ("arc_prism_lens", "minecraft:glass_pane"),
    ("acceleration_prism_lens", "minecraft:glass_pane"),
    ("deceleration_prism_lens", "minecraft:glass_pane"),
    ("piercing_prism_lens", "minecraft:glass_pane"),
    ("chaining_prism_lens", "minecraft:glass_pane"),
    ("rainbow_prism_lens", "minecraft:glass_pane"),
    # Misc tools / relics
    ("mark_of_mastery", "minecraft:nether_star"),
    ("spell_horn", "minecraft:goat_horn"),
    ("curio_bag", "minecraft:bundle"),
    ("caster_bag", "minecraft:bundle"),
    ("debug", "minecraft:stick"),
    ("anima_essence", "minecraft:prismarine_crystals"),
    # Familiar charms & shards
    ("siren_shards", "minecraft:prismarine_shard"),
    ("flashjack_shards", "minecraft:prismarine_shard"),
    ("siren_charm", "minecraft:totem_of_undying"),
    ("firenando_charm", "minecraft:totem_of_undying"),
    ("flashjack_charm", "minecraft:totem_of_undying"),
    ("spawn_egg_siren", "minecraft:guardian_spawn_egg"),
    ("spawn_egg_flashjack", "minecraft:parrot_spawn_egg"),
    # Caster tomes
    ("fire_caster_tome", "minecraft:enchanted_book"),
    ("water_caster_tome", "minecraft:enchanted_book"),
    ("air_caster_tome", "minecraft:enchanted_book"),
    ("earth_caster_tome", "minecraft:enchanted_book"),
    ("anima_caster_tome", "minecraft:enchanted_book"),
    ("manipulation_caster_tome", "minecraft:enchanted_book"),
    # Armor threads
    ("thread_shock", "minecraft:string"),
    ("thread_spore", "minecraft:string"),
    ("thread_summon", "minecraft:string"),
    # Ritual tablets
    ("ritual_archwood_forest", "minecraft:clay_ball"),
    ("ritual_archwood_forestation", "minecraft:clay_ball"),
    ("ritual_attraction", "minecraft:clay_ball"),
    ("ritual_detection", "minecraft:clay_ball"),
    ("ritual_pollination", "minecraft:clay_ball"),
    ("ritual_repulsion", "minecraft:clay_ball"),
    ("ritual_squirrels", "minecraft:clay_ball"),
    ("ritual_tesla_coil", "minecraft:clay_ball"),
]

# Elemental armor sets: 4 schools x 3 tiers x 4 slots = 48 items
for school in ("fire", "aqua", "earth", "air"):
    ITEMS.extend([
        (f"{school}_hat", "minecraft:leather_helmet"),
        (f"{school}_robes", "minecraft:leather_chestplate"),
        (f"{school}_pants", "minecraft:leather_leggings"),
        (f"{school}_shoes", "minecraft:leather_boots"),
        (f"{school}_hood", "minecraft:iron_helmet"),
        (f"{school}_tunic", "minecraft:iron_chestplate"),
        (f"{school}_leggings", "minecraft:iron_leggings"),
        (f"{school}_boots", "minecraft:iron_boots"),
        (f"{school}_helmet", "minecraft:diamond_helmet"),
        (f"{school}_chestplate", "minecraft:diamond_chestplate"),
        (f"{school}_leggings_heavy", "minecraft:diamond_leggings"),
        (f"{school}_boots_heavy", "minecraft:diamond_boots"),
    ])

# All 15 mob effects from ModPotions
MOB_EFFECTS: list[dict] = [
    {"id": "hellfire", "category": "neutral", "color": 0xE49B3A},
    {"id": "frozen", "category": "harmful", "color": 0x73D2FF},
    {"id": "watery_grave", "category": "harmful", "color": 0x00B8FF},
    {"id": "mana_shield", "category": "beneficial", "color": 0x00B8FF},
    {"id": "enthralled", "category": "neutral", "color": 0xFF70A6},
    {"id": "life_link", "category": "neutral", "color": 0x52D681},
    {"id": "hymn_of_order", "category": "harmful", "color": 0xD9D9D9},
    {"id": "enderference", "category": "harmful", "color": 0x7B4EBF},
    {"id": "static_charged", "category": "harmful", "color": 0xFFF275},
    {"id": "repel", "category": "neutral", "color": 0xB8F2E6},
    {"id": "venom", "category": "harmful", "color": 0x5B8C2A},
    {"id": "slip_feet", "category": "neutral", "color": 0x90E0EF},
    {
        "id": "mist",
        "category": "neutral",
        "color": 0xCFD8DC,
        "attribute_modifiers": [
            {
                "attribute": "minecraft:follow_range",
                "id": "ars_elemental:mist",
                "amount": -0.75,
                "operation": "add_multiplied_total",
            }
        ],
    },
    {
        "id": "rust",
        "category": "harmful",
        "color": 0xB7410E,
        "attribute_modifiers": [
            {
                "attribute": "minecraft:armor",
                "id": "ars_elemental:rust",
                "amount": -0.15,
                "operation": "add_multiplied_total",
            }
        ],
    },
    {"id": "shock", "category": "harmful", "color": 0xFFE66D},
]

# Custom damage types (matching jar data/ars_elemental/damage_type/*)
DAMAGE_TYPES = ["beheading", "cavitation", "hellfire", "poison", "spark", "water_jet"]


def main() -> None:
    # Enforce ARR_USE_JAR: keep mod/assets empty of upstream files
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        for child in assets_dir.iterdir():
            if child.name == ".gitkeep":
                continue
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    assets_dir.mkdir(parents=True, exist_ok=True)

    # Clean & regenerate mod/data/ars_elemental cleanly
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    DATA_DIR.mkdir(parents=True, exist_ok=True)

    for block_id, template, props in BLOCKS:
        decl = {
            "template": template,
            "properties": props,
            "item": block_id not in NO_ITEM_BLOCKS,
        }
        cc.write_json(DATA_DIR / "horizon" / "block" / f"{block_id}.json", decl)

    for item_id, template in ITEMS:
        cc.write_json(DATA_DIR / "horizon" / "item" / f"{item_id}.json", {"template": template})

    for eff in MOB_EFFECTS:
        decl: dict = {"category": eff["category"], "color": eff["color"]}
        if "attribute_modifiers" in eff:
            decl["attribute_modifiers"] = eff["attribute_modifiers"]
        cc.write_json(DATA_DIR / "horizon" / "mob_effect" / f"{eff['id']}.json", decl)

    for dt in DAMAGE_TYPES:
        msg_id = "cut" if dt == "beheading" else dt
        cc.write_json(
            DATA_DIR / "damage_type" / f"{dt}.json",
            {
                "exhaustion": 0.1,
                "message_id": msg_id,
                "scaling": "when_caused_by_living_non_player",
            },
        )

    # Creative tab declaring core Ars Elemental items
    cc.write_json(
        DATA_DIR / "horizon" / "creative_tab" / "general.json",
        {
            "title": "Ars Elemental",
            "icon": "ars_elemental:fire_focus",
            "items": [
                "ars_elemental:fire_focus",
                "ars_elemental:water_focus",
                "ars_elemental:air_focus",
                "ars_elemental:earth_focus",
                "ars_elemental:necrotic_focus",
                "ars_elemental:fire_bangle",
                "ars_elemental:water_bangle",
                "ars_elemental:air_bangle",
                "ars_elemental:earth_bangle",
                "ars_elemental:summon_bangle",
                "ars_elemental:anima_bangle",
                "ars_elemental:everfull_urn",
                "ars_elemental:advanced_prism",
                "ars_elemental:mark_of_mastery",
            ],
        },
    )

    print(
        f"[ARR_USE_JAR] Generated clean-room Horizon declarations: "
        f"blocks={len(BLOCKS)} items={len(ITEMS)} mob_effects={len(MOB_EFFECTS)} "
        f"damage_types={len(DAMAGE_TYPES)} (mod/assets kept clean)"
    )


if __name__ == "__main__":
    main()
