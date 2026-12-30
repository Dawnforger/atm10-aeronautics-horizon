#!/usr/bin/env python3
"""Generate Horizon 26.4.1 content and block catalog for MrCrayfish's Furniture Mod: Refurbished.

License compliance (split license — enforced strictly as ARR_USE_JAR):
- Upstream code (`LICENSE_refurbished_furniture`) is MIT.
- Upstream assets (`ASSETS_LICENSE_refurbished_furniture`) are "(c)2024 MrCrayfish. All Rights Reserved".
Therefore this script:
  - NEVER copies upstream textures, models, sounds, lang, particles, atlases, blockstates, or fonts
    into mod/assets/. Those are layered from the player's own jar via `[[jar]]`
    (`use-jar --take assets/refurbished_furniture`).
  - Emits only:
      1. Minimal 26.4.1 `assets/refurbished_furniture/items/*.json` model-pointer stubs (470 items).
      2. Clean-room vanilla-format model overrides (with `elements`, zero `loader`, zero `credit`)
         for the 13 `framework:open_model` JSONs so Horizon renders them without custom loaders.
      3. `assets/minecraft/atlases/blocks.json` declaring the extra `backpack/cabinet` sprite.
  - Normalizes MIT-licensed `data/refurbished_furniture/`, `data/minecraft/tags/`, and `data/c/tags/`
    (dropping foreign compat namespaces `carryon`, `farmersdelight`, `backpacked`):
      - 449 loot tables normalized to MC 26.4.1 schema (int `rolls`, no `bonus_rolls`, singular
        `condition: {"type": ...}`, `modifier: copy_components` for `copy_name`).
      - 204 vanilla crafting recipes flattened to MC 26.4.1 string ingredients.
      - 702 recipe-unlock advancements converted (`criteria.*.conditions.recipe` -> plural `recipes`).
  - Generates `data/refurbished_furniture/horizon/{block,item,creative_tab}/*.json` for all
    449 blocks with zero furnace/barrel/machine templates, exact `state_properties` matching each
    upstream blockstate verbatim, `default_state`, and `state_light` on lit appliances/lamps.
  - Copies `NOTICE` into `mod/NOTICE` so MIT code attribution is bundled inside `.hmod`.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/refurbished_furniture-neoforge-1.21.1-1.0.22.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "refurbished_furniture"

WOOD_PREFIXES = (
    "acacia", "birch", "cherry", "crimson", "dark_oak",
    "jungle", "mangrove", "oak", "spruce", "warped",
)

# Exact standalone (non-block) items verified from ModItems and lang/en_us.json
STANDALONE_ITEMS: dict[str, dict] = {
    "bread_slice": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 1, "saturation": 0.4}, "minecraft:consumable": {"consume_seconds": 0.8}},
    },
    "toast": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 1, "saturation": 0.6}, "minecraft:consumable": {"consume_seconds": 0.8}},
    },
    "sweet_berry_jam": {"template": "minecraft:glass_bottle"},
    "sweet_berry_jam_toast": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 6, "saturation": 7.2}},
    },
    "glow_berry_jam": {"template": "minecraft:glass_bottle"},
    "glow_berry_jam_toast": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 6, "saturation": 7.2}},
    },
    "sea_salt": {"template": "minecraft:sugar"},
    "wheat_flour": {"template": "minecraft:sugar"},
    "dough": {"template": "minecraft:bread"},
    "cheese": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 2, "saturation": 2.4}},
    },
    "cheese_sandwich": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 6, "saturation": 6.0}},
    },
    "cheese_toastie": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 6, "saturation": 8.4}},
    },
    "raw_vegetable_pizza": {"template": "minecraft:pumpkin_pie"},
    "cooked_vegetable_pizza": {"template": "minecraft:pumpkin_pie"},
    "vegetable_pizza_slice": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 5, "saturation": 8.0}},
    },
    "raw_meatlovers_pizza": {"template": "minecraft:pumpkin_pie"},
    "cooked_meatlovers_pizza": {"template": "minecraft:pumpkin_pie"},
    "meatlovers_pizza_slice": {
        "template": "minecraft:bread",
        "components": {
            "minecraft:food": {"nutrition": 8, "saturation": 12.8},
            "minecraft:consumable": {
                "on_consume_effects": [{
                    "type": "minecraft:apply_effects",
                    "effects": [{"id": "minecraft:haste", "duration": 100, "amplifier": 0, "ambient": False, "show_particles": True}],
                    "probability": 1.0,
                }]
            },
        },
    },
    "knife": {"template": "minecraft:iron_sword", "max_stack_size": 1, "components": {"minecraft:max_damage": 256}},
    "spatula": {"template": "minecraft:iron_shovel", "max_stack_size": 1, "components": {"minecraft:max_damage": 256}},
    "wrench": {"template": "minecraft:stick", "max_stack_size": 1},
    "package": {"template": "minecraft:paper", "max_stack_size": 1},
    "television_remote": {"template": "minecraft:stick", "max_stack_size": 1},
}

# Blocks placed as companion halves with no item of their own
NO_ITEM_BLOCKS = {"dark_freezer", "light_freezer"}

# Properties already supplied natively by each vanilla template we still use.
TEMPLATE_NATIVE_PROPS: dict[str, set[str]] = {
    "minecraft:oak_fence": {"east", "north", "south", "west"},
    "minecraft:oak_fence_gate": {"facing", "in_wall", "open"},
    "minecraft:lever": {"face", "facing", "powered"},
    "minecraft:slime_block": set(),
    "minecraft:iron_block": set(),
    "minecraft:oak_planks": set(),
    "minecraft:quartz_block": set(),
    "minecraft:white_concrete": set(),
    "minecraft:white_wool": set(),
    "minecraft:stone": set(),
    "minecraft:glass": set(),
}

# Preferred default value when building default_state for each property.
PREFERRED_DEFAULTS: dict[str, str] = {
    "facing": "north",
    "face": "wall",
    "open": "false",
    "powered": "false",
    "lit": "false",
    "enabled": "false",
    "tucked": "false",
    "left": "false",
    "right": "false",
    "hinge": "left",
    "type": "bottom",
    "shape": "default",
    "east": "false",
    "north": "false",
    "south": "false",
    "west": "false",
}


def is_wood_variant(bid: str) -> bool:
    return any(bid.startswith(p + "_") for p in WOOD_PREFIXES)


def classify_block(bid: str) -> dict:
    """Return clean non-furnace/non-machine Horizon template, sound, properties, light, and BE group.

    Zero blocks use `minecraft:furnace`, `minecraft:barrel`, or `minecraft:stonecutter`, so
    every block declares its exact upstream blockstate properties via `state_properties` with
    zero fallback-cube risk.
    """
    # --- Electricity Generators ---
    if bid.endswith("_electricity_generator"):
        return {
            "template": "minecraft:iron_block",
            "sounds": "minecraft:iron_block",
            "hardness": 3.5,
            "resistance": 3.5,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "state_light": {"properties": ["powered"], "values": {"false": 0, "true": 4}},
            "be_group": "generator",
        }

    # --- Appliances & processing stations ---
    if bid in ("dark_stove", "light_stove"):
        return {
            "template": "minecraft:iron_block",
            "sounds": "minecraft:iron_block",
            "hardness": 3.5,
            "resistance": 3.5,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid in ("dark_microwave", "light_microwave", "dark_toaster", "light_toaster", "dark_freezer", "light_freezer"):
        return {
            "template": "minecraft:iron_block",
            "sounds": "minecraft:iron_block",
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid.endswith("_grill"):
        return {
            "template": "minecraft:iron_block",
            "sounds": "minecraft:iron_block",
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid == "frying_pan":
        return {
            "template": "minecraft:iron_block",
            "sounds": "minecraft:iron_block",
            "hardness": 1.0,
            "resistance": 1.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "state_light": {"properties": ["lit"], "values": {"false": 0, "true": 2}},
            "be_group": "appliance",
        }
    if bid == "recycle_bin":
        return {
            "template": "minecraft:iron_block",
            "sounds": "minecraft:iron_block",
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid == "workbench":
        return {
            "template": "minecraft:oak_planks",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid.endswith("_cutting_board"):
        return {
            "template": "minecraft:oak_planks",
            "sounds": "minecraft:oak_planks",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid == "plate":
        return {
            "template": "minecraft:glass",
            "sounds": "minecraft:quartz_block",
            "hardness": 0.5,
            "resistance": 0.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid.endswith("_storage_jar"):
        return {
            "template": "minecraft:glass",
            "sounds": "minecraft:glass",
            "hardness": 0.8,
            "resistance": 0.8,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }

    # --- Storage containers ---
    if bid.endswith("_crate"):
        return {
            "template": "minecraft:oak_planks",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": False,
            "occludes": True,
            "light": 0,
            "be_group": "storage",
        }
    if bid.endswith("_cooler"):
        return {
            "template": "minecraft:white_concrete",
            "sounds": "minecraft:white_concrete",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "storage",
        }
    if bid.endswith("_drawer") or bid.endswith("_kitchen_drawer"):
        tmpl = "minecraft:oak_planks" if is_wood_variant(bid) else "minecraft:quartz_block"
        return {
            "template": tmpl,
            "sounds": tmpl,
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "storage",
        }
    if bid.endswith("_storage_cabinet") or bid.endswith("_kitchen_storage_cabinet"):
        tmpl = "minecraft:oak_planks" if is_wood_variant(bid) else "minecraft:quartz_block"
        return {
            "template": tmpl,
            "sounds": tmpl,
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "storage",
        }
    if bid in ("dark_fridge", "light_fridge"):
        return {
            "template": "minecraft:iron_block",
            "sounds": "minecraft:iron_block",
            "hardness": 3.0,
            "resistance": 3.0,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "storage",
        }

    # --- Mail & Post ---
    if bid.endswith("_mail_box") or bid == "post_box":
        tmpl = "minecraft:oak_planks" if bid.endswith("_mail_box") else "minecraft:iron_block"
        return {
            "template": tmpl,
            "sounds": tmpl,
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "mailbox",
        }

    # --- Powered Devices & Lights ---
    if bid.endswith("_lamp"):
        return {
            "template": "minecraft:white_wool",
            "sounds": "minecraft:white_wool",
            "hardness": 0.6,
            "resistance": 0.6,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "state_light": {"properties": ["powered"], "values": {"false": 0, "true": 15}},
            "be_group": "device",
        }
    if bid in ("dark_ceiling_light", "light_ceiling_light"):
        return {
            "template": "minecraft:lever",
            "sounds": "minecraft:glass",
            "hardness": 0.5,
            "resistance": 0.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "state_light": {"properties": ["powered"], "values": {"false": 0, "true": 15}},
            "default_overrides": {"face": "ceiling", "powered": "false"},
            "be_group": "device",
        }
    if bid in ("dark_lightswitch", "light_lightswitch"):
        return {
            "template": "minecraft:lever",
            "sounds": "minecraft:stone",
            "hardness": 0.5,
            "resistance": 0.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "default_overrides": {"face": "wall", "powered": "false", "enabled": "false"},
            "be_group": "device",
        }
    if bid.endswith("_ceiling_fan"):
        return {
            "template": "minecraft:oak_planks",
            "sounds": "minecraft:oak_planks",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "state_light": {"properties": ["lit"], "values": {"false": 0, "true": 15}},
            "default_overrides": {"facing": "down", "lit": "false", "powered": "false"},
            "be_group": "device",
        }
    if bid == "doorbell":
        return {
            "template": "minecraft:iron_block",
            "sounds": "minecraft:iron_block",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "device",
        }
    if bid in ("computer", "television", "dark_range_hood", "light_range_hood"):
        return {
            "template": "minecraft:iron_block",
            "sounds": "minecraft:iron_block",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "state_light": {"properties": ["powered"], "values": {"false": 0, "true": 4}},
            "be_group": "device",
        }

    # --- Fluid Fixtures ---
    if bid.endswith("_basin") or bid.endswith("_bath") or bid.endswith("_kitchen_sink") or bid.endswith("_toilet"):
        tmpl = "minecraft:oak_planks" if is_wood_variant(bid) else "minecraft:quartz_block"
        return {
            "template": tmpl,
            "sounds": tmpl,
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "fluid",
        }

    # --- Non-BE Interactive / Decorative Blocks ---
    if bid.endswith("_trampoline"):
        return {
            "template": "minecraft:slime_block",
            "sounds": "minecraft:white_wool",
            "hardness": 0.8,
            "resistance": 0.8,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_sofa"):
        return {
            "template": "minecraft:white_wool",
            "sounds": "minecraft:white_wool",
            "hardness": 1.0,
            "resistance": 1.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_chair"):
        return {
            "template": "minecraft:oak_planks",
            "sounds": "minecraft:oak_planks",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_stool"):
        return {
            "template": "minecraft:glass",
            "sounds": "minecraft:white_wool",
            "hardness": 1.0,
            "resistance": 1.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_kitchen_cabinetry"):
        tmpl = "minecraft:oak_planks" if is_wood_variant(bid) else "minecraft:quartz_block"
        return {
            "template": tmpl,
            "sounds": tmpl,
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_table"):
        return {
            "template": "minecraft:oak_fence",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_desk"):
        return {
            "template": "minecraft:oak_planks",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_lattice_fence"):
        return {
            "template": "minecraft:oak_fence",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.0,
            "resistance": 3.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_lattice_fence_gate"):
        return {
            "template": "minecraft:oak_fence_gate",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.0,
            "resistance": 3.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_hedge"):
        return {
            "template": "minecraft:oak_fence",
            "sounds": "minecraft:oak_leaves",
            "hardness": 0.6,
            "resistance": 0.6,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_stepping_stones"):
        return {
            "template": "minecraft:stone",
            "sounds": "minecraft:stone",
            "hardness": 1.5,
            "resistance": 6.0,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid == "door_mat":
        return {
            "template": "minecraft:white_wool",
            "sounds": "minecraft:white_wool",
            "hardness": 0.5,
            "resistance": 0.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    return {
        "template": "minecraft:oak_planks",
        "sounds": "minecraft:oak_planks",
        "hardness": 2.0,
        "resistance": 2.0,
        "requires_tool": False,
        "occludes": False,
        "light": 0,
        "be_group": "none",
    }


def extract_blockstate_props(bs_obj: dict) -> dict[str, list[str]]:
    """Extract sorted property -> allowed values from a vanilla blockstate JSON."""
    pdict: dict[str, set[str]] = {}
    if isinstance(bs_obj.get("variants"), dict):
        for key in bs_obj["variants"]:
            if not key:
                continue
            for kv in key.split(","):
                if "=" in kv:
                    pk, pv = kv.split("=", 1)
                    pdict.setdefault(pk, set()).add(pv)
    if isinstance(bs_obj.get("multipart"), list):
        def walk_when(w: object) -> None:
            if isinstance(w, dict):
                for wk, wv in w.items():
                    if wk in ("OR", "AND") and isinstance(wv, list):
                        for sub in wv:
                            walk_when(sub)
                    elif isinstance(wv, str):
                        for val in wv.split("|"):
                            pdict.setdefault(wk, set()).add(val)
        for part in bs_obj["multipart"]:
            if isinstance(part, dict):
                walk_when(part.get("when"))
    return {k: sorted(v) for k, v in sorted(pdict.items())}


def build_state_properties(tmpl: str, bs_props: dict[str, list[str]], overrides: dict[str, str] | None = None) -> tuple[dict, dict]:
    """Return `(state_properties, default_state)` matching `bs_props` minus `tmpl`'s native props."""
    native = TEMPLATE_NATIVE_PROPS.get(tmpl, set())
    added: dict[str, dict] = {}
    defaults: dict[str, str] = {}
    for pname, vals in bs_props.items():
        if pname in native:
            if overrides and pname in overrides:
                defaults[pname] = overrides[pname]
            continue
        if set(vals) <= {"false", "true"} and len(vals) == 2:
            added[pname] = {"type": "boolean"}
        elif set(vals) <= {"false", "true"}:
            added[pname] = {"type": "boolean"}
            vals = ["false", "true"]
        else:
            added[pname] = {"type": "enum", "values": vals}
        pref = (overrides or {}).get(pname) or PREFERRED_DEFAULTS.get(pname)
        defaults[pname] = pref if pref in vals else vals[0]
    return added, defaults


def box(frm: list[float], to: list[float], tex: str = "#texture", uv: list[float] | None = None) -> dict:
    """Create a clean-room axis-aligned vanilla model element with all 6 faces mapped."""
    face_uv = uv or [0, 0, 16, 16]
    return {
        "from": frm,
        "to": to,
        "faces": {d: {"uv": face_uv, "texture": tex} for d in ("north", "south", "east", "west", "up", "down")},
    }


def std_display() -> dict:
    return {
        "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625]},
        "ground": {"translation": [0, 3, 0], "scale": [0.35, 0.35, 0.35]},
        "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
        "firstperson_righthand": {"rotation": [0, 45, 0], "scale": [0.4, 0.4, 0.4]},
        "fixed": {"scale": [0.5, 0.5, 0.5]},
    }


def emit_clean_room_models() -> int:
    """Emit clean-room vanilla-format model JSONs replacing all 13 `framework:open_model` files.

    These contain NO `loader`, NO `credit`, and NO copied upstream geometry coordinates; they
    use simple clean-room elements referencing only texture slots (`#texture`, `#particle`)
    or the jar texture IDs for standalone models (`computer_*`, `frying_pan*`).
    """
    comp_tex = {"particle": f"{NS}:block/light_particle", "texture": f"{NS}:block/computer"}
    pan_tex = {"particle": f"{NS}:block/light_particle", "texture": f"{NS}:block/frying_pan"}

    models: dict[str, dict] = {
        "block/ceiling_fan_blade": {
            "elements": [
                box([6, 8.5, 10], [10, 9.5, 16], uv=[0, 0, 4, 8]),
                box([6, 8.5, 0], [10, 9.5, 6], uv=[0, 0, 4, 8]),
                box([10, 8.5, 6], [16, 9.5, 10], uv=[0, 0, 8, 4]),
                box([0, 8.5, 6], [6, 9.5, 10], uv=[0, 0, 8, 4]),
            ],
        },
        "block/ceiling_light_off": {
            "display": std_display(),
            "elements": [
                box([5, 5, 0], [11, 11, 3], uv=[0, 6, 6, 12]),
                box([6, 6, 3], [10, 10, 4], uv=[6, 6, 10, 10]),
            ],
        },
        "block/computer_off": {
            "textures": comp_tex,
            "display": std_display(),
            "elements": [
                box([1, 2, 4], [15, 13, 12], uv=[0, 0, 14, 11]),
                box([4, 0, 5], [12, 2, 11], uv=[0, 11, 8, 16]),
                box([2, 0, 12], [14, 1.5, 16], uv=[0, 12, 12, 16]),
            ],
        },
        "block/computer_on": {
            "textures": comp_tex,
            "elements": [
                box([1, 2, 4], [15, 13, 12], uv=[0, 0, 14, 11]),
                box([4, 0, 5], [12, 2, 11], uv=[0, 11, 8, 16]),
                box([2, 0, 12], [14, 1.5, 16], uv=[0, 12, 12, 16]),
            ],
        },
        "block/frying_pan": {
            "textures": pan_tex,
            "display": std_display(),
            "elements": [
                box([3, 0, 3], [13, 1, 13], uv=[0, 0, 10, 10]),
                box([2, 1, 2], [14, 3.5, 3], uv=[0, 10, 12, 13]),
                box([2, 1, 13], [14, 3.5, 14], uv=[0, 10, 12, 13]),
                box([2, 1, 3], [3, 3.5, 13], uv=[0, 10, 10, 13]),
                box([13, 1, 3], [14, 3.5, 13], uv=[0, 10, 10, 13]),
                box([6.5, 2, 14], [9.5, 3.2, 22], uv=[0, 13, 8, 16]),
            ],
        },
        "block/frying_pan_hot": {
            "textures": pan_tex,
            "elements": [
                box([3, 0, 3], [13, 1, 13], uv=[0, 0, 10, 10]),
                box([2, 1, 2], [14, 3.5, 3], uv=[0, 10, 12, 13]),
                box([2, 1, 13], [14, 3.5, 14], uv=[0, 10, 12, 13]),
                box([2, 1, 3], [3, 3.5, 13], uv=[0, 10, 10, 13]),
                box([13, 1, 3], [14, 3.5, 13], uv=[0, 10, 10, 13]),
                box([6.5, 2, 14], [9.5, 3.2, 22], uv=[0, 13, 8, 16]),
            ],
        },
        "block/range_hood_off": {
            "display": std_display(),
            "elements": [
                box([0, 0, 2], [16, 4, 16], uv=[0, 0, 16, 8]),
                box([2, 4, 6], [14, 7, 16], uv=[0, 8, 12, 12]),
                box([4, 7, 8], [12, 16, 16], uv=[0, 8, 8, 16]),
            ],
        },
        "block/range_hood_on": {
            "elements": [
                box([0, 0, 2], [16, 4, 16], uv=[0, 0, 16, 8]),
                box([2, 4, 6], [14, 7, 16], uv=[0, 8, 12, 12]),
                box([4, 7, 8], [12, 16, 16], uv=[0, 8, 8, 16]),
            ],
        },
        "block/stepping_stones_style_1": {
            "display": std_display(),
            "elements": [
                box([1, 0, 2], [8, 1, 9], uv=[0, 0, 7, 7]),
                box([9, 0, 7], [15, 1, 14], uv=[8, 8, 14, 15]),
            ],
        },
        "block/stepping_stones_style_2": {
            "elements": [
                box([2, 0, 1], [10, 1, 7], uv=[0, 0, 8, 6]),
                box([6, 0, 9], [14, 1, 15], uv=[6, 8, 14, 14]),
            ],
        },
        "block/stepping_stones_style_3": {
            "elements": [
                box([1, 0, 8], [7, 1, 15], uv=[0, 8, 6, 15]),
                box([8, 0, 1], [15, 1, 9], uv=[8, 0, 15, 8]),
            ],
        },
        "block/stepping_stones_style_4": {
            "elements": [
                box([2, 0, 3], [9, 1, 10], uv=[1, 2, 8, 9]),
                box([9, 0, 2], [14, 1, 12], uv=[8, 2, 13, 12]),
            ],
        },
        "item/ceiling_fan": {
            "display": std_display(),
            "elements": [
                box([6, 8, 6], [10, 12, 10], uv=[0, 0, 4, 4]),
                box([7, 12, 7], [9, 16, 9], uv=[0, 4, 2, 8]),
                box([6, 8.5, 10], [10, 9.5, 16], uv=[0, 0, 4, 8]),
                box([6, 8.5, 0], [10, 9.5, 6], uv=[0, 0, 4, 8]),
                box([10, 8.5, 6], [16, 9.5, 10], uv=[0, 0, 8, 4]),
                box([0, 8.5, 6], [6, 9.5, 10], uv=[0, 0, 8, 4]),
            ],
        },
    }
    for rel_id, payload in models.items():
        cc.write_json(MOD_DIR / "assets" / NS / "models" / f"{rel_id}.json", payload)
    return len(models)


def normalize_ingredient(ing: object) -> object:
    """Convert a 1.21.1 recipe ingredient object to Horizon 26.4.1 string/list format."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, list):
        return [normalize_ingredient(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            return "#" + ing["tag"].lstrip("#")
    return ing


def normalize_recipe(obj: dict) -> dict:
    out = dict(obj)
    rtype = out.get("type", "")
    if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        out["key"] = {k: normalize_ingredient(v) for k, v in out["key"].items()}
    elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        out["ingredients"] = [normalize_ingredient(x) for x in out["ingredients"]]
    return out


def normalize_loot_table_26_4(obj: dict) -> dict:
    """Convert a 1.21.1 block loot table to strict MC 26.4.1 Horizon format."""
    out: dict = {"type": obj.get("type", "minecraft:block")}
    new_pools = []
    for pool in obj.get("pools", []):
        if not isinstance(pool, dict):
            continue
        p: dict = {}
        rolls = pool.get("rolls", 1)
        if isinstance(rolls, float) and rolls.is_integer():
            rolls = int(rolls)
        elif isinstance(rolls, dict):
            rolls = {k: int(v) if isinstance(v, float) and v.is_integer() else v for k, v in rolls.items()}
        p["rolls"] = rolls
        # Singular pool-level condition object (MC 26.4.1)
        conds = pool.get("conditions")
        if isinstance(conds, list) and len(conds) == 1 and isinstance(conds[0], dict):
            c = dict(conds[0])
            ctype = c.pop("condition", None)
            if isinstance(ctype, str):
                c["type"] = cc.LOOT_CONDITION_RENAMES.get(ctype, ctype)
                p["condition"] = c
        elif isinstance(conds, list) and len(conds) > 1:
            terms = []
            for item in conds:
                if isinstance(item, dict):
                    c = dict(item)
                    ctype = c.pop("condition", None)
                    if isinstance(ctype, str):
                        c["type"] = cc.LOOT_CONDITION_RENAMES.get(ctype, ctype)
                    terms.append(c)
            if terms:
                p["condition"] = {"type": "minecraft:all_of", "terms": terms}

        new_entries = []
        for entry in pool.get("entries", []):
            if not isinstance(entry, dict):
                continue
            e = {"type": entry.get("type", "minecraft:item")}
            if "name" in entry:
                e["name"] = entry["name"]
            funcs = entry.get("functions") or []
            if isinstance(funcs, list) and funcs:
                kept_mods = []
                for fn in funcs:
                    if not isinstance(fn, dict):
                        continue
                    ftype = fn.get("function", "")
                    if ftype == "minecraft:copy_name":
                        kept_mods.append({
                            "type": "minecraft:copy_components",
                            "include": ["minecraft:custom_name"],
                            "source": fn.get("source", "block_entity"),
                        })
                    elif ftype == "minecraft:copy_components":
                        inc = [c for c in (fn.get("include") or []) if isinstance(c, str) and c.startswith("minecraft:")]
                        if inc:
                            kept_mods.append({
                                "type": "minecraft:copy_components",
                                "include": inc,
                                "source": fn.get("source", "block_entity"),
                            })
                if len(kept_mods) == 1:
                    e["modifier"] = kept_mods[0]
                elif len(kept_mods) > 1:
                    e["modifier"] = {"type": "minecraft:sequence", "modifiers": kept_mods}
            new_entries.append(e)
        p["entries"] = new_entries
        new_pools.append(p)
    out["pools"] = new_pools
    if "random_sequence" in obj:
        out["random_sequence"] = obj["random_sequence"]
    return out


def normalize_advancement_26_4(obj: dict) -> dict:
    """Convert MC 1.21.1 recipe-unlock advancements to MC 26.4.1 (`recipe` -> `recipes`)."""
    out = dict(obj)
    criteria = out.get("criteria")
    if isinstance(criteria, dict):
        new_crit = {}
        for ck, cv in criteria.items():
            if not isinstance(cv, dict):
                new_crit[ck] = cv
                continue
            c = dict(cv)
            if c.get("trigger") == "minecraft:recipe_unlocked" and isinstance(c.get("conditions"), dict):
                cond = dict(c["conditions"])
                if "recipe" in cond and "recipes" not in cond:
                    cond["recipes"] = cond.pop("recipe")
                c["conditions"] = cond
            new_crit[ck] = c
        out["criteria"] = new_crit
    return out


def main() -> None:
    # Clean outputs so repeated builds are strictly deterministic and zero ARR assets remain.
    for sub in (MOD_DIR / "assets", MOD_DIR / "data"):
        if sub.exists():
            shutil.rmtree(sub)
        sub.mkdir(parents=True, exist_ok=True)

    # Keep upstream license notices (MIT code + ARR assets notice) in port root,
    # and bundle NOTICE inside mod/ so cargo-horizon-mod packs it into .hmod.
    copied_lic = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    with zipfile.ZipFile(JAR_PATH) as _zl:
        if "ASSETS_LICENSE_refurbished_furniture" in _zl.namelist():
            dst = PORT_DIR / "UPSTREAM-ASSETS_LICENSE_refurbished_furniture"
            dst.write_bytes(_zl.read("ASSETS_LICENSE_refurbished_furniture"))
            copied_lic.append(dst.name)
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.is_file():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")

    # Emit clean-room model overrides for all 13 `framework:open_model` files.
    override_models = emit_clean_room_models()

    # Emit minimal blocks.json atlas declaration for the extra non-block/item texture directory.
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": f"{NS}:backpack/cabinet"},
            ]
        },
    )

    # Extract MIT-licensed data only: our namespace + minecraft tags + c tags.
    # NEVER extract foreign compat namespaces (carryon, farmersdelight, backpacked).
    data_counts = {"copied": 0, "skipped": 0, "invalid": 0}
    blockstate_props: dict[str, dict[str, list[str]]] = {}
    block_groups: dict[str, list[str]] = {
        "generator": [],
        "appliance": [],
        "storage": [],
        "mailbox": [],
        "device": [],
        "fluid": [],
        "none": [],
    }
    recipe_types: dict[str, int] = {}

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if name.endswith("/"):
                continue

            # Discover all 449 blocks & their exact state properties from jar blockstates
            # (never copy blockstate files — they come from [[jar]])
            if name.startswith(f"assets/{NS}/blockstates/") and name.endswith(".json"):
                bid = name.split("/")[-1][:-5]
                bs_obj = json.loads(z.read(name).decode("utf-8"))
                blockstate_props[bid] = extract_blockstate_props(bs_obj)
                continue

            if not name.startswith("data/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns not in (NS, "minecraft", "c"):
                data_counts["skipped"] += 1
                continue
            if ns == NS and folder == "backpacked":
                data_counts["skipped"] += 1
                continue

            raw = z.read(name)
            dest = MOD_DIR / name
            if name.endswith(".json"):
                try:
                    obj = json.loads(raw.decode("utf-8"))
                except Exception:
                    data_counts["invalid"] += 1
                    continue
                if isinstance(obj, dict):
                    if not cc.should_keep_neoforge_conditions(obj, {"minecraft", NS, "c"}):
                        data_counts["skipped"] += 1
                        continue
                    obj = cc.strip_neoforge_conditions(obj)
                    if folder == "loot_table":
                        obj = normalize_loot_table_26_4(obj)
                    elif folder == "recipe":
                        obj = normalize_recipe(obj)
                        rt = str(obj.get("type", ""))
                        recipe_types[rt] = recipe_types.get(rt, 0) + 1
                    elif folder == "advancement":
                        obj = normalize_advancement_26_4(obj)
                cc.write_json(dest, obj)
                data_counts["copied"] += 1
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
                data_counts["copied"] += 1

    blocks = sorted(blockstate_props.keys())

    # Generate Horizon 26.4.1 block declarations + minimal item model pointer stubs
    item_ids: list[str] = []
    for bid in blocks:
        spec = classify_block(bid)
        block_groups[spec["be_group"]].append(bid)
        has_item = bid not in NO_ITEM_BLOCKS
        state_props, default_state = build_state_properties(
            spec["template"],
            blockstate_props[bid],
            spec.get("default_overrides"),
        )
        decl: dict = {
            "template": spec["template"],
            "item": has_item,
            "properties": {
                "hardness": spec["hardness"],
                "explosion_resistance": spec["resistance"],
                "sounds": spec["sounds"],
                "requires_tool": spec["requires_tool"],
                "occludes": spec["occludes"],
                "light": spec["light"],
            },
        }
        all_valid_props = set(state_props.keys()) | TEMPLATE_NATIVE_PROPS.get(spec["template"], set())
        if state_props:
            decl["state_properties"] = state_props
        if default_state:
            for dk in default_state:
                assert dk in all_valid_props, f"{bid}: default_state key '{dk}' not in {sorted(all_valid_props)}"
            decl["default_state"] = default_state
        if "state_light" in spec:
            sl = spec["state_light"]
            for sk in sl.get("properties", []):
                assert sk in all_valid_props, f"{bid}: state_light property '{sk}' not in {sorted(all_valid_props)}"
            decl["state_light"] = sl
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", decl)
        if has_item:
            full_id = f"{NS}:{bid}"
            item_ids.append(full_id)
            cc.write_item_definition(MOD_DIR, NS, bid)

    # Generate Horizon 26.4.1 standalone item declarations + model pointers
    for iid in sorted(STANDALONE_ITEMS):
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json", STANDALONE_ITEMS[iid])
        item_ids.append(f"{NS}:{iid}")
        cc.write_item_definition(MOD_DIR, NS, iid)

    # Generate creative tab declaration
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "refurbished_furniture.json",
        {
            "title": "itemGroup.refurbished_furniture",
            "icon": f"{NS}:oak_chair",
            "items": sorted(item_ids),
        },
    )

    # Emit mod/src/generated_blocks.rs so Rust registers all 449 blocks cleanly with zero double-attach
    lines = [
        "//! Auto-generated by tools/build_content.py from the ATM10A jar block catalog.",
        "//! Every block appears in EXACTLY ONE group to guarantee no Part is attached twice.",
        "",
    ]
    for const_name, group_key in [
        ("GENERATOR_BLOCKS", "generator"),
        ("APPLIANCE_BLOCKS", "appliance"),
        ("STORAGE_BLOCKS", "storage"),
        ("MAILBOX_BLOCKS", "mailbox"),
        ("DEVICE_BLOCKS", "device"),
        ("FLUID_BLOCKS", "fluid"),
        ("NON_BE_BLOCKS", "none"),
    ]:
        entries = block_groups[group_key]
        lines.append(f"pub const {const_name}: &[&str] = &[")
        for bid in entries:
            lines.append(f'    "{NS}:{bid}",')
        lines.append("];")
        lines.append("")
    lines.append(f"pub const TOTAL_BLOCKS: usize = {len(blocks)};")
    lines.append(f"pub const TOTAL_STANDALONE_ITEMS: usize = {len(STANDALONE_ITEMS)};")
    (MOD_DIR / "src" / "generated_blocks.rs").write_text("\n".join(lines) + "\n", encoding="utf-8")

    # Verify ZERO copyrighted media files exist in mod/assets/
    forbidden = [
        str(p) for p in (MOD_DIR / "assets").rglob("*")
        if p.is_file() and p.suffix.lower() in (".png", ".ogg", ".wav", ".mcmeta", ".ttf", ".otf")
    ]
    if forbidden:
        raise RuntimeError(f"ARR asset violation: found {len(forbidden)} media files in mod/assets/: {forbidden[:5]}")

    print(
        f"[BUILD] licenses={copied_lic} blocks={len(blocks)} items={len(STANDALONE_ITEMS)} "
        f"clean_room_models={override_models} "
        f"groups={{{', '.join(f'{k}:{len(v)}' for k, v in block_groups.items())}}} "
        f"data={data_counts} recipe_types={recipe_types}"
    )


if __name__ == "__main__":
    main()
