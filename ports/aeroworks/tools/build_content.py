#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data/ declarations for Create: Aeroworks.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/assets/.
- Wires the player's local aeroworks-1.5.0.jar as a client-only [[jar]] layer taking only
  `assets/aeroworks` via `content_converter.stage_use_jar()`.
- Writes clean-room Horizon 26.4.1 registry declarations (blocks with matching state_properties,
  items, creative tab, 26.4.1 loot tables, minecraft mineable tags, aeroworks wheel tag,
  physics properties, and normalized 26.4.1 recipes) under `mod/data/`.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/aeroworks-1.5.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "aeroworks"

# Shared state_properties matching assets/aeroworks/blockstates/*.json
CONSOLE_STATE_PROPS = {
    "ceiling": {"type": "boolean"},
    "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
    "open_east": {"type": "boolean"},
    "open_west": {"type": "boolean"},
}
CONSOLE_DEFAULT_STATE = {
    "ceiling": "false",
    "facing": "north",
    "open_east": "false",
    "open_west": "false",
}

# Clean-room block definitions (8 blocks matching AeroworksBlocks / AeroworksConsoles).
# Note: `"sounds"` MUST be a real block ID in Horizon 26.4.1, never a sound-group name.
BLOCKS: dict[str, dict] = {
    "control_desk": {
        "template": "minecraft:oak_planks",
        "item": True,
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": CONSOLE_STATE_PROPS,
        "default_state": CONSOLE_DEFAULT_STATE,
    },
    "control_stand": {
        "template": "minecraft:oak_planks",
        "item": True,
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": CONSOLE_STATE_PROPS,
        "default_state": CONSOLE_DEFAULT_STATE,
    },
    "copycat_control_desk": {
        "template": "minecraft:oak_planks",
        "item": True,
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": CONSOLE_STATE_PROPS,
        "default_state": CONSOLE_DEFAULT_STATE,
    },
    "copycat_control_stand": {
        "template": "minecraft:oak_planks",
        "item": True,
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": CONSOLE_STATE_PROPS,
        "default_state": CONSOLE_DEFAULT_STATE,
    },
    "gyroscope": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "facing": {"type": "enum", "values": ["down", "up"]},
        },
        "default_state": {
            "facing": "up",
        },
    },
    "joystick": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 4.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "ceiling": {"type": "boolean"},
            "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
        },
        "default_state": {
            "ceiling": "false",
            "facing": "north",
        },
    },
    "mechanical_servo": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "axis": {"type": "enum", "values": ["x", "y", "z"]},
        },
        "default_state": {
            "axis": "y",
        },
    },
    "stepper_servo": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "facing": {"type": "enum", "values": ["up", "down", "north", "south", "east", "west"]},
            "orientation": {"type": "enum", "values": ["north", "south", "east", "west"]},
        },
        "default_state": {
            "facing": "up",
            "orientation": "north",
        },
    },
}

DYE_COLORS = [
    "white", "orange", "magenta", "light_blue",
    "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue",
    "brown", "green", "red", "black",
]

STANDARD_MODULES = [
    "button_module",
    "button_panel_module",
    "button_keypad_module",
    "joystick_module",
    "lever_module",
    "pedal_module",
    "throttle_quadrant_module",
    "wheel_module",
    "yoke_module",
]

COPPER_MODULES = [f"copper_{m}" for m in STANDARD_MODULES]
DYED_WHEEL_MODULES = [f"{c}_wheel_module" for c in DYE_COLORS]

ALL_MODULES = STANDARD_MODULES + COPPER_MODULES + DYED_WHEEL_MODULES

CONSOLE_BLOCKS_WITH_CONTENTS = {
    "control_desk",
    "control_stand",
    "copycat_control_desk",
    "copycat_control_stand",
    "joystick",
}

# Recipe types registered either by vanilla Horizon or by aeroworks native serializers.
# `create:mechanical_crafting` is skipped because Horizon refuses unregistered serializers.
SUPPORTED_RECIPE_TYPES = {
    "minecraft:crafting_shaped",
    "minecraft:crafting_shapeless",
    "aeroworks:transform_module",
    "aeroworks:reset_module",
}


def item_template(item_id: str) -> str:
    if item_id.startswith("copper_"):
        return "minecraft:copper_ingot"
    if "wheel_module" in item_id:
        return "minecraft:iron_ingot"
    if "button" in item_id:
        return "minecraft:stone_button"
    if "lever" in item_id or "throttle" in item_id or "joystick" in item_id or "yoke" in item_id:
        return "minecraft:lever"
    if "pedal" in item_id:
        return "minecraft:heavy_weighted_pressure_plate"
    return "minecraft:iron_ingot"


def clean_generated_data() -> None:
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)
    assets_dir.mkdir(parents=True, exist_ok=True)


def write_horizon_registrations() -> None:
    ns_dir = MOD_DIR / "data" / NS
    for block_id, spec in BLOCKS.items():
        cc.write_json(ns_dir / "horizon" / "block" / f"{block_id}.json", spec)

    for item_id in ALL_MODULES:
        cc.write_json(
            ns_dir / "horizon" / "item" / f"{item_id}.json",
            {"template": item_template(item_id)},
        )

    tab_items = [f"{NS}:{b}" for b in BLOCKS] + [f"{NS}:{i}" for i in ALL_MODULES]
    cc.write_json(
        ns_dir / "horizon" / "creative_tab" / "aeroworks.json",
        {
            "title": "itemGroup.aeroworks",
            "icon": f"{NS}:control_desk",
            "items": tab_items,
        },
    )


def write_loot_tables() -> None:
    """Emit canonical Horizon 26.4.1 block loot tables."""
    loot_dir = MOD_DIR / "data" / NS / "loot_table" / "blocks"
    for block_id in BLOCKS:
        entry: dict = {"type": "minecraft:item", "name": f"{NS}:{block_id}"}
        if block_id in CONSOLE_BLOCKS_WITH_CONTENTS:
            entry["functions"] = [
                {
                    "type": "minecraft:copy_components",
                    "source": "block_entity",
                    "include": [f"{NS}:controller_contents"],
                }
            ]
        table = {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [entry],
                }
            ],
            "random_sequence": f"{NS}:blocks/{block_id}",
        }
        cc.write_json(loot_dir / f"{block_id}.json", table)


def write_tags_and_physics() -> None:
    ns_dir = MOD_DIR / "data" / NS
    wheel_tag = ["aeroworks:wheel_module", "aeroworks:copper_wheel_module"] + [
        f"aeroworks:{m}" for m in DYED_WHEEL_MODULES
    ]
    cc.write_json(ns_dir / "tags" / "item" / "wheel_modules.json", {"values": wheel_tag})
    cc.write_json(
        ns_dir / "physics_block_properties" / "gyroscope.json",
        {"selector": "aeroworks:gyroscope", "properties": {"sable:mass": 4.0}},
    )
    cc.write_json(
        ns_dir / "physics_block_properties" / "joystick.json",
        {"selector": "aeroworks:joystick", "properties": {"sable:mass": 0.0}},
    )

    # Vanilla mineable tags matching upstream data/minecraft/tags/block/mineable/*.json
    # (Do NOT emit data/create/tags/block/safe_nbt.json — foreign namespace collision.)
    all_block_ids = [f"{NS}:{b}" for b in BLOCKS]
    mc_mineable = MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable"
    cc.write_json(mc_mineable / "axe.json", {"replace": False, "values": all_block_ids})
    cc.write_json(mc_mineable / "pickaxe.json", {"replace": False, "values": all_block_ids})


def normalize_ingredient(ing: object) -> object:
    """Convert 1.21.1 `{"item": "x"}` / `{"tag": "x"}` ingredients to 26.4.1 flat strings."""
    if isinstance(ing, dict):
        if "item" in ing and len(ing) == 1:
            return ing["item"]
        if "tag" in ing and len(ing) == 1:
            return f"#{ing['tag']}"
    if isinstance(ing, list):
        return [normalize_ingredient(x) for x in ing]
    return ing


def normalize_recipe(obj: dict) -> dict:
    out = cc.strip_neoforge_conditions(obj)
    if "key" in out and isinstance(out["key"], dict):
        out["key"] = {k: normalize_ingredient(v) for k, v in out["key"].items()}
    if "ingredients" in out and isinstance(out["ingredients"], list):
        out["ingredients"] = [normalize_ingredient(v) for v in out["ingredients"]]
    return out


def write_normalized_recipes() -> tuple[int, list[str]]:
    """Emit MIT-licensed Aeroworks recipe JSONs normalized for Horizon 26.4.1."""
    count = 0
    skipped: list[str] = []
    recipe_dir = MOD_DIR / "data" / NS / "recipe"
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith(f"data/{NS}/recipe/") or not name.endswith(".json"):
                continue
            obj = json.loads(z.read(name).decode("utf-8"))
            if not isinstance(obj, dict):
                continue
            rtype = obj.get("type", "")
            if rtype not in SUPPORTED_RECIPE_TYPES:
                skipped.append(f"{Path(name).name} ({rtype})")
                continue
            if not cc.should_keep_neoforge_conditions(obj, {"minecraft", NS, "create", "simulated", "c"}):
                skipped.append(f"{Path(name).name} (condition)")
                continue
            obj = normalize_recipe(obj)
            out_path = recipe_dir / Path(name).name
            cc.write_json(out_path, obj)
            count += 1
    return count, skipped


def main() -> None:
    clean_generated_data()
    write_horizon_registrations()
    write_loot_tables()
    write_tags_and_physics()
    recipe_count, skipped = write_normalized_recipes()

    # Stage ARR client-only assets externally via [[jar]] (NEVER copied into mod/assets/).
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[f"assets/{NS}"])

    print(
        f"[ARR_USE_JAR] blocks={len(BLOCKS)} items={len(ALL_MODULES)} "
        f"loot={len(BLOCKS)} recipes={recipe_count} skipped={skipped} assets_staged=assets/{NS}"
    )


if __name__ == "__main__":
    main()
