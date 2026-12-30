#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content & wire client-only [[jar]] for Mahou Tsukai.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar --take assets/mahoutsukai`
  (client-only passive asset layer; servers and headless runs never fetch or open it).
- Generates clean-room Horizon 26.4.1 data definitions (blocks, items, mob effects, entity types,
  creative tab, crafting recipes, block loot tables, vanilla item tags) and minimal item model
  definition pointers in `assets/mahoutsukai/items/*.json`.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mahoutsukai-1.21.1-v1.36.29.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "mahoutsukai"

# Clean-room catalog of Mahou Tsukai blocks (61 blocks matching NeoForge registry IDs).
# Sounds MUST be real vanilla block IDs (never sound-group names like "metal"/"wood"/"wool"/"grass").
MAHOUJIN_BLOCKS = [
    "mahoujin",
    "mahoujin_alarm_barrier",
    "mahoujin_alchemical_exchange",
    "mahoujin_ascension",
    "mahoujin_black_flame",
    "mahoujin_borrowed_authority",
    "mahoujin_butterfly_effect",
    "mahoujin_catalyst_exchange",
    "mahoujin_chronal_exchange",
    "mahoujin_contract",
    "mahoujin_cup_of_heaven",
    "mahoujin_damage_exchange",
    "mahoujin_damage_replication",
    "mahoujin_death_collection",
    "mahoujin_displacement_barrier",
    "mahoujin_drain_life_barrier",
    "mahoujin_durability_exchange",
    "mahoujin_equivalent_displacement",
    "mahoujin_fallen_down",
    "mahoujin_familiars_garden",
    "mahoujin_fay_sight",
    "mahoujin_gandr",
    "mahoujin_geas",
    "mahoujin_gravity_barrier",
    "mahoujin_immunity_exchange",
    "mahoujin_insight",
    "mahoujin_mental_displacement",
    "mahoujin_mystic_eyes",
    "mahoujin_mystic_staff",
    "mahoujin_ordered_displacement",
    "mahoujin_possess_entity",
    "mahoujin_power_consolidation",
    "mahoujin_prediction",
    "mahoujin_presence_concealment",
    "mahoujin_probability_alter",
    "mahoujin_projectile_displacement",
    "mahoujin_projection",
    "mahoujin_protective_displacement",
    "mahoujin_proximity_projection",
    "mahoujin_raise_enclosure",
    "mahoujin_reality_marble",
    "mahoujin_recall_familiar",
    "mahoujin_retribution",
    "mahoujin_reversion_eyes",
    "mahoujin_rho_aias",
    "mahoujin_scrying",
    "mahoujin_selective_displacement",
    "mahoujin_spatial_disorientation",
    "mahoujin_strengthening",
    "mahoujin_summon_familiar",
    "mahoujin_swap_familiar",
    "mahoujin_tangible_barrier",
    "mahoujin_treasury_projection",
    "mahoujin_weapon_shooter",
]

DEVICE_BLOCKS = {
    "mana_circuit": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 6.0,
            "light": 4,
            "sounds": "minecraft:amethyst_block",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "mana_circuit_magitech": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 6.0,
            "light": 6,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        },
    },
    "fog_projector": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 6.0,
            "light": 3,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "mahoujin_projector": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 6.0,
            "light": 5,
            "sounds": "minecraft:amethyst_block",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "spell_cloth": {
        "template": "minecraft:white_carpet",
        "item": True,
        "properties": {
            "hardness": 0.2,
            "explosion_resistance": 0.2,
            "sounds": "minecraft:white_wool",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "black_fire": {
        "template": "minecraft:poppy",
        "item": False,
        "properties": {
            "hardness": 0.0,
            "explosion_resistance": 0.0,
            "light": 10,
            "sounds": "minecraft:white_wool",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "invisible_barrier_block": {
        "template": "minecraft:barrier",
        "item": False,
        "properties": {
            "hardness": 50.0,
            "explosion_resistance": 1200.0,
            "sounds": "minecraft:glass",
            "requires_tool": False,
            "occludes": False,
        },
    },
}

# Clean-room catalog of Mahou Tsukai items (82 standalone items matching NeoForge registry IDs).
SCROLL_ITEMS = [
    "scroll_ascension",
    "scroll_black_flame",
    "scroll_borrowed_authority",
    "scroll_boundary_alarm",
    "scroll_boundary_displacement",
    "scroll_boundary_drain_life",
    "scroll_boundary_gravity",
    "scroll_boundary_raise_enclosure",
    "scroll_boundary_tangible",
    "scroll_butterfly_effect",
    "scroll_cup_of_heaven",
    "scroll_damage_exchange",
    "scroll_damage_replication",
    "scroll_death_collection",
    "scroll_fallen_down",
    "scroll_familiars_garden",
    "scroll_fay_sight",
    "scroll_gandr",
    "scroll_geas",
    "scroll_immunity_exchange",
    "scroll_insight",
    "scroll_mental_displacement",
    "scroll_mystic_eyes",
    "scroll_mystic_staff",
    "scroll_possess_entity",
    "scroll_prediction",
    "scroll_presence_concealment",
    "scroll_probability_alter",
    "scroll_projectile_displacement",
    "scroll_projection",
    "scroll_protective_displacement",
    "scroll_proximity_projection",
    "scroll_reality_marble",
    "scroll_recall_familiar",
    "scroll_retribution",
    "scroll_reversion_eyes",
    "scroll_rho_aias",
    "scroll_selective_displacement",
    "scroll_spatial_disorientation",
    "scroll_strengthening",
    "scroll_summon_familiar",
    "scroll_swap_familiar",
    "scroll_treasury_projection",
    "scroll_weapon_shooter",
]

POWDER_ITEMS = [
    "powdered_diamond",
    "powdered_emerald",
    "powdered_ender",
    "powdered_eye",
    "powdered_gold",
    "powdered_iron",
    "powdered_quartz",
]

SWORD_ITEMS = {
    "caliburn": "minecraft:diamond_sword",
    "morgan": "minecraft:netherite_sword",
    "clarent": "minecraft:iron_sword",
    "replica": "minecraft:diamond_sword",
    "rule_breaker": "minecraft:golden_sword",
    "rhongomyniad": "minecraft:diamond_sword",
    "theripper": "minecraft:iron_sword",
    "dagger": "minecraft:iron_sword",
}

SPECIAL_ITEMS = {
    "attuned_diamond": "minecraft:diamond_block",
    "attuned_emerald": "minecraft:emerald_block",
    "attuner": "minecraft:iron_ingot",
    "black_fire": "minecraft:blaze_powder",
    "fae_essence": "minecraft:glowstone_dust",
    "faecake": "minecraft:cake",
    "funbook": "minecraft:book",
    "guidebook": "minecraft:book",
    "hammer": "minecraft:iron_pickaxe",
    "kodoku": "minecraft:spider_eye",
    "mortar": "minecraft:bowl",
    "mortar_and_pestle": "minecraft:bowl",
    "murky_bucket": "minecraft:water_bucket",
    "mystic_code": "minecraft:leather_horse_armor",
    "mystic_code_first_sorcery": "minecraft:diamond_horse_armor",
    "mystic_staff": "minecraft:blaze_rod",
    "nobu": "minecraft:crossbow",
    "pestle": "minecraft:bone",
    "proximity_projection_keys": "minecraft:trial_key",
    "spatial_disorientation_staff": "minecraft:breeze_rod",
    "staff_emrys": "minecraft:blaze_rod",
    "treasury_projection_gauntlet": "minecraft:golden_apple",
    "weapon_projectile_bow": "minecraft:bow",
    "william": "minecraft:writable_book",
}

# 33 mob effects matching ModEffects registry IDs: (category, rgb_color)
MOB_EFFECTS = {
    "abyss": ("harmful", 0x101018),
    "acting": ("beneficial", 0xAA66FF),
    "authority_jump": ("beneficial", 0xFFD966),
    "ba_cooldown": ("neutral", 0x8888AA),
    "binding_eyes": ("beneficial", 0x33CCCC),
    "black_burning": ("harmful", 0x1A0A22),
    "black_flame_eyes": ("beneficial", 0x3B1053),
    "bleeding": ("harmful", 0xA80018),
    "borrowed_authority": ("beneficial", 0xFFCC33),
    "bound": ("harmful", 0x555566),
    "clairvoyance_eyes": ("beneficial", 0x66EEFF),
    "cm_cooldown": ("neutral", 0x777799),
    "confusion": ("harmful", 0x8855AA),
    "death_collection_eyes": ("beneficial", 0x990033),
    "fay_sight_eyes": ("beneficial", 0x66FF99),
    "fear": ("harmful", 0x443355),
    "foresight": ("beneficial", 0xCCCCFF),
    "immunity_exchange": ("neutral", 0x88CCFF),
    "insight_eyes": ("beneficial", 0x99FFFF),
    "interesting_block": ("neutral", 0xFFEE88),
    "misfortune": ("harmful", 0x333333),
    "peaceful_garden": ("beneficial", 0x88FFAA),
    "probability_alter": ("beneficial", 0xFFAAFF),
    "rage": ("beneficial", 0xDD2222),
    "reversion_eyes": ("beneficial", 0xFF99CC),
    "reverted": ("harmful", 0xAA6688),
    "ripper_cooldown": ("neutral", 0x662222),
    "ripper_invis": ("beneficial", 0x333344),
    "ripper_invis_cooldown": ("neutral", 0x555566),
    "selective_displacement": ("beneficial", 0x44AAFF),
    "selective_displacement_cooldown": ("neutral", 0x336688),
    "wall_stick": ("beneficial", 0xCC9933),
    "wounded": ("harmful", 0x990000),
}

# 4 entity types matching ModEntities registry IDs
ENTITY_TYPES = {
    "butterfly": {
        "template": "minecraft:parrot",
        "attributes": {"minecraft:max_health": 6.0, "minecraft:movement_speed": 0.3},
    },
    "fae_entity": {
        "template": "minecraft:vex",
        "attributes": {"minecraft:max_health": 10.0, "minecraft:movement_speed": 0.35},
    },
    "familiar_entity": {
        "template": "minecraft:wolf",
        "attributes": {
            "minecraft:max_health": 20.0,
            "minecraft:attack_damage": 4.0,
            "minecraft:movement_speed": 0.32,
        },
    },
    "kodoku_entity": {
        "template": "minecraft:silverfish",
        "attributes": {"minecraft:max_health": 8.0, "minecraft:movement_speed": 0.25},
    },
}

# Clean-room crafting recipes in Horizon 26.4.1 format (plain string ingredients)
SHAPED_RECIPES = {
    "attuner": (["CBC", "B B", "CBC"], {"B": "minecraft:gold_ingot", "C": "minecraft:lapis_lazuli"}, "mahoutsukai:attuner", 1),
    "dagger": ([" DC", "ABD", "BA "], {"A": "minecraft:purple_dye", "B": "minecraft:iron_ingot", "C": "minecraft:stick", "D": "minecraft:gold_ingot"}, "mahoutsukai:dagger", 1),
    "fog_projector": (["FFF", "HGH", "FFF"], {"F": "mahoutsukai:powdered_eye", "G": "mahoutsukai:spell_cloth", "H": "minecraft:redstone"}, "mahoutsukai:fog_projector", 1),
    "guidebook": (["DCC", "DBC", "DDD"], {"B": "minecraft:leather", "C": "minecraft:paper", "D": "minecraft:red_dye"}, "mahoutsukai:guidebook", 1),
    "hammer": (["AB ", "BC ", "  C"], {"A": "minecraft:string", "B": "minecraft:cobblestone", "C": "minecraft:stick"}, "mahoutsukai:hammer", 1),
    "mahoujin_projector": (["FFF", "HGH", "FFF"], {"F": "mahoutsukai:powdered_gold", "G": "mahoutsukai:spell_cloth", "H": "minecraft:redstone"}, "mahoutsukai:mahoujin_projector", 1),
    "mana_circuit": (["DDD", "DBD", "DDD"], {"B": "mahoutsukai:powdered_emerald", "D": "mahoutsukai:fae_essence"}, "mahoutsukai:mana_circuit", 1),
    "mana_circuit_magitech": (["DAD", "DBD", "DAD"], {"A": "mahoutsukai:powdered_emerald", "B": "mahoutsukai:powdered_emerald", "D": "minecraft:iron_ingot"}, "mahoutsukai:mana_circuit_magitech", 1),
    "mortar": (["A A", " B "], {"A": "minecraft:brick", "B": "minecraft:diamond_block"}, "mahoutsukai:mortar", 1),
    "mystic_code": (["DAD", "DBD", "DCD"], {"A": "mahoutsukai:powdered_gold", "B": "mahoutsukai:powdered_gold", "C": "mahoutsukai:powdered_gold", "D": "mahoutsukai:spell_cloth"}, "mahoutsukai:mystic_code", 1),
    "mystic_code_first_sorcery": (["DAD", "DBD", "DCD"], {"A": "mahoutsukai:fae_essence", "B": "mahoutsukai:powdered_diamond", "C": "mahoutsukai:fae_essence", "D": "mahoutsukai:spell_cloth"}, "mahoutsukai:mystic_code_first_sorcery", 1),
    "pestle": (["  B", "AB ", "AA "], {"A": "minecraft:diamond_block", "B": "minecraft:stick"}, "mahoutsukai:pestle", 1),
}

SHAPELESS_RECIPES = {
    "attuned_diamond": (["mahoutsukai:attuner", "minecraft:diamond_block"], "mahoutsukai:attuned_diamond", 1),
    "attuned_emerald": (["mahoutsukai:attuner", "minecraft:emerald_block"], "mahoutsukai:attuned_emerald", 1),
    "faecake": (["minecraft:sugar", "minecraft:wheat", "mahoutsukai:fae_essence", "minecraft:egg"], "mahoutsukai:faecake", 1),
    "kodoku": (["minecraft:dirt", "minecraft:carrot", "minecraft:potato", "minecraft:poisonous_potato", "minecraft:rotten_flesh", "minecraft:nether_wart"], "mahoutsukai:kodoku", 1),
    "mortar_and_pestle": (["mahoutsukai:mortar", "mahoutsukai:pestle"], "mahoutsukai:mortar_and_pestle", 1),
    "spell_cloth": (["minecraft:white_wool", "mahoutsukai:dagger"], "mahoutsukai:spell_cloth", 4),
    "powdered_diamond": (["minecraft:diamond_block", "mahoutsukai:hammer"], "mahoutsukai:powdered_diamond", 1),
    "powdered_diamond_2": (["minecraft:diamond_block", "mahoutsukai:mortar_and_pestle"], "mahoutsukai:powdered_diamond", 2),
    "powdered_emerald": (["minecraft:emerald_block", "mahoutsukai:hammer"], "mahoutsukai:powdered_emerald", 1),
    "powdered_emerald_2": (["minecraft:emerald_block", "mahoutsukai:mortar_and_pestle"], "mahoutsukai:powdered_emerald", 2),
    "powdered_ender": (["minecraft:ender_pearl", "mahoutsukai:hammer"], "mahoutsukai:powdered_ender", 1),
    "powdered_ender_2": (["minecraft:ender_pearl", "mahoutsukai:mortar_and_pestle"], "mahoutsukai:powdered_ender", 2),
    "powdered_eye": (["minecraft:ender_eye", "mahoutsukai:hammer"], "mahoutsukai:powdered_eye", 1),
    "powdered_eye_2": (["minecraft:ender_eye", "mahoutsukai:mortar_and_pestle"], "mahoutsukai:powdered_eye", 2),
    "powdered_gold": (["minecraft:gold_ingot", "mahoutsukai:hammer"], "mahoutsukai:powdered_gold", 1),
    "powdered_gold_2": (["minecraft:gold_ingot", "mahoutsukai:mortar_and_pestle"], "mahoutsukai:powdered_gold", 2),
    "powdered_iron": (["minecraft:iron_ingot", "mahoutsukai:hammer"], "mahoutsukai:powdered_iron", 1),
    "powdered_iron_2": (["minecraft:iron_ingot", "mahoutsukai:mortar_and_pestle"], "mahoutsukai:powdered_iron", 2),
    "powdered_quartz": (["minecraft:quartz", "mahoutsukai:hammer"], "mahoutsukai:powdered_quartz", 1),
    "powdered_quartz_2": (["minecraft:quartz", "mahoutsukai:mortar_and_pestle"], "mahoutsukai:powdered_quartz", 2),
}

SELF_DROP_BLOCKS = [
    "fog_projector",
    "mahoujin_projector",
    "mana_circuit",
    "mana_circuit_magitech",
    "spell_cloth",
]


def clean_generated_dirs() -> None:
    for sub in ("data", "assets"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


# Clean-room item model pointer overrides in assets/mahoutsukai/items/<id>.json.
# Avoids broken/missing texture refs (rhongomyniad -> lance_wood), NeoForge custom loaders
# (murky_bucket -> neoforge:fluid_container), and empty builtin/entity item wrappers.
ITEM_MODEL_OVERRIDES = {
    "rhongomyniad": "mahoutsukai:item/rhongomyniad_model",
    "murky_bucket": "minecraft:item/water_bucket",
    "caliburn": "mahoutsukai:item/caliburn_model",
    "clarent": "mahoutsukai:item/clarent_model",
    "morgan": "mahoutsukai:item/morgan_model",
    "replica": "mahoutsukai:item/replica_model",
    "rule_breaker": "mahoutsukai:item/rule_breaker_model",
    "mystic_staff": "mahoutsukai:item/mystic_staff_model",
    "spatial_disorientation_staff": "mahoutsukai:item/spatial_disorientation_staff_model",
    "staff_emrys": "mahoutsukai:item/staff_emrys_model",
    "proximity_projection_keys": "mahoutsukai:item/proximity_projection_key",
    "weapon_projectile_bow": "mahoutsukai:item/weapon_projectile_bow_standby",
    "nobu": "minecraft:item/crossbow",
    "william": "minecraft:item/writable_book",
    "fog_projector": "minecraft:block/iron_block",
    "mahoujin": "mahoutsukai:block/mahoujin",
    "mahoujin_projector": "minecraft:block/iron_block",
    "mana_circuit": "minecraft:block/iron_block",
    "mana_circuit_magitech": "mahoutsukai:block/mana_circuit_magitech",
}


def write_item_pointer(item_id: str, model_id: str | None = None) -> None:
    # Minimal Horizon 26.4.1 item model pointer (contains zero upstream asset bytes).
    target = model_id or ITEM_MODEL_OVERRIDES.get(item_id, f"{NS}:item/{item_id}")
    cc.write_item_definition(MOD_DIR, NS, item_id, target)


def write_blockstate_overrides() -> None:
    # Clean-room blockstate override for black_fire: matches minecraft:poppy {} schema so it
    # never turns into orange vanilla minecraft:fire, while rendering the animated black flames.
    cc.write_json(
        MOD_DIR / "assets" / NS / "blockstates" / "black_fire.json",
        {
            "variants": {
                "": [
                    {"model": "mahoutsukai:block/black_fire_floor0"},
                    {"model": "mahoutsukai:block/black_fire_floor1"},
                ]
            }
        },
    )

    # Clean-room blockstate override for mana_circuit_magitech: matches minecraft:iron_block {} schema.
    cc.write_json(
        MOD_DIR / "assets" / NS / "blockstates" / "mana_circuit_magitech.json",
        {"variants": {"": {"model": "mahoutsukai:block/mana_circuit_magitech"}}},
    )


def main() -> None:
    clean_generated_dirs()

    # 1. Wire client-only [[jar]] asset layer via cargo-horizon-mod use-jar (ARR_USE_JAR).
    if JAR_PATH.exists():
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/mahoutsukai"])
        print(f"[ARR_USE_JAR] Staged client-only [[jar]] layer for assets/mahoutsukai from {JAR_PATH.name}")
    else:
        print(f"[WARN] Source jar missing at {JAR_PATH}; skipping use-jar staging")

    # 2. Declare blocks (61 blocks total).
    block_ids: list[str] = []
    for name, spec in DEVICE_BLOCKS.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{name}.json", spec)
        block_ids.append(name)
        if spec.get("item", True):
            write_item_pointer(name)

    for name in MAHOUJIN_BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{name}.json",
            {
                "template": "minecraft:white_carpet",
                "item": name == "mahoujin",
                "properties": {
                    "hardness": 0.1,
                    "explosion_resistance": 0.1,
                    "light": 4,
                    "sounds": "minecraft:white_wool",
                    "requires_tool": False,
                    "occludes": False,
                },
            },
        )
        block_ids.append(name)
        if name == "mahoujin":
            write_item_pointer(name)

    write_blockstate_overrides()

    # 3. Declare standalone items (82 items total).
    item_ids: list[str] = []
    for name in SCROLL_ITEMS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{name}.json",
            {"template": "minecraft:paper"},
        )
        write_item_pointer(name)
        item_ids.append(name)

    for name in POWDER_ITEMS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{name}.json",
            {"template": "minecraft:glowstone_dust"},
        )
        write_item_pointer(name)
        item_ids.append(name)

    for name, template in SWORD_ITEMS.items():
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{name}.json",
            {"template": template},
        )
        write_item_pointer(name)
        item_ids.append(name)

    for name, template in SPECIAL_ITEMS.items():
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{name}.json",
            {"template": template},
        )
        write_item_pointer(name)
        item_ids.append(name)

    # 4. Declare mob effects (33 effects).
    for name, (category, color) in MOB_EFFECTS.items():
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "mob_effect" / f"{name}.json",
            {"category": category, "color": color},
        )

    # 5. Declare entity types (4 entities).
    for name, spec in ENTITY_TYPES.items():
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "entity_type" / f"{name}.json",
            spec,
        )

    # 6. Creative tab.
    tab_items = [
        f"{NS}:{i}"
        for i in [
            "guidebook",
            "funbook",
            "hammer",
            "mortar",
            "pestle",
            "mortar_and_pestle",
            "spell_cloth",
            "attuner",
            "attuned_diamond",
            "attuned_emerald",
            "mana_circuit",
            "mana_circuit_magitech",
            "mahoujin_projector",
            "fog_projector",
            "mahoujin",
            "black_fire",
            "fae_essence",
            "faecake",
            "kodoku",
            "murky_bucket",
            "mystic_code",
            "mystic_code_first_sorcery",
            "william",
            *POWDER_ITEMS,
            *sorted(SWORD_ITEMS.keys()),
            "mystic_staff",
            "staff_emrys",
            "spatial_disorientation_staff",
            "treasury_projection_gauntlet",
            "proximity_projection_keys",
            "weapon_projectile_bow",
            "nobu",
            *SCROLL_ITEMS,
        ]
    ]
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": "itemGroup.mahoutsukai",
            "icon": f"{NS}:mana_circuit_magitech",
            "items": tab_items,
        },
    )

    # 7. Clean-room recipes (32 crafting recipes).
    for name, (pattern, key, result_id, count) in SHAPED_RECIPES.items():
        res = {"id": result_id} if count == 1 else {"id": result_id, "count": count}
        cc.write_json(
            MOD_DIR / "data" / NS / "recipe" / f"{name}.json",
            {"type": "minecraft:crafting_shaped", "pattern": pattern, "key": key, "result": res},
        )
    for name, (ingredients, result_id, count) in SHAPELESS_RECIPES.items():
        res = {"id": result_id} if count == 1 else {"id": result_id, "count": count}
        cc.write_json(
            MOD_DIR / "data" / NS / "recipe" / f"{name}.json",
            {"type": "minecraft:crafting_shapeless", "ingredients": ingredients, "result": res},
        )

    # 8. Clean-room block & entity loot tables (MC 26.4.1 schema: singular "condition",
    # integer "rolls", no "bonus_rolls", entry "modifier" instead of "functions").
    for name in SELF_DROP_BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{name}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{name}"}],
                    }
                ],
            },
        )
    cc.write_json(
        MOD_DIR / "data" / NS / "loot_table" / "entities" / "fae_entity.json",
        {
            "type": "minecraft:entity",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": f"{NS}:fae_essence",
                            "modifier": [
                                {
                                    "type": "minecraft:set_count",
                                    "count": {"type": "minecraft:uniform", "min": 1, "max": 2},
                                },
                                {
                                    "type": "minecraft:enchanted_count_increase",
                                    "enchantment": "minecraft:looting",
                                    "count": {"type": "minecraft:uniform", "min": 0.0, "max": 1.0},
                                },
                            ],
                        }
                    ],
                }
            ],
        },
    )

    # 9. Vanilla item tags.
    swords = [f"{NS}:{s}" for s in sorted(SWORD_ITEMS.keys())]
    tags = {
        "data/minecraft/tags/item/swords.json": swords,
        "data/minecraft/tags/item/enchantable/sword.json": swords,
        "data/minecraft/tags/item/enchantable/weapon.json": swords,
        "data/minecraft/tags/item/enchantable/durability.json": [
            *swords,
            f"{NS}:weapon_projectile_bow",
            f"{NS}:mystic_staff",
            f"{NS}:staff_emrys",
            f"{NS}:spatial_disorientation_staff",
            f"{NS}:hammer",
            f"{NS}:mortar_and_pestle",
        ],
        "data/minecraft/tags/item/enchantable/bow.json": [f"{NS}:weapon_projectile_bow"],
        "data/minecraft/tags/item/bookshelf_books.json": [f"{NS}:guidebook", f"{NS}:funbook", f"{NS}:william"],
        "data/minecraft/tags/item/lectern_books.json": [f"{NS}:guidebook", f"{NS}:funbook", f"{NS}:william"],
    }
    for rel, values in tags.items():
        cc.write_json(MOD_DIR / rel, {"replace": False, "values": values})

    print(
        f"[OK] Generated blocks={len(block_ids)} items={len(item_ids)} "
        f"effects={len(MOB_EFFECTS)} entities={len(ENTITY_TYPES)} "
        f"recipes={len(SHAPED_RECIPES) + len(SHAPELESS_RECIPES)} "
        f"loot_tables={len(SELF_DROP_BLOCKS) + 1} tags={len(tags)}"
    )


if __name__ == "__main__":
    main()
