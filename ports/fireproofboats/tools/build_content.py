#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content data and wire ARR [[jar]] layer for Fireproof Boats.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Writes clean-room Horizon 26.4.1 item declarations, recipes, and 26.4.1 item selector JSONs.
- Wires the player's local jar as a client-only [[jar]] layer in horizon-mod.toml via `use-jar`.
"""
from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/fireproofboats-1.21.1-1.0.4.jar")
JAR_URL = "https://mediafilez.forgecdn.net/files/6426/55/fireproofboats-1.21.1-1.0.4.jar"
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MANIFEST_PATH = MOD_DIR / "horizon-mod.toml"
HORIZON_HOME = PORT_DIR / ".work" / "horizon-home"

BOAT_ITEMS = [
    ("crimson_boat", "minecraft:oak_boat", "minecraft:crimson_planks", None),
    ("crimson_chest_boat", "minecraft:oak_chest_boat", None, "fireproofboats:crimson_boat"),
    ("warped_boat", "minecraft:oak_boat", "minecraft:warped_planks", None),
    ("warped_chest_boat", "minecraft:oak_chest_boat", None, "fireproofboats:warped_boat"),
]

TAKE_PREFIXES = [
    "assets/fireproofboats",
    "assets/minecraft/textures/entity/boat",
    "assets/minecraft/textures/entity/chest_boat",
]


def write_clean_room_items_and_recipes() -> None:
    """Write clean-room Horizon 26.4.1 item declarations, recipes, and item definitions."""
    data_ns = MOD_DIR / "data" / "fireproofboats"
    for item_id, template, planks_id, base_boat_id in BOAT_ITEMS:
        # 1) Horizon item declaration (template + stacksTo(1) + fireResistant component).
        cc.write_json(
            data_ns / "horizon" / "item" / f"{item_id}.json",
            {
                "template": template,
                "max_stack_size": 1,
                "components": {
                    "minecraft:damage_resistant": {
                        "types": "#minecraft:is_fire",
                    }
                },
            },
        )

        # 2) Clean-room 26.4.1 crafting recipe (string ingredient format).
        if planks_id is not None:
            recipe = {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "group": "boat",
                "pattern": ["# #", "###"],
                "key": {"#": planks_id},
                "result": {"id": f"fireproofboats:{item_id}", "count": 1},
            }
        else:
            recipe = {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "group": "chest_boat",
                "ingredients": ["minecraft:chest", base_boat_id],
                "result": {"id": f"fireproofboats:{item_id}", "count": 1},
            }
        cc.write_json(data_ns / "recipe" / f"{item_id}.json", recipe)

        # 3) Clean-room 26.4.1 item model selector JSON (absent from 1.21.1 jar).
        cc.write_item_definition(MOD_DIR, "fireproofboats", item_id)


def wire_use_jar_layer() -> str:
    """Wire the upstream ARR jar as a client-only [[jar]] passive layer using HORIZON_HOME."""
    if not JAR_PATH.is_file():
        return f"skipped (source jar missing at {JAR_PATH})"
    manifest_text = MANIFEST_PATH.read_text(encoding="utf-8")
    if "[[jar]]" in manifest_text:
        return "already wired"

    HORIZON_HOME.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env["PATH"] = f"{cc.PORTABLE_RUST_BIN}:{env.get('PATH', '')}"
    env["CARGO_HOME"] = str(cc.SHARED_CARGO_HOME)
    env["HORIZON_HOME"] = str(HORIZON_HOME)

    cmd = [
        str(cc.CARGO_HORIZON_MOD),
        "horizon-mod",
        "use-jar",
        str(JAR_PATH),
        "--url",
        JAR_URL,
    ]
    for pref in TAKE_PREFIXES:
        cmd.extend(["--take", pref])

    res = subprocess.run(cmd, cwd=str(MOD_DIR), env=env, text=True, capture_output=True)
    if res.returncode != 0:
        raise RuntimeError(f"use-jar failed: {res.stderr or res.stdout}")
    return f"wired ({', '.join(TAKE_PREFIXES)})"


def main() -> None:
    write_clean_room_items_and_recipes()
    jar_status = wire_use_jar_layer()
    print(
        f"[ARR_USE_JAR] clean-room items={len(BOAT_ITEMS)} recipes={len(BOAT_ITEMS)} "
        f"item_defs={len(BOAT_ITEMS)} jar_layer={jar_status}"
    )


if __name__ == "__main__":
    main()
