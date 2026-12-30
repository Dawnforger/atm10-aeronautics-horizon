#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and item-definition wrappers for Energy Meter.

Asset policy: ARR_USE_JAR
Upstream textures, models, blockstates, and lang files are NEVER copied into mod/assets/.
They are layered at client runtime from the player's local jar via `[[jar]]` (`take = ["assets/energymeter"]`).
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

DIRECTIONS = ["down", "up", "north", "south", "west", "east"]
MULTIBLOCK_TYPES = [
    "none",
    "self",
    "normal",
    "middle",
    "vertical",
    "horizontal",
    "side_u",
    "side_d",
    "side_l",
    "side_r",
    "corner_u",
    "corner_d",
    "corner_l",
    "corner_r",
    "corner_ul",
    "corner_ur",
    "corner_dl",
    "corner_dr",
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def main() -> None:
    # Start clean so no stale or disallowed files remain.
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)

    # Clean-room 26.4.1 item definitions pointing to the [[jar]] layer's block models.
    write_json(
        MOD_DIR / "assets" / "energymeter" / "items" / "meter.json",
        {"model": {"type": "minecraft:model", "model": "energymeter:block/meter"}},
    )
    write_json(
        MOD_DIR / "assets" / "energymeter" / "items" / "monitor.json",
        {"model": {"type": "minecraft:model", "model": "energymeter:block/normal"}},
    )

    # Clean-room block atlas manifest registering all 32 jar block textures for Horizon 0342a42.
    block_textures = [
        "energymeter:block/corner_d",
        "energymeter:block/corner_d_front",
        "energymeter:block/corner_dl",
        "energymeter:block/corner_dl_front",
        "energymeter:block/corner_dr",
        "energymeter:block/corner_dr_front",
        "energymeter:block/corner_l",
        "energymeter:block/corner_l_front",
        "energymeter:block/corner_r",
        "energymeter:block/corner_r_front",
        "energymeter:block/corner_u",
        "energymeter:block/corner_u_front",
        "energymeter:block/corner_ul",
        "energymeter:block/corner_ul_front",
        "energymeter:block/corner_ur",
        "energymeter:block/corner_ur_front",
        "energymeter:block/horizontal",
        "energymeter:block/horizontal_front",
        "energymeter:block/middle",
        "energymeter:block/middle_front",
        "energymeter:block/normal",
        "energymeter:block/normal_front",
        "energymeter:block/side_d",
        "energymeter:block/side_d_front",
        "energymeter:block/side_l",
        "energymeter:block/side_l_front",
        "energymeter:block/side_r",
        "energymeter:block/side_r_front",
        "energymeter:block/side_u",
        "energymeter:block/side_u_front",
        "energymeter:block/vertical",
        "energymeter:block/vertical_front",
    ]
    write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": [{"type": "minecraft:single", "resource": res} for res in block_textures]},
    )

    # Horizon 26.4.1 block declarations (matching upstream Registration.registerBlock:
    # strength 2.0f, MapColor.METAL, SoundType.METAL, simple block item).
    write_json(
        MOD_DIR / "data" / "energymeter" / "horizon" / "block" / "meter.json",
        {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 2.0,
                "sounds": "minecraft:iron_block",
                "requires_tool": False,
            },
            "state_properties": {
                "facing": {"type": "enum", "values": DIRECTIONS},
            },
            "default_state": {
                "facing": "north",
            },
        },
    )
    write_json(
        MOD_DIR / "data" / "energymeter" / "horizon" / "block" / "monitor.json",
        {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 2.0,
                "sounds": "minecraft:iron_block",
                "requires_tool": False,
            },
            "state_properties": {
                "facing": {"type": "enum", "values": DIRECTIONS},
                "bottom": {"type": "enum", "values": DIRECTIONS},
                "multiblock_type": {"type": "enum", "values": MULTIBLOCK_TYPES},
                "controller": {"type": "boolean"},
            },
            "default_state": {
                "facing": "north",
                "bottom": "down",
                "multiblock_type": "normal",
                "controller": "false",
            },
        },
    )

    # Clean-room 26.4.1 shaped crafting recipes (string ingredient syntax).
    write_json(
        MOD_DIR / "data" / "energymeter" / "recipe" / "meter.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "c": "minecraft:comparator",
                "g": "#c:glass_panes",
                "i": "#c:ingots/iron",
                "o": "minecraft:observer",
                "r": "#c:dusts/redstone",
            },
            "pattern": ["ici", "rgr", "ioi"],
            "result": {"count": 1, "id": "energymeter:meter"},
        },
    )
    write_json(
        MOD_DIR / "data" / "energymeter" / "recipe" / "monitor.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "e": "minecraft:ender_pearl",
                "m": "energymeter:meter",
            },
            "pattern": [" m ", "mem", " m "],
            "result": {"count": 4, "id": "energymeter:monitor"},
        },
    )

    # Block loot tables (MC 26.4.1 schema: singular `condition: {type}`, int `rolls`).
    for block_name in ("meter", "monitor"):
        write_json(
            MOD_DIR / "data" / "energymeter" / "loot_table" / "blocks" / f"{block_name}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": f"energymeter:{block_name}"}],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"energymeter:blocks/{block_name}",
            },
        )

    # Recipe unlock advancements (MC 26.4.1 schema: `conditions.recipes`).
    write_json(
        MOD_DIR / "data" / "energymeter" / "advancement" / "recipes" / "misc" / "meter.json",
        {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_redstone": {
                    "conditions": {"items": [{"items": "#c:dusts/redstone"}]},
                    "trigger": "minecraft:inventory_changed",
                },
                "has_the_recipe": {
                    "conditions": {"recipes": "energymeter:meter"},
                    "trigger": "minecraft:recipe_unlocked",
                },
            },
            "requirements": [["has_the_recipe", "has_redstone"]],
            "rewards": {"recipes": ["energymeter:meter"]},
        },
    )
    write_json(
        MOD_DIR / "data" / "energymeter" / "advancement" / "recipes" / "misc" / "monitor.json",
        {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_ender_pearl": {
                    "conditions": {"items": [{"items": "minecraft:ender_pearl"}]},
                    "trigger": "minecraft:inventory_changed",
                },
                "has_the_recipe": {
                    "conditions": {"recipes": "energymeter:monitor"},
                    "trigger": "minecraft:recipe_unlocked",
                },
            },
            "requirements": [["has_the_recipe", "has_ender_pearl"]],
            "rewards": {"recipes": ["energymeter:monitor"]},
        },
    )

    # Block tags.
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": ["energymeter:meter", "energymeter:monitor"]},
    )

    # Minimal common item tags so crafting recipes resolve cleanly without external tag packs.
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "ingots" / "iron.json",
        {"replace": False, "values": ["minecraft:iron_ingot"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "dusts" / "redstone.json",
        {"replace": False, "values": ["minecraft:redstone"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "glass_panes.json",
        {"replace": False, "values": ["minecraft:glass_pane"]},
    )

    print("[ARR_USE_JAR] Generated clean-room Horizon 26.4.1 data + 2 item-definition wrappers (0 upstream ARR files copied).")


if __name__ == "__main__":
    main()
