#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations & wire external jar for Entangled.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Writes clean-room Horizon 26.4.1 block/item declarations, item model definitions,
  and 26.4.1-format recipes.
- Wires the player's local jar as a passive [[jar]] layer via `cargo-horizon-mod use-jar`
  (with HORIZON_HOME pointed inside .work/horizon-home so host instances are untouched).
"""
import os
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/entangled-1.3.21-neoforge-mc1.21.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
HORIZON_HOME = PORT_DIR / ".work" / "horizon-home"

# Only layer passive assets and compatible data tags/loot from the player's local jar.
# Recipes are written clean-room in 26.4.1 format (string ingredients instead of 1.21.1 objects).
TAKE_PREFIXES = [
    "assets/entangled",
    "assets/minecraft/atlases",
    "data/entangled/tags",
    "data/entangled/loot_table",
    "data/minecraft/tags/block/mineable/pickaxe.json",
]


def clean_generated() -> None:
    for sub in (MOD_DIR / "assets", MOD_DIR / "data"):
        if sub.exists():
            shutil.rmtree(sub)
        sub.mkdir(parents=True, exist_ok=True)


def write_clean_room_declarations() -> None:
    # Entangled Block: brown map color (26), stone sound, hardness 1.0, blast resistance 2.0,
    # non-occluding, with `state` enum property {unbound, bound_valid, bound_invalid}.
    cc.write_json(
        MOD_DIR / "data" / "entangled" / "horizon" / "block" / "block.json",
        {
            "template": "minecraft:glass",
            "item": True,
            "properties": {
                "hardness": 1.0,
                "explosion_resistance": 2.0,
                "sounds": "minecraft:stone",
                "map_color": 26,
                "requires_tool": False,
                "occludes": False,
            },
            "state_properties": {
                "state": {
                    "type": "enum",
                    "values": ["unbound", "bound_valid", "bound_invalid"],
                }
            },
            "default_state": {
                "state": "unbound",
            },
        },
    )

    # Entangled Binder item: max stack size 1.
    cc.write_json(
        MOD_DIR / "data" / "entangled" / "horizon" / "item" / "item.json",
        {
            "template": "minecraft:stick",
            "max_stack_size": 1,
        },
    )

    # Horizon 26.4.1 item model definitions (tiny clean-room JSON pointers).
    cc.write_item_definition(MOD_DIR, "entangled", "block", "entangled:item/block")
    cc.write_item_definition(MOD_DIR, "entangled", "item", "entangled:item/item")


def write_clean_room_recipes() -> None:
    # Entangled Block shaped recipe (26.4.1 format: string ingredients).
    cc.write_json(
        MOD_DIR / "data" / "entangled" / "recipe" / "block.json",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": ["ABA", "BCB", "ABA"],
            "key": {
                "A": "#c:ender_pearls",
                "B": "#c:obsidians",
                "C": "#c:chests/wooden",
            },
            "result": {"id": "entangled:block"},
        },
    )

    # Entangled Binder shaped recipe (26.4.1 format).
    cc.write_json(
        MOD_DIR / "data" / "entangled" / "recipe" / "item.json",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": [" AB", " CA", "C  "],
            "key": {
                "A": "#c:ender_pearls",
                "B": "#c:gems/diamond",
                "C": "#c:obsidians",
            },
            "result": {"id": "entangled:item"},
        },
    )

    # Clear binding data shapeless recipe (1 entangled:block -> clean entangled:block).
    cc.write_json(
        MOD_DIR / "data" / "entangled" / "recipe" / "entangled_clear_nbt.json",
        {
            "type": "minecraft:crafting_shapeless",
            "ingredients": ["entangled:block"],
            "result": {"id": "entangled:block"},
        },
    )


def ensure_use_jar() -> None:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        print(f"[ARR] [[jar]] already declared in {manifest.name}; keeping existing entry.")
        return
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar not found at {JAR_PATH}; skipping use-jar staging.")
        return
    HORIZON_HOME.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env["HORIZON_HOME"] = str(HORIZON_HOME)
    env["PATH"] = f"{cc.PORTABLE_RUST_BIN}:{env.get('PATH', '')}"
    env["CARGO_HOME"] = str(cc.SHARED_CARGO_HOME)
    cmd = [str(cc.CARGO_HORIZON_MOD), "horizon-mod", "use-jar", str(JAR_PATH)]
    for pref in TAKE_PREFIXES:
        cmd.extend(["--take", pref])
    res = subprocess.run(cmd, cwd=str(MOD_DIR), env=env, text=True, capture_output=True)
    if res.returncode != 0:
        raise RuntimeError(f"use-jar failed for {JAR_PATH.name}: {res.stderr or res.stdout}")
    print(f"[ARR] Wired {JAR_PATH.name} via [[jar]] (take={len(TAKE_PREFIXES)} prefixes).")


def main() -> None:
    clean_generated()
    write_clean_room_declarations()
    write_clean_room_recipes()
    ensure_use_jar()
    print("[ARR] Clean-room declarations, 26.4.1 recipes, and external [[jar]] layer ready.")


if __name__ == "__main__":
    main()
