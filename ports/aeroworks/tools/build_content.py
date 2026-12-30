#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data/ declarations for Create: Aeroworks.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/assets/.
- Wires the player's local aeroworks-1.5.0.jar as a client-only [[jar]] layer taking only
  `assets/aeroworks` via `content_converter.stage_use_jar()`.
- Writes clean-room MC 26.4.1 `assets/aeroworks/items/*.json` item definitions (42 items) and
  clean-room JSON model overrides replacing upstream `neoforge:obj` loaders and `create:` refs.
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
            entry["modifier"] = {
                "type": "minecraft:copy_components",
                "source": "block_entity",
                "include": [f"{NS}:controller_contents"],
            }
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


FOREIGN_REF_PREFIXES = ("create:", "#create:", "c:", "#c:", "simulated:", "#simulated:")


def _has_foreign_recipe_ref(val: object) -> bool:
    if isinstance(val, str):
        return val.startswith(FOREIGN_REF_PREFIXES)
    if isinstance(val, list):
        return any(_has_foreign_recipe_ref(x) for x in val)
    if isinstance(val, dict):
        return any(_has_foreign_recipe_ref(v) for v in val.values())
    return False


def write_normalized_recipes() -> tuple[int, list[str]]:
    """Emit MIT-licensed Aeroworks recipe JSONs normalized for Horizon 26.4.1.

    Skips companion-only recipes referencing unregistered foreign items/tags
    (`create:*`, `simulated:*`, `#c:*`, `#create:*`) so standalone Horizon loads
    zero broken recipes or unresolved `#item-tags`.
    """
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
            if not cc.should_keep_neoforge_conditions(obj, {"minecraft", NS}):
                skipped.append(f"{Path(name).name} (condition)")
                continue
            obj = normalize_recipe(obj)
            if _has_foreign_recipe_ref(obj.get("key")) or _has_foreign_recipe_ref(obj.get("ingredients")):
                skipped.append(f"{Path(name).name} (foreign_ref)")
                continue
            out_path = recipe_dir / Path(name).name
            cc.write_json(out_path, obj)
            count += 1
    return count, skipped


def write_clean_room_item_defs() -> int:
    """Write MC 26.4.1 clean-room `assets/aeroworks/items/*.json` definitions (all 42 items)."""
    all_ids = list(BLOCKS.keys()) + list(ALL_MODULES)
    for item_id in all_ids:
        cc.write_item_definition(MOD_DIR, NS, item_id, f"{NS}:item/{item_id}")
    return len(all_ids)


def _box_faces(uv: list[float], tex: str, faces: tuple[str, ...] = ("north", "east", "south", "west", "up", "down")) -> dict:
    return {f: {"uv": uv, "texture": tex} for f in faces}


def _wheel_model(tex_name: str) -> dict:
    """Clean-room JSON steering wheel replacing upstream `neoforge:obj` loader.

    Maps strictly into opaque swatches of `aeroworks:block/controls/wheel/<name>.png`:
      - rim/grip swatch: [0, 0, 5, 3]
      - hub/spoke swatch: [8, 0, 14, 4]
    """
    tex_id = f"{NS}:block/controls/wheel/{tex_name}"
    rim_uv = [0, 0, 5, 3]
    hub_uv = [8, 0, 14, 4]
    elements = [
        # Center hub
        {"from": [6, 6.75, 6], "to": [10, 9.25, 10], "faces": _box_faces(hub_uv, "#0")},
        # 4 spokes
        {"from": [7.25, 7.25, 2.5], "to": [8.75, 8.75, 6], "faces": _box_faces(hub_uv, "#0")},
        {"from": [7.25, 7.25, 10], "to": [8.75, 8.75, 13.5], "faces": _box_faces(hub_uv, "#0")},
        {"from": [2.5, 7.25, 7.25], "to": [6, 8.75, 8.75], "faces": _box_faces(hub_uv, "#0")},
        {"from": [10, 7.25, 7.25], "to": [13.5, 8.75, 8.75], "faces": _box_faces(hub_uv, "#0")},
        # Outer rim bars (north, south, west, east)
        {"from": [3, 6.75, 1], "to": [13, 9.25, 3], "faces": _box_faces(rim_uv, "#0")},
        {"from": [3, 6.75, 13], "to": [13, 9.25, 15], "faces": _box_faces(rim_uv, "#0")},
        {"from": [1, 6.75, 3], "to": [3, 9.25, 13], "faces": _box_faces(rim_uv, "#0")},
        {"from": [13, 6.75, 3], "to": [15, 9.25, 13], "faces": _box_faces(rim_uv, "#0")},
        # 4 corner bevel connectors
        {"from": [2, 6.85, 2], "to": [4, 9.15, 4], "faces": _box_faces(rim_uv, "#0")},
        {"from": [12, 6.85, 2], "to": [14, 9.15, 4], "faces": _box_faces(rim_uv, "#0")},
        {"from": [2, 6.85, 12], "to": [4, 9.15, 14], "faces": _box_faces(rim_uv, "#0")},
        {"from": [12, 6.85, 12], "to": [14, 9.15, 14], "faces": _box_faces(rim_uv, "#0")},
    ]
    return {
        "parent": "minecraft:block/block",
        "textures": {"0": tex_id, "particle": tex_id},
        "elements": elements,
    }


def _control_desk_model(open_east: bool, open_west: bool) -> dict:
    """Clean-room JSON control desk override eliminating `create:block/brass_casing` particle ref."""
    tex_id = f"{NS}:block/controls/consoles/controldesk"
    x0 = 0 if open_west else 2
    x1 = 16 if open_east else 14
    elements = [
        # Base plinth
        {"from": [0, 0, 4], "to": [16, 2, 16], "faces": _box_faces([0, 12, 4, 16], "#0")},
        # Lower pedestal body
        {"from": [x0, 2, 8], "to": [x1, 12, 14], "faces": _box_faces([0, 0, 4, 4], "#0")},
        # Back housing wall
        {"from": [x0, 2, 14], "to": [x1, 16, 16], "faces": _box_faces([0, 0, 4, 4], "#0")},
        # Angled control deck
        {
            "from": [x0, 12, 5],
            "to": [x1, 14.5, 16],
            "rotation": {"angle": -22.5, "axis": "x", "origin": [8, 12, 10]},
            "faces": _box_faces([0, 8, 4, 12], "#0"),
        },
        # Front lip trim
        {"from": [x0, 8, 6.5], "to": [x1, 12, 8], "faces": _box_faces([0, 4, 4, 8], "#0")},
    ]
    if not open_west:
        elements.append({"from": [0, 2, 6], "to": [2, 16, 16], "faces": _box_faces([5, 0, 8, 4], "#0")})
    if not open_east:
        elements.append({"from": [14, 2, 6], "to": [16, 16, 16], "faces": _box_faces([5, 0, 8, 4], "#0")})
    return {
        "parent": "minecraft:block/block",
        "texture_size": [64, 64],
        "textures": {"0": tex_id, "particle": tex_id},
        "elements": elements,
    }


def _gyroscope_model() -> dict:
    """Clean-room JSON gyroscope model with zero `create:` refs."""
    side_tex = f"{NS}:block/gyroscope/block"
    flywheel_tex = f"{NS}:block/gyroscope/flywheel"
    return {
        "parent": "minecraft:block/block",
        "textures": {
            "side": side_tex,
            "rim": "minecraft:block/cut_copper",
            "top": flywheel_tex,
            "hub": "minecraft:block/iron_block",
            "particle": side_tex,
        },
        "elements": [
            # Lower gyroscope housing (opaque bands in 32x32 sheet: [0,0,8,4.5] and [0,4.5,8,9])
            {
                "from": [0, 0, 0],
                "to": [16, 9, 16],
                "faces": {
                    "north": {"uv": [0, 0, 8, 4.5], "texture": "#side"},
                    "south": {"uv": [0, 0, 8, 4.5], "texture": "#side"},
                    "east": {"uv": [0, 4.5, 8, 9], "texture": "#side"},
                    "west": {"uv": [0, 4.5, 8, 9], "texture": "#side"},
                    "up": {"uv": [0, 0, 16, 16], "texture": "#rim"},
                    "down": {"uv": [0, 0, 16, 16], "texture": "#rim"},
                },
            },
            # Recessed gimbal collar
            {"from": [2, 9, 2], "to": [14, 11, 14], "faces": _box_faces([2, 2, 14, 14], "#rim")},
            # Upper flywheel plate
            {
                "from": [1, 11, 1],
                "to": [15, 13, 15],
                "faces": {
                    "north": {"uv": [0, 0, 16, 2], "texture": "#rim"},
                    "south": {"uv": [0, 0, 16, 2], "texture": "#rim"},
                    "east": {"uv": [0, 0, 16, 2], "texture": "#rim"},
                    "west": {"uv": [0, 0, 16, 2], "texture": "#rim"},
                    "up": {"uv": [0, 0, 16, 16], "texture": "#top"},
                    "down": {"uv": [0, 0, 16, 16], "texture": "#top"},
                },
            },
            # Central axle cap
            {"from": [6, 13, 6], "to": [10, 15, 10], "faces": _box_faces([4, 4, 12, 12], "#hub")},
        ],
    }


def _servo_block_model(kind: str, indicator_uv: list[float]) -> dict:
    """Clean-room JSON servo model replacing `create:block/gearshift/*` parent and `create:` textures."""
    main_tex = f"{NS}:block/{kind}/{kind}"
    panel_tex = f"{NS}:block/{kind}/redstone_panel"
    return {
        "parent": "minecraft:block/block",
        "textures": {
            "0": main_tex,
            "frame": "minecraft:block/cut_copper",
            "panel": panel_tex,
            "shaft": "minecraft:block/deepslate_bricks",
            "particle": main_tex,
        },
        "elements": [
            # Bottom flange
            {"from": [0, 0, 0], "to": [16, 2, 16], "faces": _box_faces([0, 0, 16, 16], "#frame")},
            # Top flange
            {"from": [0, 14, 0], "to": [16, 16, 16], "faces": _box_faces([0, 0, 16, 16], "#frame")},
            # Central housing core
            {"from": [1, 2, 1], "to": [15, 14, 15], "faces": _box_faces([0, 0, 16, 16], "#0")},
            # Corner posts
            {"from": [0, 2, 0], "to": [2, 14, 2], "faces": _box_faces([0, 0, 2, 12], "#frame")},
            {"from": [14, 2, 0], "to": [16, 14, 2], "faces": _box_faces([0, 0, 2, 12], "#frame")},
            {"from": [0, 2, 14], "to": [2, 14, 16], "faces": _box_faces([0, 0, 2, 12], "#frame")},
            {"from": [14, 2, 14], "to": [16, 14, 16], "faces": _box_faces([0, 0, 2, 12], "#frame")},
            # Redstone indicator strips on north & south faces
            {"from": [4, 6, 0.5], "to": [12, 10, 1], "faces": {"north": {"uv": indicator_uv, "texture": "#panel"}}},
            {"from": [4, 6, 15], "to": [12, 10, 15.5], "faces": {"south": {"uv": indicator_uv, "texture": "#panel"}}},
            # Vertical axle stubs
            {"from": [6, -0.25, 6], "to": [10, 16.25, 10], "faces": _box_faces([4, 4, 12, 12], "#shaft")},
        ],
    }


def _servo_item_model(kind: str) -> dict:
    return {
        "parent": f"{NS}:block/{kind}/block",
        "display": {
            "gui": {"rotation": [30, 225, 0], "scale": [0.625, 0.625, 0.625]},
            "ground": {"translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25]},
            "fixed": {"scale": [0.5, 0.5, 0.5]},
            "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
            "firstperson_righthand": {"rotation": [0, 45, 0], "scale": [0.4, 0.4, 0.4]},
            "firstperson_lefthand": {"rotation": [0, 225, 0], "scale": [0.4, 0.4, 0.4]},
        },
    }


def write_clean_room_model_overrides() -> int:
    """Emit clean-room JSON model overrides under `mod/assets/aeroworks/models/` (ARR_USE_JAR safe)."""
    models_root = MOD_DIR / "assets" / NS / "models" / "block"
    written = 0

    # 18 steering wheel models replacing `neoforge:obj` loaders.
    wheel_names = ["wheel", "copper"] + DYE_COLORS
    for name in wheel_names:
        cc.write_json(models_root / "controls" / "wheel" / f"{name}.json", _wheel_model(name))
        written += 1

    # 4 control desk models removing `create:block/brass_casing` particle refs.
    desk_variants = [
        ("control_desk", False, False),
        ("control_desk_east", True, False),
        ("control_desk_west", False, True),
        ("control_desk_both", True, True),
    ]
    for fname, oe, ow in desk_variants:
        cc.write_json(models_root / "controls" / "consoles" / f"{fname}.json", _control_desk_model(oe, ow))
        written += 1

    # Gyroscope block model removing `create:` refs.
    cc.write_json(models_root / "gyroscope" / "block.json", _gyroscope_model())
    written += 1

    # Mechanical & stepper servo block/item models removing `create:block/gearshift/*` and `create:` refs.
    cc.write_json(models_root / "mechanical_servo" / "block.json", _servo_block_model("mechanical_servo", [0, 0, 16, 8]))
    cc.write_json(models_root / "mechanical_servo" / "item.json", _servo_item_model("mechanical_servo"))
    cc.write_json(models_root / "stepper_servo" / "block.json", _servo_block_model("stepper_servo", [0, 0, 8, 2]))
    cc.write_json(models_root / "stepper_servo" / "item.json", _servo_item_model("stepper_servo"))
    written += 4

    return written


def main() -> None:
    clean_generated_data()
    write_horizon_registrations()
    write_loot_tables()
    write_tags_and_physics()
    recipe_count, skipped = write_normalized_recipes()
    item_def_count = write_clean_room_item_defs()
    model_override_count = write_clean_room_model_overrides()

    # Copy MIT code attribution NOTICE into mod/ so cargo-horizon-mod bundles it inside the .hmod root.
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.is_file():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")

    # Stage ARR client-only assets externally via [[jar]] (NEVER copied into mod/assets/).
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[f"assets/{NS}"])

    print(
        f"[ARR_USE_JAR] blocks={len(BLOCKS)} items={len(ALL_MODULES)} item_defs={item_def_count} "
        f"model_overrides={model_override_count} loot={len(BLOCKS)} recipes={recipe_count} "
        f"skipped={skipped} assets_staged=assets/{NS}"
    )


if __name__ == "__main__":
    main()
