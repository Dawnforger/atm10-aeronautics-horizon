#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations for Reliquary Reincarnations.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Emits 100% clean-room `data/reliquary/horizon/{block,item}/*.json` declarations.
- Emits clean-room `assets/reliquary/items/*.json` 26.4.1 item model definition pointers.
- Wires the player's local Reliquary jar as a client-only `[[jar]]` layer via `use-jar`
  (`assets/reliquary`, `assets/minecraft/atlases`) so headless runs never require the jar.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/reliquary-1.21.1-2.0.81.1579.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "reliquary"

DYE_COLORS = [
    "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
]

# All 39 blocks in Reliquary Reincarnations 2.0.81.
# NOTE: `sounds` MUST be a real vanilla block ID (never a sound-group name).
BLOCKS: dict[str, dict] = {
    "alkahestry_altar": {
        "template": "minecraft:obsidian",
        "item": True,
        "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "occludes": False},
    },
    "apothecary_cauldron": {
        "template": "minecraft:cauldron",
        "item": True,
        "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "occludes": False},
    },
    "apothecary_mortar": {
        "template": "minecraft:stone",
        "item": True,
        "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "occludes": False},
    },
    "fertile_lily_pad": {
        "template": "minecraft:lily_pad",
        "item": True,
        "properties": {"hardness": 0.0, "explosion_resistance": 0.0, "sounds": "minecraft:grass_block", "occludes": False},
    },
    "interdiction_torch": {
        "template": "minecraft:torch",
        "item": True,
        "properties": {"hardness": 0.0, "explosion_resistance": 0.0, "sounds": "minecraft:oak_planks", "light": 14, "occludes": False},
    },
    "wall_interdiction_torch": {
        "template": "minecraft:wall_torch",
        "item": False,
        "properties": {"hardness": 0.0, "explosion_resistance": 0.0, "sounds": "minecraft:oak_planks", "light": 14, "occludes": False},
    },
    "wraith_node": {
        "template": "minecraft:glass",
        "item": True,
        "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:glass", "light": 7, "occludes": False},
    },
}

for color in DYE_COLORS:
    BLOCKS[f"{color}_pedestal"] = {
        "template": "minecraft:stone",
        "item": True,
        "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "occludes": False},
    }
    BLOCKS[f"{color}_passive_pedestal"] = {
        "template": "minecraft:stone",
        "item": True,
        "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "occludes": False},
    }

# Non-block items in Reliquary Reincarnations 2.0.81 (84 items).
# Templates choose appropriate vanilla behaviour classes.
ITEMS: dict[str, dict] = {
    # Relics & tools (unstackable)
    "alkahestry_tome": {"template": "minecraft:book", "max_stack_size": 1, "rarity": "epic"},
    "angelic_feather": {"template": "minecraft:feather", "max_stack_size": 1, "rarity": "rare"},
    "destruction_catalyst": {"template": "minecraft:flint", "max_stack_size": 1, "rarity": "rare"},
    "emperor_chalice": {"template": "minecraft:bucket", "max_stack_size": 1, "rarity": "epic"},
    "ender_staff": {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "epic"},
    "fortune_coin": {"template": "minecraft:gold_nugget", "max_stack_size": 1, "rarity": "rare"},
    "glacial_staff": {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "epic"},
    "handgun": {"template": "minecraft:crossbow", "max_stack_size": 1, "rarity": "rare"},
    "harvest_rod": {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "rare"},
    "hero_medallion": {"template": "minecraft:emerald", "max_stack_size": 1, "rarity": "epic"},
    "ice_magus_rod": {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "rare"},
    "infernal_chalice": {"template": "minecraft:bucket", "max_stack_size": 1, "rarity": "epic"},
    "infernal_claws": {"template": "minecraft:blaze_powder", "max_stack_size": 1, "rarity": "rare"},
    "infernal_tear": {"template": "minecraft:ghast_tear", "max_stack_size": 1, "rarity": "epic"},
    "kraken_shell": {"template": "minecraft:nautilus_shell", "max_stack_size": 1, "rarity": "rare"},
    "lantern_of_paranoia": {"template": "minecraft:lantern", "max_stack_size": 1, "rarity": "rare"},
    "magicbane": {"template": "minecraft:golden_sword", "max_stack_size": 1, "rarity": "epic"},
    "mercy_cross": {"template": "minecraft:iron_sword", "max_stack_size": 1, "rarity": "epic"},
    "midas_touchstone": {"template": "minecraft:gold_ingot", "max_stack_size": 1, "rarity": "rare"},
    "mob_charm": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "uncommon"},
    "mob_charm_belt": {"template": "minecraft:leather", "max_stack_size": 1, "rarity": "rare"},
    "phoenix_down": {"template": "minecraft:feather", "max_stack_size": 1, "rarity": "epic"},
    "pyromancer_staff": {"template": "minecraft:blaze_rod", "max_stack_size": 1, "rarity": "epic"},
    "rending_gale": {"template": "minecraft:feather", "max_stack_size": 1, "rarity": "epic"},
    "rod_of_lyssa": {"template": "minecraft:fishing_rod", "max_stack_size": 1, "rarity": "rare"},
    "salamander_eye": {"template": "minecraft:ender_eye", "max_stack_size": 1, "rarity": "rare"},
    "serpent_staff": {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "rare"},
    "shears_of_winter": {"template": "minecraft:shears", "max_stack_size": 1, "rarity": "rare"},
    "sojourner_staff": {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "rare"},
    "twilight_cloak": {"template": "minecraft:leather", "max_stack_size": 1, "rarity": "rare"},
    "void_tear": {"template": "minecraft:ghast_tear", "max_stack_size": 1, "rarity": "epic"},
    "witch_hat": {"template": "minecraft:leather_helmet", "max_stack_size": 1, "rarity": "rare"},
    "witherless_rose": {"template": "minecraft:wither_rose", "max_stack_size": 1, "rarity": "epic"},
    # Consumables & throwables
    "angelheart_vial": {"template": "minecraft:glass_bottle", "max_stack_size": 16, "rarity": "uncommon"},
    "aphrodite_potion": {"template": "minecraft:splash_potion", "max_stack_size": 16},
    "fertile_potion": {"template": "minecraft:splash_potion", "max_stack_size": 16},
    "glowing_bread": {"template": "minecraft:golden_carrot", "max_stack_size": 64},
    "glowing_water": {"template": "minecraft:splash_potion", "max_stack_size": 16},
    "holy_hand_grenade": {"template": "minecraft:snowball", "max_stack_size": 16, "rarity": "rare"},
    # Handgun assemblies
    "barrel_assembly": {"template": "minecraft:iron_ingot", "max_stack_size": 1},
    "grip_assembly": {"template": "minecraft:iron_ingot", "max_stack_size": 1},
    "hammer_assembly": {"template": "minecraft:iron_ingot", "max_stack_size": 1},
    # Crafting components & mob drops
    "bat_wing": {"template": "minecraft:leather"},
    "catalyzing_gland": {"template": "minecraft:gunpowder"},
    "chelicerae": {"template": "minecraft:spider_eye"},
    "crimson_cloth": {"template": "minecraft:red_wool"},
    "empty_potion_vial": {"template": "minecraft:glass_bottle"},
    "eye_of_the_storm": {"template": "minecraft:ender_pearl"},
    "fertile_essence": {"template": "minecraft:bone_meal"},
    "frozen_core": {"template": "minecraft:snowball"},
    "guardian_spike": {"template": "minecraft:prismarine_shard"},
    "infernal_claw": {"template": "minecraft:blaze_powder"},
    "kraken_shell_fragment": {"template": "minecraft:ink_sac"},
    "mob_charm_fragment": {"template": "minecraft:paper"},
    "molten_core": {"template": "minecraft:magma_cream"},
    "nebulous_heart": {"template": "minecraft:ender_pearl"},
    "potion_essence": {"template": "minecraft:sugar"},
    "rib_bone": {"template": "minecraft:bone"},
    "slime_pearl": {"template": "minecraft:slime_ball"},
    "squid_beak": {"template": "minecraft:ink_sac"},
    "withered_rib": {"template": "minecraft:bone"},
    "zombie_heart": {"template": "minecraft:rotten_flesh"},
}

BULLET_KINDS = [
    "empty", "neutral", "sand", "storm", "blaze", "ender",
    "concussive", "buster", "seeker", "exorcism", "potion",
]
for kind in BULLET_KINDS:
    ITEMS[f"{kind}_bullet"] = {"template": "minecraft:iron_nugget", "max_stack_size": 64}
    ITEMS[f"{kind}_magazine"] = {"template": "minecraft:iron_nugget", "max_stack_size": 16}


# Clean-room blockstate overrides for blocks whose upstream jar blockstate is
# stored in a subdirectory (pedestals/) or uses properties absent from the
# property-less vanilla Horizon template (`minecraft:stone`, `minecraft:obsidian`,
# `minecraft:cauldron`). Models themselves resolve from the client-only [[jar]].
BLOCKSTATE_MODEL_OVERRIDES: dict[str, str] = {
    "alkahestry_altar": f"{NS}:block/idle_alkahestry_altar",
    "apothecary_cauldron": f"{NS}:block/apothecary_cauldron_empty",
    "apothecary_mortar": f"{NS}:block/apothecary_mortar",
}
ITEM_MODEL_OVERRIDES: dict[str, str] = {}
for _color in DYE_COLORS:
    BLOCKSTATE_MODEL_OVERRIDES[f"{_color}_pedestal"] = f"{NS}:block/pedestals/{_color}_pedestal"
    BLOCKSTATE_MODEL_OVERRIDES[f"{_color}_passive_pedestal"] = f"{NS}:block/pedestals/passive/{_color}_passive_pedestal"
    ITEM_MODEL_OVERRIDES[f"{_color}_pedestal"] = f"{NS}:item/pedestals/{_color}_pedestal"
    ITEM_MODEL_OVERRIDES[f"{_color}_passive_pedestal"] = f"{NS}:item/pedestals/passive/{_color}_passive_pedestal"
for _kind in BULLET_KINDS:
    ITEM_MODEL_OVERRIDES[f"{_kind}_bullet"] = f"{NS}:item/bullets/{_kind}_bullet"
    ITEM_MODEL_OVERRIDES[f"{_kind}_magazine"] = f"{NS}:item/magazines/{_kind}_magazine"

# Clean-room English display names for the 54 IDs that upstream generates dynamically
# (32 colored pedestals + 11 bullets + 11 magazines). Merged on top of the jar's lang.
CLEAN_ROOM_LANG_KEYS: dict[str, str] = {}
for _color in DYE_COLORS:
    _cname = _color.replace("_", " ").title()
    CLEAN_ROOM_LANG_KEYS[f"block.{NS}.{_color}_pedestal"] = f"{_cname} Pedestal"
    CLEAN_ROOM_LANG_KEYS[f"block.{NS}.{_color}_passive_pedestal"] = f"{_cname} Passive Pedestal"
for _kind in BULLET_KINDS:
    _kname = _kind.replace("_", " ").title()
    CLEAN_ROOM_LANG_KEYS[f"item.{NS}.{_kind}_bullet"] = f"{_kname} Bullet"
    CLEAN_ROOM_LANG_KEYS[f"item.{NS}.{_kind}_magazine"] = f"{_kname} Magazine"


def clean_generated() -> None:
    data_ns = MOD_DIR / "data" / NS
    assets_ns = MOD_DIR / "assets" / NS
    if data_ns.exists():
        shutil.rmtree(data_ns)
    if assets_ns.exists():
        # Guardrail: wipe generated dirs and ensure no stray ARR folders exist under mod/assets/reliquary/
        shutil.rmtree(assets_ns)


def emit_block_loot_table(block_id: str) -> None:
    drop_id = "interdiction_torch" if block_id == "wall_interdiction_torch" else block_id
    table = {
        "type": "minecraft:block",
        "pools": [
            {
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": f"{NS}:{drop_id}",
                    }
                ],
                "rolls": 1,
            }
        ],
        "random_sequence": f"{NS}:blocks/{block_id}",
    }
    cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{block_id}.json", table)


def emit_declarations() -> None:
    for block_id, spec in sorted(BLOCKS.items()):
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", spec)
        emit_block_loot_table(block_id)
        if block_id in BLOCKSTATE_MODEL_OVERRIDES:
            cc.write_json(
                MOD_DIR / "assets" / NS / "blockstates" / f"{block_id}.json",
                {"variants": {"": {"model": BLOCKSTATE_MODEL_OVERRIDES[block_id]}}},
            )
        if spec.get("item", True):
            model_ref = ITEM_MODEL_OVERRIDES.get(block_id, f"{NS}:item/{block_id}")
            cc.write_item_definition(MOD_DIR, NS, block_id, model_ref)

    for item_id, spec in sorted(ITEMS.items()):
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json", spec)
        model_ref = ITEM_MODEL_OVERRIDES.get(item_id, f"{NS}:item/{item_id}")
        cc.write_item_definition(MOD_DIR, NS, item_id, model_ref)

    cc.write_json(MOD_DIR / "assets" / NS / "lang" / "en_us.json", dict(sorted(CLEAN_ROOM_LANG_KEYS.items())))


def main() -> None:
    clean_generated()
    emit_declarations()
    if JAR_PATH.exists():
        cc.stage_use_jar(
            MOD_DIR,
            JAR_PATH,
            take_prefixes=["assets/reliquary", "assets/minecraft/atlases"],
        )
        print(
            f"[ARR_USE_JAR] blocks={len(BLOCKS)} items={len(ITEMS)} "
            f"use-jar wired (client-only assets/reliquary + assets/minecraft/atlases)"
        )
    else:
        print(
            f"[ARR_USE_JAR] blocks={len(BLOCKS)} items={len(ITEMS)} "
            f"(source jar not found at {JAR_PATH}; skipped use-jar staging)"
        )


if __name__ == "__main__":
    main()
