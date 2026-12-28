#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data definitions for Expanded AE (`expandedae`).

Asset policy: ARR_USE_JAR
- NEVER extracts textures, models, sounds, or lang files from the upstream jar into mod/assets/.
- Generates clean-room Horizon block/item/creative_tab declarations and 26.4.1 self-drop loot tables.
- Wires the player's local jar's client-only `assets/expandedae` layer via `cargo-horizon-mod use-jar`
  so clients with the jar get upstream visuals while dedicated/headless servers require no jar.
- Upstream recipes (all 41 in expandedae-2.1.1.jar) reference ae2/extendedae/megacells/ae2wtlib
  items not yet ported to Horizon and are intentionally skipped until those dependencies exist.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/expandedae-2.1.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "expandedae"
ASSET_POLICY = "ARR_USE_JAR"

# (block_path, template, hardness, blast_resistance)
BLOCKS: list[tuple[str, str, float, float]] = [
    ("exp_pattern_provider", "minecraft:iron_block", 3.0, 6.0),
    ("exp_io_port", "minecraft:iron_block", 3.0, 6.0),
    ("colorable_drive", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_unit", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_2", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_4", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_8", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_16", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_32", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_64", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_128", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_256", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_512", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_1k", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_2k", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_4k", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_8k", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_16k", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_32k", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_64k", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_128k", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_256k", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_512k", "minecraft:iron_block", 3.0, 6.0),
    ("exp_crafting_accelerator_1m", "minecraft:iron_block", 3.0, 6.0),
]

# (item_path, template, max_stack_size)
ITEMS: list[tuple[str, str, int]] = [
    ("exp_pattern_provider_part", "minecraft:paper", 64),
    ("exp_encoding_terminal", "minecraft:paper", 64),
    ("exp_pattern_provider_upgrade", "minecraft:paper", 64),
    ("auto_complete_card", "minecraft:paper", 64),
    ("pattern_refiller_card", "minecraft:paper", 64),
    ("greater_accel_card", "minecraft:paper", 64),
    ("wireless_exp_encoding_terminal", "minecraft:compass", 1),
]


def clean_generated() -> None:
    for rel in ("data/expandedae", "assets/expandedae"):
        p = MOD_DIR / rel
        if p.exists():
            shutil.rmtree(p)


def write_blocks() -> int:
    for path, template, hardness, resistance in BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{path}.json",
            {
                "template": template,
                "item": True,
                "properties": {
                    "hardness": hardness,
                    "explosion_resistance": resistance,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
            },
        )
        # Clean-room 26.4.1 self-drop block loot table
        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{path}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1.0,
                        "bonus_rolls": 0.0,
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"{NS}:{path}",
                            }
                        ],
                        "conditions": [
                            {
                                "condition": "minecraft:survives_explosion",
                            }
                        ],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{path}",
            },
        )
    return len(BLOCKS)


def write_items() -> int:
    for path, template, max_stack in ITEMS:
        data: dict[str, object] = {"template": template}
        if max_stack != 64:
            data["max_stack_size"] = max_stack
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{path}.json",
            data,
        )
    return len(ITEMS)


def write_creative_tab() -> None:
    entries = [f"{NS}:{path}" for path, *_ in BLOCKS] + [f"{NS}:{path}" for path, *_ in ITEMS]
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "expandedae.json",
        {
            "title": "creativetab.expandedae",
            "icon": f"{NS}:exp_pattern_provider",
            "items": entries,
        },
    )


def ensure_use_jar() -> None:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        print("[ARR_USE_JAR] [[jar]] already configured in horizon-mod.toml")
        return
    if JAR_PATH.exists():
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/expandedae"])
        print(f"[ARR_USE_JAR] Wired client-only assets/expandedae from {JAR_PATH.name}")
    else:
        print(f"[ARR_USE_JAR] Source jar not found at {JAR_PATH}; skipping use-jar")


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    clean_generated()
    n_blocks = write_blocks()
    n_items = write_items()
    write_creative_tab()
    ensure_use_jar()
    print(f"[ARR_USE_JAR] Generated clean-room data: blocks={n_blocks}, items={n_items}, loot_tables={n_blocks}, assets_copied=0")


if __name__ == "__main__":
    main()
