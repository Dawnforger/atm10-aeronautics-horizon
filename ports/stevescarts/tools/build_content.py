#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and item-model definitions for StevesCarts2.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, blockstates, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local jar as a client-only [[jar]] layer via `use-jar --take assets/stevescarts`.
- Emits clean-room Horizon 26.4.1 registry declarations (data/stevescarts/horizon/*), self-drop loot
  tables, minecraft block tags, normalized 26.4.1 recipes under data/stevescarts/recipe/, and
  minimal MC 26.4.1 assets/stevescarts/items/*.json definitions pointing at stevescarts:item/<id>.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/stevescarts-1.21-1.2.18-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# Exact 30 blocks registered by vswe.stevescarts.init.ModBlocks
CORE_MACHINE_BLOCKS = [
    "blockcartassembler",
    "blockcargomanager",
    "blockliquidmanager",
    "blockdistributor",
    "blockactivator",
]

RAIL_BLOCKS = [
    "blockjunction",
    "blockadvdetector",
]

STORAGE_METAL_BLOCKS = [
    "reinforced_metal",
    "galgadorian_metal",
    "enhanced_galgadorian_metal",
]

UPGRADE_BLOCKS = [
    "upgrade_batteries",
    "upgrade_power_crystal",
    "upgrade_module_knowledge",
    "upgrade_industrial_espionage",
    "upgrade_experienced_assembler",
    "upgrade_new_era",
    "upgrade_cotwo_friendly",
    "upgrade_generic_engine",
    "upgrade_module_input",
    "upgrade_production_line",
    "upgrade_cart_deployer",
    "upgrade_cart_modifier",
    "upgrade_cart_crane",
    "upgrade_redstone_control",
    "upgrade_creative_mode",
    "upgrade_quick_demolisher",
    "upgrade_entropy",
    "upgrade_manager_bridge",
    "upgrade_thermal_engine",
    "upgrade_solar_panel",
]

ALL_BLOCKS = CORE_MACHINE_BLOCKS + RAIL_BLOCKS + STORAGE_METAL_BLOCKS + UPGRADE_BLOCKS


def normalize_ingredient(ing: object) -> object:
    """Convert a 1.21.1 recipe ingredient object to MC 26.4.1 string/list form."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, list):
        return [normalize_ingredient(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            tag = ing["tag"]
            if ":" not in tag:
                tag = f"minecraft:{tag}"
            return f"#{tag}"
    return ing


def normalize_recipe(obj: dict) -> dict:
    """Normalize a 1.21.1 recipe JSON dict to Horizon / MC 26.4.1 format."""
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)
    rtype = out.get("type", "")
    if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        out["key"] = {k: normalize_ingredient(v) for k, v in out["key"].items()}
    elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        out["ingredients"] = [normalize_ingredient(v) for v in out["ingredients"]]
    elif rtype in ("minecraft:smelting", "minecraft:blasting", "minecraft:smoking", "minecraft:campfire_cooking"):
        if "ingredient" in out:
            out["ingredient"] = normalize_ingredient(out["ingredient"])
    elif rtype == "minecraft:smithing_transform":
        for k in ("template", "base", "addition"):
            if k in out:
                out[k] = normalize_ingredient(out[k])
    return out


def discover_item_ids(jar_path: Path) -> tuple[list[str], list[str]]:
    """Discover exact module_* and component_* item IDs from the jar metadata."""
    modules: list[str] = []
    components: list[str] = []
    with zipfile.ZipFile(jar_path) as z:
        for name in sorted(z.namelist()):
            if name.startswith("assets/stevescarts/models/item/") and name.endswith(".json"):
                stem = name.split("/")[-1][:-5]
                if stem.startswith("module_"):
                    modules.append(stem)
                elif stem.startswith("component_"):
                    components.append(stem)
    return modules, components


def clean_generated_dirs() -> None:
    """Clear generated mod/data and mod/assets directories to stay deterministic."""
    for sub in ("data", "assets"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def write_blocks() -> None:
    for b in CORE_MACHINE_BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / "stevescarts" / "horizon" / "block" / f"{b}.json",
            {
                "template": "minecraft:stone",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 2.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
            },
        )

    for b in UPGRADE_BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / "stevescarts" / "horizon" / "block" / f"{b}.json",
            {
                "template": "minecraft:stone",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 2.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                    "occludes": False,
                },
            },
        )

    for b in STORAGE_METAL_BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / "stevescarts" / "horizon" / "block" / f"{b}.json",
            {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 2.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
            },
        )

    for b in RAIL_BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / "stevescarts" / "horizon" / "block" / f"{b}.json",
            {
                "template": "minecraft:rail",
                "item": True,
                "properties": {
                    "hardness": 0.7,
                    "explosion_resistance": 0.7,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": False,
                    "occludes": False,
                },
            },
        )


def write_items(modules: list[str], components: list[str]) -> list[str]:
    standalone = ["modularcart"] + modules + components
    for item_id in standalone:
        template = "minecraft:minecart" if item_id == "modularcart" else "minecraft:iron_ingot"
        cc.write_json(
            MOD_DIR / "data" / "stevescarts" / "horizon" / "item" / f"{item_id}.json",
            {"template": template},
        )
    return standalone


def write_item_model_defs(all_item_ids: list[str]) -> None:
    """Emit minimal clean-room MC 26.4.1 item definitions (no upstream assets copied)."""
    for item_id in all_item_ids:
        cc.write_item_definition(MOD_DIR, "stevescarts", item_id, f"stevescarts:item/{item_id}")


def write_creative_tab(all_item_ids: list[str]) -> None:
    cc.write_json(
        MOD_DIR / "data" / "stevescarts" / "horizon" / "creative_tab" / "stevescarts.json",
        {
            "title": "itemGroup.stevescarts.main",
            "icon": "stevescarts:modularcart",
            "items": [f"stevescarts:{i}" for i in all_item_ids],
        },
    )


def write_loot_tables() -> None:
    for b in ALL_BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / "stevescarts" / "loot_table" / "blocks" / f"{b}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1.0,
                        "bonus_rolls": 0.0,
                        "conditions": [{"condition": "minecraft:survives_explosion"}],
                        "entries": [{"type": "minecraft:item", "name": f"stevescarts:{b}"}],
                    }
                ],
                "random_sequence": f"stevescarts:blocks/{b}",
            },
        )


def write_tags() -> None:
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"values": [f"stevescarts:{b}" for b in ALL_BLOCKS]},
    )
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "rails.json",
        {"values": [f"stevescarts:{b}" for b in RAIL_BLOCKS]},
    )
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "beacon_base_blocks.json",
        {"values": [f"stevescarts:{b}" for b in STORAGE_METAL_BLOCKS]},
    )


def write_recipes(jar_path: Path, valid_items: set[str]) -> int:
    """Emit MC 26.4.1 normalized recipe graphs strictly under data/stevescarts/recipe/."""
    written = 0
    with zipfile.ZipFile(jar_path) as z:
        for name in sorted(z.namelist()):
            if not name.endswith(".json"):
                continue
            if name.startswith("data/stevescarts/recipe/"):
                rel = name[len("data/stevescarts/recipe/"):]
            elif name.startswith("data/minecraft/recipe/"):
                # Never emit under data/minecraft/recipe/ to avoid namespace collisions.
                rel = "module/" + name[len("data/minecraft/recipe/"):]
            else:
                continue
            raw = z.read(name).decode("utf-8")
            obj = json.loads(raw)
            if not isinstance(obj, dict):
                continue
            result_id = obj.get("result", {}).get("id", "")
            if result_id.startswith("stevescarts:") and result_id.split(":", 1)[1] not in valid_items:
                continue
            norm = normalize_recipe(obj)
            cc.write_json(MOD_DIR / "data" / "stevescarts" / "recipe" / rel, norm)
            written += 1
    return written


def ensure_manifest_and_jar_layer() -> None:
    """Wire client-only [[jar]] asset layer via cargo-horizon-mod use-jar."""
    manifest_path = MOD_DIR / "horizon-mod.toml"
    text = manifest_path.read_text(encoding="utf-8")
    if 'namespaces = ["stevescarts"]\n' in text:
        text = text.replace('namespaces = ["stevescarts"]\n', "")
        manifest_path.write_text(text, encoding="utf-8")
    if "[[jar]]" not in manifest_path.read_text(encoding="utf-8"):
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/stevescarts"])
        print("[ARR_USE_JAR] Wired client-only [[jar]] take=[assets/stevescarts]")
    else:
        print("[ARR_USE_JAR] [[jar]] already wired in horizon-mod.toml")


def main() -> None:
    clean_generated_dirs()
    modules, components = discover_item_ids(JAR_PATH)
    write_blocks()
    standalone = write_items(modules, components)
    all_item_ids = ALL_BLOCKS + standalone
    write_item_model_defs(all_item_ids)
    write_creative_tab(all_item_ids)
    write_loot_tables()
    write_tags()
    recipes = write_recipes(JAR_PATH, set(all_item_ids))
    ensure_manifest_and_jar_layer()
    print(
        f"[ARR_USE_JAR] blocks={len(ALL_BLOCKS)} standalone_items={len(standalone)} "
        f"(modules={len(modules)}, components={len(components)}) "
        f"item_defs={len(all_item_ids)} loot={len(ALL_BLOCKS)} recipes={recipes}"
    )


if __name__ == "__main__":
    main()
