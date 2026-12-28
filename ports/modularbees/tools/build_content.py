#!/usr/bin/env python3
"""Generate mod/assets and mod/data for ModularBees from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL-3.0, GlodBlock).
- Extracts upstream textures, lang files, tags, recipes, and models from the jar.
- Converts NeoForge `modularbees:connect_model` JSONs to vanilla `minecraft:block/cube`
  or `minecraft:block/cube_bottom_top` models (Horizon 26.4.1 has no custom loader here).
- Generates missing blockstates, item models, Horizon 26.4.1 `items/*.json` definitions,
  declarative `data/modularbees/horizon/{block,item,creative_tab}/` entries, and basic
  block self-drop loot tables (ModularBees generated many of these dynamically in Java).
- Strips `neoforge:conditions` and drops recipes requiring absent mods (`ae2`, `patchouli`).
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ModularBees-1.21.1-3.4-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "modularbees"
NAMESPACES = ["modularbees", "industrialforegoingsouls", "justdirethings", "tiab"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"

# Solid wooden/hive blocks (template: minecraft:oak_planks)
HIVE_BLOCKS = [
    "modular_beehive_core",
    "modular_beehive_part",
    "modular_beehive_alveary",
    "modular_beehive_feeder",
    "modular_beehive_overclocker",
    "modular_treater",
    "modular_export",
    "modular_dragon_hive",
    "modular_beehive_stacker",
    "scented_plank",
    "me_beehive_export",
]

# Solid metal/centrifuge & machine blocks (template: minecraft:iron_block)
CENTRIFUGE_AND_MACHINE_BLOCKS = [
    "modular_centrifuge_core",
    "modular_centrifuge_part",
    "modular_centrifuge_overclocker",
    "modular_centrifuge_export",
    "modular_centrifuge_import",
    "modular_centrifuge_heater",
    "modular_centrifuge_gearbox",
    "bee_extractor",
    "me_centrifuge_export",
    "me_centrifuge_import",
]

ALL_SOLID_BLOCKS = HIVE_BLOCKS + CENTRIFUGE_AND_MACHINE_BLOCKS

# Standalone items with exact durabilities from MBSingletons.class bytecode
ELECTRODES = {
    "electrode_copper": 6000,
    "electrode_iron": 18000,
    "electrode_gold": 14400,
    "electrode_netherite": 30000,
}

PLAIN_ITEMS = [
    "honey_jelly",
    "royal_treat",
    "ender_treat",
    "soul_treat",
]

ALL_ITEMS = list(ELECTRODES.keys()) + ["dragon_breath_bucket"] + PLAIN_ITEMS

# Recipes that reference NeoForge component ingredients we simplify to plain vanilla items
COMPONENT_INGREDIENT_SIMPLIFY = {
    "minecraft:potion": "minecraft:potion",
}


def convert_connect_model(obj: dict) -> dict:
    """Convert a NeoForge `modularbees:connect_model` into a standard vanilla cube model."""
    particle = obj.get("particle", "modularbees:block/beehive_side")
    if "sides" in obj:
        return {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {
                "top": obj.get("top", obj["sides"]),
                "bottom": obj.get("down", obj["sides"]),
                "side": obj["sides"],
                "particle": particle,
            },
        }
    return {
        "parent": "minecraft:block/cube",
        "textures": {
            "north": obj.get("north", particle),
            "south": obj.get("south", obj.get("north", particle)),
            "east": obj.get("east", obj.get("north", particle)),
            "west": obj.get("west", obj.get("north", particle)),
            "up": obj.get("up", particle),
            "down": obj.get("down", particle),
            "particle": particle,
        },
    }


def normalize_recipe(obj: dict) -> dict | None:
    """Strip neoforge:conditions and simplify `neoforge:components` potion ingredients."""
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)
    # Skip recipes requiring AE2 or Patchouli (handled by skipped_cond upstream too)
    if out.get("type") == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        new_ings = []
        for ing in out["ingredients"]:
            if isinstance(ing, dict) and ing.get("type") == "neoforge:components":
                item_id = ing.get("items")
                if isinstance(item_id, str):
                    new_ings.append({"item": COMPONENT_INGREDIENT_SIMPLIFY.get(item_id, item_id)})
                else:
                    return None
            else:
                new_ings.append(ing)
        out["ingredients"] = new_ings
    return out


def clean_generated_dirs() -> None:
    for sub in ("assets", "data"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)
        p.mkdir(parents=True, exist_ok=True)


def write_declarative_content() -> dict[str, int]:
    """Write Horizon 26.4.1 `data/modularbees/horizon/{block,item,creative_tab}` files."""
    counts = {"blocks": 0, "items": 0, "loot_tables": 0, "blockstates": 0, "models": 0, "item_defs": 0}

    # Blocks: Hive + Scented Plank
    for bid in HIVE_BLOCKS:
        props = {
            "hardness": 2.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
        }
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json",
            {"template": "minecraft:oak_planks", "item": True, "properties": props},
        )
        counts["blocks"] += 1

    # Blocks: Centrifuge + Bee Extractor
    for bid in CENTRIFUGE_AND_MACHINE_BLOCKS:
        is_extractor = bid == "bee_extractor"
        props = {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        }
        if is_extractor:
            props["occludes"] = False
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json",
            {"template": "minecraft:iron_block", "item": True, "properties": props},
        )
        counts["blocks"] += 1

    # Fluid source block placeholder (dragon_breath) — no item, non-occluding
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "block" / "dragon_breath.json",
        {
            "template": "minecraft:water",
            "item": False,
            "properties": {"hardness": 100.0, "explosion_resistance": 100.0, "occludes": False, "render_shape": "INVISIBLE"},
        },
    )
    counts["blocks"] += 1

    # Items: Electrodes (exact durabilities from MBSingletons.class)
    for iid, dur in ELECTRODES.items():
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json",
            {
                "template": "minecraft:flint_and_steel",
                "max_stack_size": 1,
                "components": {"minecraft:max_damage": dur},
            },
        )
        counts["items"] += 1

    # Dragon breath bucket
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "item" / "dragon_breath_bucket.json",
        {"template": "minecraft:dragon_breath", "max_stack_size": 1},
    )
    counts["items"] += 1

    # Plain crafting items / treats
    for iid in PLAIN_ITEMS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json",
            {"template": "minecraft:honeycomb", "max_stack_size": 64},
        )
        counts["items"] += 1

    # Creative tab
    tab_items = [f"{NS}:{b}" for b in ALL_SOLID_BLOCKS] + [f"{NS}:{i}" for i in ALL_ITEMS]
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "modularbees.json",
        {"title": "itemGroup.mb", "icon": f"{NS}:modular_beehive_core", "items": tab_items},
    )

    # Missing block model: scented_plank
    scented_model = MOD_DIR / "assets" / NS / "models" / "block" / "scented_plank.json"
    if not scented_model.exists():
        cc.write_json(
            scented_model,
            {"parent": "minecraft:block/cube_all", "textures": {"all": f"{NS}:block/scented_plank"}},
        )
        counts["models"] += 1

    # Missing blockstates + item models + Horizon 26.4.1 item definitions + self-drop loot tables
    for bid in ALL_SOLID_BLOCKS:
        cc.write_json(
            MOD_DIR / "assets" / NS / "blockstates" / f"{bid}.json",
            {"variants": {"": {"model": f"{NS}:block/{bid}"}}},
        )
        counts["blockstates"] += 1

        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{bid}.json",
            {"parent": f"{NS}:block/{bid}"},
        )
        counts["models"] += 1

        cc.write_item_definition(MOD_DIR, NS, bid, f"{NS}:block/{bid}")
        counts["item_defs"] += 1

        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{bid}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "bonus_rolls": 0.0,
                        "conditions": [{"condition": "minecraft:survives_explosion"}],
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
                        "rolls": 1.0,
                    }
                ],
                "random_sequence": f"{NS}:blocks/{bid}",
            },
        )
        counts["loot_tables"] += 1

    for iid in ALL_ITEMS:
        if iid != "dragon_breath_bucket":
            cc.write_json(
                MOD_DIR / "assets" / NS / "models" / "item" / f"{iid}.json",
                {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/{iid}"}},
            )
            counts["models"] += 1
        cc.write_item_definition(MOD_DIR, NS, iid, f"{NS}:item/{iid}")
        counts["item_defs"] += 1

    return counts


def convert_extracted_models() -> int:
    """Convert any extracted `modularbees:connect_model` block models to vanilla cubes."""
    models_dir = MOD_DIR / "assets" / NS / "models" / "block"
    converted = 0
    if models_dir.exists():
        for path in sorted(models_dir.glob("*.json")):
            obj = json.loads(path.read_text(encoding="utf-8"))
            if isinstance(obj, dict) and obj.get("loader") == "modularbees:connect_model":
                cc.write_json(path, convert_connect_model(obj))
                converted += 1
    return converted


def fix_dragon_breath_bucket_model() -> None:
    """Ensure dragon_breath_bucket model doesn't reference NeoForge custom fluid loader."""
    bucket_model = MOD_DIR / "assets" / NS / "models" / "item" / "dragon_breath_bucket.json"
    if bucket_model.exists():
        obj = json.loads(bucket_model.read_text(encoding="utf-8"))
        if isinstance(obj, dict) and obj.get("loader"):
            cc.write_json(
                bucket_model,
                {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/dragon_breath"}},
            )


def process_recipes() -> dict[str, int]:
    """Normalize extracted recipes (strip neoforge:conditions, drop AE2/patchouli, simplify components)."""
    stats = {"kept": 0, "dropped": 0}
    recipe_dir = MOD_DIR / "data" / NS / "recipe"
    if not recipe_dir.exists():
        return stats
    for path in sorted(recipe_dir.rglob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        if not isinstance(obj, dict):
            path.unlink()
            stats["dropped"] += 1
            continue
        # Drop recipes referencing productivebees:bottler / centrifuge? Keep custom modularbees recipes
        norm = normalize_recipe(obj)
        if norm is None:
            path.unlink()
            stats["dropped"] += 1
        else:
            cc.write_json(path, norm)
            stats["kept"] += 1
    return stats


def extract_minecraft_tags() -> int:
    """Extract minecraft mineable tags for ModularBees blocks from jar."""
    copied = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in z.namelist():
            if name.startswith("data/minecraft/tags/block/") and name.endswith(".json"):
                dest = MOD_DIR / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(dest, obj)
                copied += 1
    return copied


def drop_patchouli_and_kubejs() -> None:
    """Remove Patchouli/KubeJS data that Horizon doesn't load."""
    for rel in ("data/modularbees/patchouli_books", "data/modularbees/kubejs", "assets/modularbees/patchouli_books"):
        p = MOD_DIR / rel
        if p.exists():
            shutil.rmtree(p)
    # Remove guide_book model which references patchouli textures
    gb = MOD_DIR / "assets" / NS / "models" / "item" / "guide_book.json"
    if gb.exists():
        gb.unlink()


def fix_c_fluid_tag() -> None:
    """Normalize data/c/tags/fluid/dragon_breath.json to drop missing flowing fluid ref."""
    tag = MOD_DIR / "data" / "c" / "tags" / "fluid" / "dragon_breath.json"
    if tag.exists():
        cc.write_json(tag, {"values": [{"id": "modularbees:dragon_breath", "required": False}]})


def main() -> None:
    assert ASSET_POLICY == "PERMISSIVE_EXTRACT"
    clean_generated_dirs()
    # Extract data with available_namespaces excluding ae2/patchouli so those recipes drop cleanly
    data_counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        NAMESPACES,
        available_namespaces={"minecraft", "modularbees", "productivebees"},
        convert_loot=True,
        allowed_folders={"recipe", "tags", "advancement"},
    )
    asset_count = cc.extract_assets(JAR_PATH, MOD_DIR, [NS])
    drop_patchouli_and_kubejs()
    converted_models = convert_connect_model_count = convert_extracted_models()
    fix_dragon_breath_bucket_model()
    recipe_stats = process_recipes()
    mc_tags = extract_minecraft_tags()
    fix_c_fluid_tag()
    gen_counts = write_declarative_content()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    print(
        f"[PERMISSIVE] data={data_counts} assets={asset_count} "
        f"converted_connect_models={convert_connect_model_count} "
        f"recipes={recipe_stats} mc_tags={mc_tags} gen={gen_counts} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
