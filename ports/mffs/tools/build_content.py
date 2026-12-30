#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and item-model pointer definitions for MFFS.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, blockstates, sounds, or lang files into mod/assets/ or .hmod.
- Client visuals come from the player's verified local mffs-5.4.44.jar via `[[jar]]` `take = ["assets/mffs"]`
  in horizon-mod.toml (client-only: headless/dedicated servers never need the jar).
- Generates clean-room Horizon 26.4.1 `assets/mffs/items/<id>.json` model pointer JSONs referencing
  `mffs:item/<id>` (zero upstream asset bytes).
- Generates clean-room Horizon 26.4.1 `data/mffs/horizon/{block,item,creative_tab}/*.json`,
  26.4.1 loot tables, damage type, tags, and converted crafting/smelting recipes.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mffs-5.4.44.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "mffs"

# Horizon block declarations (real vanilla block IDs for `sounds`, never sound-group names).
BLOCKS = {
    "projector": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "occludes": False,
        },
        "state_properties": {
            "active": {"type": "boolean"},
        },
        "default_state": {"active": "false"},
    },
    "coercion_deriver": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "occludes": False,
        },
        "state_properties": {
            "active": {"type": "boolean"},
        },
        "default_state": {"active": "false"},
    },
    "fortron_capacitor": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "occludes": False,
        },
        "state_properties": {
            "active": {"type": "boolean"},
        },
        "default_state": {"active": "false"},
    },
    "biometric_identifier": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "occludes": False,
        },
        "state_properties": {
            "active": {"type": "boolean"},
            "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
        },
        "default_state": {"active": "false", "facing": "north"},
    },
    "interdiction_matrix": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "occludes": False,
        },
        "state_properties": {
            "active": {"type": "boolean"},
        },
        "default_state": {"active": "false"},
    },
    "force_field": {
        "template": "minecraft:glass",
        "item": False,
        "properties": {
            "hardness": -1.0,
            "explosion_resistance": 3600000.0,
            "sounds": "minecraft:glass",
            "requires_tool": False,
            "occludes": False,
        },
    },
}

# Non-block items: id -> max_stack_size
ITEMS = {
    "remote_controller": 1,
    "focus_matrix": 64,
    "cube_mode": 1,
    "sphere_mode": 1,
    "tube_mode": 1,
    "pyramid_mode": 1,
    "cylinder_mode": 1,
    "custom_mode": 1,
    "translation_module": 64,
    "scale_module": 64,
    "rotation_module": 64,
    "speed_module": 64,
    "capacity_module": 64,
    "fusion_module": 1,
    "dome_module": 1,
    "camouflage_module": 1,
    "disintegration_module": 64,
    "shock_module": 64,
    "glow_module": 64,
    "sponge_module": 1,
    "stabilization_module": 1,
    "collection_module": 64,
    "inverter_module": 1,
    "silence_module": 1,
    "reinforcement_module": 64,
    "warn_module": 64,
    "block_access_module": 1,
    "block_alter_module": 1,
    "anti_friendly_module": 1,
    "anti_hostile_module": 1,
    "anti_personnel_module": 1,
    "anti_spawn_module": 1,
    "confiscation_module": 1,
    "blank_card": 64,
    "id_card": 1,
    "infinite_power_card": 1,
    "frequency_card": 1,
    "steel_compound": 64,
    "steel_ingot": 64,
    "battery": 1,
}

# Resolve NeoForge common `c:*` tags to vanilla items/tags for standalone Horizon compatibility.
# (`c:ingots/steel` stays as `#c:ingots/steel` and we emit `data/c/tags/item/ingots/steel.json`.)
TAG_FALLBACKS = {
    "c:chests/wooden": "minecraft:chest",
    "c:dusts/redstone": "minecraft:redstone",
    "c:gems/diamond": "minecraft:diamond_block",
    "c:ingots/copper": "minecraft:copper_ingot",
    "c:ingots/gold": "minecraft:gold_ingot",
    "c:ingots/iron": "minecraft:iron_ingot",
    "c:leathers": "minecraft:leather",
    "c:slimeballs": "minecraft:slime_ball",
    "c:storage_blocks/gold": "minecraft:gold_block",
    "c:storage_blocks/iron": "minecraft:iron_block",
    "c:storage_blocks/lapis": "minecraft:lapis_block",
}

BLOCK_ITEMS = [b for b, spec in BLOCKS.items() if spec["item"]]
ALL_ITEM_IDS = BLOCK_ITEMS + list(ITEMS.keys())


def convert_ingredient_26(ing: object) -> str | list[str]:
    """Convert a 1.21.1 ingredient object to Horizon 26.4.1 flat string form."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, list):
        return [convert_ingredient_26(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing:
            return str(ing["item"])
        if "tag" in ing:
            tag = str(ing["tag"])
            if tag in TAG_FALLBACKS:
                return TAG_FALLBACKS[tag]
            return f"#{tag}"
    raise ValueError(f"Unsupported ingredient: {ing!r}")


def convert_recipe_26(obj: dict) -> dict | None:
    """Convert a 1.21.1 vanilla-typed recipe JSON to Horizon 26.4.1 format."""
    if not cc.should_keep_neoforge_conditions(obj, {"minecraft", NS, "c"}):
        return None
    obj = cc.strip_neoforge_conditions(obj)
    rtype = obj.get("type", "")
    if rtype == "minecraft:crafting_shaped":
        key_out = {k: convert_ingredient_26(v) for k, v in obj["key"].items()}
        out = {
            "type": rtype,
            "category": obj.get("category", "misc"),
            "pattern": obj["pattern"],
            "key": key_out,
            "result": obj["result"],
        }
        return out
    if rtype == "minecraft:crafting_shapeless":
        return {
            "type": rtype,
            "category": obj.get("category", "misc"),
            "ingredients": [convert_ingredient_26(v) for v in obj["ingredients"]],
            "result": obj["result"],
        }
    if rtype in ("minecraft:smelting", "minecraft:blasting", "minecraft:smoking"):
        return {
            "type": rtype,
            "category": obj.get("category", "misc"),
            "ingredient": convert_ingredient_26(obj["ingredient"]),
            "result": obj["result"],
            "experience": obj.get("experience", 0.5),
            "cookingtime": obj.get("cookingtime", 200),
        }
    return None


def clean_generated_dirs() -> None:
    for rel in (
        "assets/mffs/items",
        "assets/mffs/models",
        "assets/minecraft/atlases",
        "data/mffs",
        "data/minecraft",
        "data/c",
        "data/neoforge",
        "data/oracle_index",
    ):
        p = MOD_DIR / rel
        if p.exists():
            shutil.rmtree(p)


def make_biometric_model(texture: str) -> dict:
    """Clean-room vanilla MC 26.4.1 console model replacing neoforge:composite.

    Uses standard `[0, 16]` UVs pointing at `mffs:model/biometric_identifier_{off,on}`
    from the player's verified local jar (zero upstream model or texture bytes copied).
    """
    body_faces = {
        "north": {"uv": [2, 8.75, 4, 9.5], "texture": "#0"},
        "east": {"uv": [0, 8.75, 2, 9.5], "texture": "#0"},
        "south": {"uv": [6, 8.75, 8, 9.5], "texture": "#0"},
        "west": {"uv": [4, 8.75, 6, 9.5], "texture": "#0"},
        "up": {"uv": [4, 8.75, 2, 4.75], "texture": "#0"},
        "down": {"uv": [6, 4.75, 4, 8.75], "texture": "#0"},
    }
    deck_faces = {
        "north": {"uv": [2, 4, 4, 4.75], "texture": "#0"},
        "east": {"uv": [0, 4, 2, 4.75], "texture": "#0"},
        "south": {"uv": [6, 4, 8, 4.75], "texture": "#0"},
        "west": {"uv": [4, 4, 6, 4.75], "texture": "#0"},
        "up": {"uv": [4, 4, 2, 0], "texture": "#0"},
        "down": {"uv": [6, 0, 4, 4], "texture": "#0"},
    }
    pillar_faces = {
        "north": {"uv": [0.5, 5.75, 1, 7], "texture": "#0"},
        "east": {"uv": [0, 5.75, 0.5, 7], "texture": "#0"},
        "south": {"uv": [1.5, 5.75, 2, 7], "texture": "#0"},
        "west": {"uv": [1, 5.75, 1.5, 7], "texture": "#0"},
        "up": {"uv": [1, 5.75, 0.5, 4.75], "texture": "#0"},
        "down": {"uv": [1.5, 4.75, 1, 5.75], "texture": "#0"},
    }
    frame_faces = {
        "north": {"uv": [6.125, 0.25, 7.125, 0.5], "texture": "#0"},
        "east": {"uv": [6, 0.25, 6.125, 0.5], "texture": "#0"},
        "south": {"uv": [7.25, 0.25, 8.25, 0.5], "texture": "#0"},
        "west": {"uv": [7.125, 0.25, 7.25, 0.5], "texture": "#0"},
        "up": {"uv": [7.125, 0.25, 6.125, 0], "texture": "#0"},
        "down": {"uv": [8.125, 0, 7.125, 0.25], "texture": "#0"},
    }
    screen_faces = {
        "north": {"uv": [9.25, 2.5, 10.5, 4], "texture": "#0"},
        "east": {"uv": [8, 2.5, 9.25, 4], "texture": "#0"},
        "south": {"uv": [11.75, 2.5, 13, 4], "texture": "#0"},
        "west": {"uv": [10.5, 2.5, 11.75, 4], "texture": "#0"},
        "up": {"uv": [10.5, 2.5, 9.25, 0], "texture": "#0"},
        "down": {"uv": [11.75, 0, 10.5, 2.5], "texture": "#0"},
    }
    return {
        "parent": "minecraft:block/block",
        "texture_size": [128, 64],
        "textures": {
            "0": texture,
            "particle": texture,
        },
        "elements": [
            {"from": [0, 0, 0], "to": [16, 3, 16], "faces": body_faces},
            {"from": [1.5, 3, 1.5], "to": [14.5, 5, 14.5], "faces": body_faces},
            {"from": [0, 5, 0], "to": [16, 8, 16], "faces": deck_faces},
            {"from": [0, 8, 12], "to": [4, 13, 16], "faces": pillar_faces},
            {"from": [12, 8, 12], "to": [16, 13, 16], "faces": pillar_faces},
            {"from": [4, 12, 12], "to": [12, 13, 13], "faces": frame_faces},
            {
                "from": [2.5, 8, 3.5],
                "to": [13.5, 12.5, 11.5],
                "rotation": {"angle": -22.5, "axis": "x", "origin": [8, 8, 12]},
                "faces": screen_faces,
            },
        ],
    }


def write_clean_room_asset_overrides() -> None:
    """Override upstream NeoForge/custom-loader models and atlas JSON with vanilla 26.4.1 JSON."""
    # Replace `loader: "mffs:force_field"` with plain inheritance of `force_field_default`.
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "force_field.json",
        {"parent": f"{NS}:block/force_field_default"},
    )
    # Replace `loader: "neoforge:composite"` on Biometric Identifier (both states + item parent).
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "biometric_identifier.json",
        make_biometric_model(f"{NS}:model/biometric_identifier_off"),
    )
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "biometric_identifier_active.json",
        make_biometric_model(f"{NS}:model/biometric_identifier_on"),
    )
    # Replace `neoforge:namespaced_directory` atlas source with vanilla `minecraft:single` entries.
    model_sprites = [
        "biometric_identifier_off",
        "biometric_identifier_on",
        "coercion_deriver_off",
        "coercion_deriver_on",
        "force_cube",
        "fortron_capacitor_off",
        "fortron_capacitor_on",
        "holo_screen",
        "noise",
        "projector_off",
        "projector_on",
    ]
    sources = [{"type": "minecraft:single", "resource": f"{NS}:model/{name}"} for name in model_sprites]
    sources.append({"type": "minecraft:single", "resource": f"{NS}:fluid/fortron"})
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": sources},
    )


def write_registries() -> None:
    # Blocks
    for block_id, spec in BLOCKS.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", spec)

    # Items
    for item_id, stack_size in ITEMS.items():
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json",
            {"template": "minecraft:iron_ingot", "max_stack_size": stack_size},
        )

    # Creative tab
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "mffs.json",
        {
            "title": "Modular Force Field System",
            "icon": f"{NS}:projector",
            "items": [f"{NS}:{item_id}" for item_id in ALL_ITEM_IDS],
        },
    )

    # Clean-room 26.4.1 item model pointer definitions (ZERO upstream asset bytes copied;
    # target models live in the player's local verified jar via [[jar]] take = ["assets/mffs"]).
    for item_id in ALL_ITEM_IDS:
        cc.write_item_definition(MOD_DIR, NS, item_id, f"{NS}:item/{item_id}")

    write_clean_room_asset_overrides()


def write_gameplay_data() -> int:
    # Damage type
    cc.write_json(
        MOD_DIR / "data" / NS / "damage_type" / "field_shock.json",
        {
            "exhaustion": 0.1,
            "message_id": "mffs.field_shock",
            "scaling": "when_caused_by_living_non_player",
        },
    )

    # Block loot tables (Horizon 26.4.1 format: singular `condition` with `type`).
    # Container/module drops are handled cleanly in Rust on block break (no broken `mffs:content` dynamic entry).
    for block_id in BLOCK_ITEMS:
        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{block_id}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{block_id}"}],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{block_id}",
            },
        )

    # Tags (only mffs, minecraft, c — never neoforge/foreign compat namespaces)
    cc.write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "ingots" / "steel.json",
        {"values": [f"{NS}:steel_ingot"]},
    )
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "fortron_fuel.json",
        {"values": ["minecraft:lapis_lazuli", "minecraft:quartz"]},
    )
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "block" / "forcefield_replaceable.json",
        {
            "values": [
                "minecraft:snow",
                "minecraft:vine",
                "minecraft:short_grass",
                "minecraft:dead_bush",
                "minecraft:glow_lichen",
                "minecraft:seagrass",
                "minecraft:tall_seagrass",
                "minecraft:tall_grass",
                "minecraft:kelp",
                "minecraft:kelp_plant",
            ]
        },
    )
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"values": [f"{NS}:{b}" for b in BLOCK_ITEMS]},
    )
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "needs_iron_tool.json",
        {"values": [f"{NS}:{b}" for b in BLOCK_ITEMS]},
    )
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "damage_type" / "bypasses_armor.json",
        {"values": [{"id": f"{NS}:field_shock", "required": False}]},
    )

    # Convert crafting/smelting recipes from MIT-licensed code/data jar (never touching assets/).
    recipes_written = 0
    if JAR_PATH.exists():
        with zipfile.ZipFile(JAR_PATH) as z:
            for name in sorted(z.namelist()):
                if not name.startswith("data/mffs/recipe/") or not name.endswith(".json"):
                    continue
                raw = json.loads(z.read(name).decode("utf-8"))
                converted = convert_recipe_26(raw)
                if converted is None:
                    continue
                # Ensure result ID is one of our registered items
                res_id = converted.get("result", {}).get("id", "")
                if not res_id.startswith(f"{NS}:") or res_id.split(":", 1)[1] not in ALL_ITEM_IDS:
                    continue
                rel = name.replace("data/mffs/recipe/", "")
                cc.write_json(MOD_DIR / "data" / NS / "recipe" / rel, converted)
                recipes_written += 1
    return recipes_written


def main() -> None:
    clean_generated_dirs()
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.is_file():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")
    write_registries()
    recipes_written = write_gameplay_data()
    print(
        f"[ARR_USE_JAR] blocks={len(BLOCKS)} items={len(ITEMS)} "
        f"item_pointers={len(ALL_ITEM_IDS)} recipes={recipes_written} "
        f"(zero upstream assets copied; visuals via [[jar]] take=['assets/mffs'])"
    )


if __name__ == "__main__":
    main()
