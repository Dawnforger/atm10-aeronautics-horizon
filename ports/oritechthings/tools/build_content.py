#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content declarations for Oritech Things.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, blockstates, or lang files into
  mod/assets/ or the .hmod.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar` with
  `--take assets/oritechthings` (client-only passive asset layer; servers and
  headless runs do not fetch it).
- Writes 100% clean-room Horizon registry declarations (`data/oritechthings/horizon/`),
  clean-room block/entity loot tables, clean-room tags, and self-contained recipes.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/oritechthings-0.0.48.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "oritechthings"

TIERED_ADDON_TYPES = [
    "speed",
    "efficiency",
    "efficient_speed",
    "processing",
    "acceptor",
    "capacitor",
]
TIERS = list(range(2, 10))


def all_addon_block_ids() -> list[str]:
    ids = [f"addon_block_{kind}_tier_{tier}" for kind in TIERED_ADDON_TYPES for tier in TIERS]
    ids.append("addon_block_cross_dimensional")
    return sorted(ids)


def all_block_ids() -> list[str]:
    ids = all_addon_block_ids()
    ids.extend([
        "accelerator_magnetic_field",
        "infested_amethyst_block",
        "particle_accelerator_speed_sensor",
    ])
    return sorted(ids)


STANDALONE_ITEMS = [
    "advanced_target_designator",
    "amethyst_fish_spawn_egg",
    "frame_placer",
]


def clean_generated_dirs() -> None:
    """Ensure mod/assets/ stays empty (ARR) and regenerate mod/data/ cleanly."""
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

    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    data_dir.mkdir(parents=True, exist_ok=True)


def write_blocks() -> int:
    count = 0
    for block_id in all_block_ids():
        if block_id == "infested_amethyst_block":
            spec = {
                "template": "minecraft:amethyst_block",
                "item": True,
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 1.5,
                    "sounds": "minecraft:amethyst_block",
                    "requires_tool": True,
                },
            }
        elif block_id in ("accelerator_magnetic_field", "particle_accelerator_speed_sensor"):
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
            }
        else:
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 2.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
            }
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", spec)
        count += 1
    return count


def write_items() -> int:
    items = {
        "advanced_target_designator": {"template": "minecraft:compass"},
        "frame_placer": {"template": "minecraft:iron_shovel"},
        # Use a plain non-egg template and handle spawning via ItemPart so it spawns
        # oritechthings:amethyst_fish rather than vanilla minecraft:silverfish.
        "amethyst_fish_spawn_egg": {"template": "minecraft:amethyst_shard"},
    }
    for item_id, spec in items.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json", spec)
    return len(items)


def write_entity_types() -> int:
    # Matches AmethystFishEntity.createAttributes():
    # max_health=8.0, movement_speed=0.2, follow_range=24.0, attack_damage=1.0
    # (water_movement_efficiency omitted if silverfish template lacks it)
    spec = {
        "template": "minecraft:silverfish",
        "width": 0.4,
        "height": 0.3,
        "attributes": {
            "minecraft:max_health": 8.0,
            "minecraft:movement_speed": 0.2,
            "minecraft:follow_range": 24.0,
            "minecraft:attack_damage": 1.0,
        },
    }
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "entity_type" / "amethyst_fish.json", spec)
    return 1


def write_creative_tab() -> None:
    items = [f"{NS}:{item_id}" for item_id in STANDALONE_ITEMS]
    items.extend(f"{NS}:{block_id}" for block_id in all_block_ids())
    spec = {
        "title": "Oritech Things",
        "icon": f"{NS}:addon_block_speed_tier_9",
        "items": items,
    }
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "main.json", spec)


def write_loot_tables() -> int:
    count = 0
    for block_id in all_block_ids():
        drop_id = "minecraft:amethyst_block" if block_id == "infested_amethyst_block" else f"{NS}:{block_id}"
        table = {
            "type": "minecraft:block",
            "pools": [
                {
                    "bonus_rolls": 0.0,
                    "conditions": [{"condition": "minecraft:survives_explosion"}],
                    "entries": [{"type": "minecraft:item", "name": drop_id}],
                    "rolls": 1.0,
                }
            ],
            "random_sequence": f"{NS}:blocks/{block_id}",
        }
        cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{block_id}.json", table)
        count += 1

    # Entity loot table for amethyst_fish (omits oritech:fluxite until parent `oritech` mod is loaded).
    entity_table = {
        "type": "minecraft:entity",
        "pools": [
            {
                "bonus_rolls": 0.0,
                "entries": [
                    {
                        "type": "minecraft:item",
                        "conditions": [{"chance": 0.5, "condition": "minecraft:random_chance"}],
                        "functions": [
                            {
                                "add": False,
                                "count": {"type": "minecraft:uniform", "max": 1.0, "min": 0.0},
                                "function": "minecraft:set_count",
                            },
                            {
                                "count": {"type": "minecraft:uniform", "max": 1.0, "min": 0.0},
                                "enchantment": "minecraft:looting",
                                "function": "minecraft:enchanted_count_increase",
                            },
                        ],
                        "name": "minecraft:amethyst_shard",
                    }
                ],
                "rolls": 1.0,
            },
            {
                "bonus_rolls": 0.0,
                "conditions": [{"condition": "minecraft:killed_by_player"}],
                "entries": [
                    {
                        "type": "minecraft:item",
                        "conditions": [{"chance": 0.2, "condition": "minecraft:random_chance"}],
                        "functions": [
                            {
                                "add": False,
                                "count": {"type": "minecraft:uniform", "max": 1.0, "min": -3.0},
                                "function": "minecraft:set_count",
                            }
                        ],
                        "name": "minecraft:amethyst_block",
                    }
                ],
                "rolls": 1.0,
            },
            {
                "bonus_rolls": 0.0,
                "conditions": [{"condition": "minecraft:killed_by_player"}],
                "entries": [
                    {
                        "type": "minecraft:item",
                        "conditions": [{"chance": 0.1, "condition": "minecraft:random_chance"}],
                        "functions": [
                            {
                                "add": False,
                                "count": {"type": "minecraft:uniform", "max": 1.0, "min": -5.0},
                                "function": "minecraft:set_count",
                            }
                        ],
                        "name": "minecraft:budding_amethyst",
                    }
                ],
                "rolls": 1.0,
            },
        ],
        "random_sequence": f"{NS}:entities/amethyst_fish",
    }
    cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "entities" / "amethyst_fish.json", entity_table)
    count += 1
    return count


def write_tags() -> int:
    addons = [f"{NS}:{bid}" for bid in all_addon_block_ids()]
    accelerator = [
        f"{NS}:accelerator_magnetic_field",
        f"{NS}:particle_accelerator_speed_sensor",
    ]
    tag_map: dict[str, list[str]] = {
        "addons": addons,
        "particle_accelerator": accelerator,
    }
    for kind in TIERED_ADDON_TYPES:
        tag_map[f"tiered_addon_{kind}"] = [f"{NS}:addon_block_{kind}_tier_{tier}" for tier in TIERS]

    count = 0
    for registry in ("block", "item"):
        for tag_name, values in tag_map.items():
            cc.write_json(
                MOD_DIR / "data" / NS / "tags" / registry / f"{tag_name}.json",
                {"replace": False, "values": values},
            )
            count += 1

    # Vanilla mineable tag so all blocks break properly with pickaxes.
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {
            "replace": False,
            "values": [
                f"#{NS}:addons",
                f"{NS}:particle_accelerator_speed_sensor",
                f"{NS}:accelerator_magnetic_field",
                f"{NS}:infested_amethyst_block",
            ],
        },
    )
    count += 1
    return count


def write_standalone_recipes() -> int:
    # Only emit self-contained recipes that do not depend on unloaded parent `oritech` items.
    clear_recipe = {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": [f"{NS}:advanced_target_designator"],
        "result": {
            "count": 1,
            "id": f"{NS}:advanced_target_designator",
        },
    }
    cc.write_json(MOD_DIR / "data" / NS / "recipe" / "advanced_target_designator_clear.json", clear_recipe)
    return 1


def wire_client_jar_layer() -> None:
    """Wire upstream jar as a client-only [[jar]] layer if not already listed."""
    manifest_path = MOD_DIR / "horizon-mod.toml"
    manifest_text = manifest_path.read_text(encoding="utf-8")
    if "[[jar]]" in manifest_text:
        print("[ARR] [[jar]] already wired in horizon-mod.toml")
        return
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar missing at {JAR_PATH}; skipping use-jar")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[f"assets/{NS}"])
    print(f"[ARR] Wired client-only [[jar]] layer taking assets/{NS} from {JAR_PATH.name}")


def main() -> None:
    clean_generated_dirs()
    blocks = write_blocks()
    items = write_items()
    entities = write_entity_types()
    write_creative_tab()
    loot = write_loot_tables()
    tags = write_tags()
    recipes = write_standalone_recipes()
    wire_client_jar_layer()
    print(
        f"[ARR_USE_JAR] blocks={blocks} items={items} entities={entities} "
        f"loot_tables={loot} tags={tags} recipes={recipes} copied_assets=0"
    )


if __name__ == "__main__":
    main()
