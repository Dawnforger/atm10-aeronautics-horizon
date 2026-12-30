#!/usr/bin/env python3
"""Generate mod/assets and mod/data for IntegratedScripting from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license, rubensworks / CyclopsMC).
"""
import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/integratedscripting-1.21.1-neoforge-1.0.27.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "integratedscripting"

# Model parent remaps so the port renders cleanly standalone in Horizon without
# requiring cyclopscore or integrateddynamics to be present.
MODEL_PARENT_REMAPS = {
    "cyclopscore:item/flat": "minecraft:item/generated",
    "integrateddynamics:block/part": "minecraft:block/block",
    "block/block": "minecraft:block/block",
    "block/orientable": "minecraft:block/orientable",
    "item/generated": "minecraft:item/generated",
}

# Recipes referencing integrateddynamics:* items are kept only when integrateddynamics
# is available; we skip unknown-type drying_basin recipes in standalone extraction.
# Note: upstream has 0 recipes that use only vanilla items.
SKIP_RECIPE_TYPES = {
    "integrateddynamics:drying_basin",
    "integrateddynamics:mechanical_drying_basin",
}


def clean_generated() -> None:
    for sub in (MOD_DIR / "assets", MOD_DIR / "data"):
        if sub.exists():
            shutil.rmtree(sub)


def normalize_models() -> int:
    fixed = 0
    models_dir = MOD_DIR / "assets" / NS / "models"
    if not models_dir.exists():
        return 0
    for path in models_dir.rglob("*.json"):
        data = json.loads(path.read_text(encoding="utf-8"))
        changed = False
        parent = data.get("parent")
        if isinstance(parent, str) and parent in MODEL_PARENT_REMAPS:
            data["parent"] = MODEL_PARENT_REMAPS[parent]
            changed = True
        # MC 26.4.1 / Horizon handles translucency via the block template; remove
        # NeoForge-only render_type field to avoid warnings.
        if "render_type" in data:
            data.pop("render_type", None)
            changed = True
        # Ensure models with custom elements declare a particle texture so block
        # break/sprint particles never render as missing magenta/black squares.
        if path.name == "terminal.json":
            textures = data.setdefault("textures", {})
            if "particle" not in textures:
                textures["particle"] = "#front"
                changed = True
        if path.name == "scripting_drive.json":
            textures = data.setdefault("textures", {})
            if "particle" not in textures:
                textures["particle"] = "integratedscripting:block/scripting_drive_side"
                changed = True
        # Remap bare vanilla texture refs to explicit minecraft: namespace.
        textures = data.get("textures")
        if isinstance(textures, dict):
            for k, v in list(textures.items()):
                if v == "block/andesite":
                    textures[k] = "minecraft:block/andesite"
                    changed = True
        if changed:
            cc.write_json(path, data)
            fixed += 1
    return fixed


def normalize_lang() -> None:
    en_us = MOD_DIR / "assets" / NS / "lang" / "en_us.json"
    if not en_us.exists():
        return
    data = json.loads(en_us.read_text(encoding="utf-8"))
    # Upstream declares the terminal as an IntegratedDynamics part (parttype.integratedscripting.terminal_scripting).
    # In Horizon standalone it is also placed as a block/item, so add matching translation keys.
    terminal_name = data.get("parttype.integratedscripting.terminal_scripting", "Scripting Terminal")
    data.setdefault("block.integratedscripting.part_terminal_scripting", terminal_name)
    data.setdefault("item.integratedscripting.part_terminal_scripting", terminal_name)
    data.setdefault("item.integratedscripting.mendesite", data.get("block.integratedscripting.mendesite", "Mendesite"))
    data.setdefault("item.integratedscripting.scripting_drive", data.get("block.integratedscripting.scripting_drive", "Scripting Drive"))
    cc.write_json(en_us, data)


def write_item_definitions() -> None:
    cc.write_item_definition(MOD_DIR, NS, "mendesite", f"{NS}:block/mendesite")
    cc.write_item_definition(MOD_DIR, NS, "scripting_drive", f"{NS}:block/scripting_drive")
    cc.write_item_definition(MOD_DIR, NS, "part_terminal_scripting", f"{NS}:block/part_terminal_scripting")
    cc.write_item_definition(MOD_DIR, NS, "scripting_disk", f"{NS}:item/scripting_disk")


def write_horizon_declarations() -> None:
    h = MOD_DIR / "data" / NS / "horizon"

    # BlockMendesiteConfig: strength(1.5f), SoundType.SNOW, noOcclusion()
    cc.write_json(h / "block" / "mendesite.json", {
        "template": "minecraft:glass",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 1.5,
            "sounds": "minecraft:snow",
            "requires_tool": False,
            "occludes": False,
        },
    })

    # BlockScriptingDriveConfig: strength(2.0f, 5.0f), SoundType.METAL, HORIZONTAL_FACING default north
    cc.write_json(h / "block" / "scripting_drive.json", {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 5.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        },
        "state_properties": {
            "facing": {
                "type": "enum",
                "values": ["north", "south", "west", "east"],
            }
        },
        "default_state": {
            "facing": "north",
        },
    })

    # PartTypeTerminalScripting: standalone orientable panel block (6-way facing matching blockstate)
    cc.write_json(h / "block" / "part_terminal_scripting.json", {
        "template": "minecraft:glass",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 5.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "facing": {
                "type": "enum",
                "values": ["north", "east", "south", "west", "up", "down"],
            }
        },
        "default_state": {
            "facing": "north",
        },
    })

    # ItemScriptingDiskConfig: default Item.Properties (stackable up to 64; assigned disk_id on insert)
    cc.write_json(h / "item" / "scripting_disk.json", {
        "template": "minecraft:paper",
        "max_stack_size": 64,
    })

    # Creative tab matching itemGroup.integratedscripting
    cc.write_json(h / "creative_tab" / "integratedscripting.json", {
        "title": "itemGroup.integratedscripting",
        "icon": f"{NS}:scripting_drive",
        "items": [
            f"{NS}:mendesite",
            f"{NS}:scripting_drive",
            f"{NS}:scripting_disk",
            f"{NS}:part_terminal_scripting",
        ],
    })


def write_loot_tables() -> None:
    """Write MC 26.4.1-schema block loot tables for all 3 declared blocks."""
    loot_dir = MOD_DIR / "data" / NS / "loot_table" / "blocks"

    # mendesite: drops itself (matches upstream; no survives_explosion condition)
    cc.write_json(loot_dir / "mendesite.json", {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": f"{NS}:mendesite",
                    }
                ],
            }
        ],
    })

    # scripting_drive: MC 26.4.1 copy_components modifier + pool condition:{type}
    cc.write_json(loot_dir / "scripting_drive.json", {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": f"{NS}:scripting_drive",
                        "modifier": {
                            "type": "minecraft:copy_components",
                            "include": ["minecraft:custom_name"],
                            "source": "block_entity",
                        },
                    }
                ],
                "condition": {
                    "type": "minecraft:survives_explosion",
                },
            }
        ],
    })

    # part_terminal_scripting: MC 26.4.1 pool condition:{type}
    cc.write_json(loot_dir / "part_terminal_scripting.json", {
        "type": "minecraft:block",
        "pools": [
            {
                "rolls": 1,
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": f"{NS}:part_terminal_scripting",
                    }
                ],
                "condition": {
                    "type": "minecraft:survives_explosion",
                },
            }
        ],
    })


def write_standalone_recipes() -> None:
    """Keep clean fallback recipes? Wait: never invent conflicting balance silently;
    instead write only valid recipes matching upstream where possible, and skip
    recipes whose integrateddynamics:* ingredients are absent in standalone Horizon."""
    # Upstream crafting recipes all require integrateddynamics:* items (variable,
    # variablestore, variable_transformer_input/output, part_display_panel) and
    # mendesite requires integrateddynamics:menril_resin in a drying_basin.
    # Documented in STATUS.json["gaps"] and TESTING.md.
    pass


def normalize_atlases() -> None:
    # Copy assets/minecraft/atlases/blocks.json (permitted by Horizon namespace fence).
    with zipfile.ZipFile(JAR_PATH) as z:
        atlas_path = "assets/minecraft/atlases/blocks.json"
        if atlas_path in z.namelist():
            dest = MOD_DIR / atlas_path
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(z.read(atlas_path))


def main() -> None:
    clean_generated()
    # Extract only Horizon-compatible data folders under our owned namespace.
    # Skip advancements (custom cyclopscore/integrateddynamics triggers) and
    # recipes (all 5 upstream recipes reference integrateddynamics:* types/items).
    counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        [NS],
        convert_loot=True,
        allowed_folders={"loot_table", "info"},
        skip_recipe_types=SKIP_RECIPE_TYPES,
    )
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, [NS])
    models_fixed = normalize_models()
    normalize_lang()
    normalize_atlases()
    write_item_definitions()
    write_horizon_declarations()
    write_loot_tables()
    write_standalone_recipes()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Bundle attribution files inside mod/ so cargo-horizon-mod packs them into the .hmod.
    if (PORT_DIR / "NOTICE").is_file():
        shutil.copy2(PORT_DIR / "NOTICE", MOD_DIR / "NOTICE")
    if licenses:
        lic_dir = MOD_DIR / "data" / NS / "license"
        lic_dir.mkdir(parents=True, exist_ok=True)
        for fname in licenses:
            src = PORT_DIR / fname
            if src.is_file():
                dest_name = fname.lower().replace("upstream-", "")
                shutil.copy2(src, lic_dir / dest_name)
                if (MOD_DIR / fname).is_file():
                    (MOD_DIR / fname).unlink()
    print(f"[PERMISSIVE] data={counts} assets={assets} models_fixed={models_fixed} licenses={licenses}")


if __name__ == "__main__":
    main()
