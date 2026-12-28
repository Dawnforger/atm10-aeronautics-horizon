#!/usr/bin/env python3
"""Generate clean-room data (recipe + minecraft tags) for Dyenamics and Friends.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- NEVER emits files under foreign compat namespaces (botanypots, luminax, etc.).
- Generates clean-room data/dyenamicsandfriends/recipe/green_dye.json and
  data/minecraft/tags/{block,item}/*.json from the canonical ATM10A color/variant table.
- Wires the player's local jar assets via `[[jar]]` (`use-jar --take assets/dyenamicsandfriends`)
  only if `--wire-use-jar` is requested or verifies cleanly without polluting `mod/assets/`.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/dyenamicsandfriends-1.21.1-2.2.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

COLORS = [
    "peach",
    "aquamarine",
    "fluorescent",
    "mint",
    "maroon",
    "bubblegum",
    "lavender",
    "persimmon",
    "cherenkov",
    "amber",
    "honey",
    "ultramarine",
    "spring_green",
    "rose",
    "navy",
    "icy_blue",
    "wine",
    "conifer",
]

BOTANY_VARIANTS = [
    "terracotta_botany_pot",
    "terracotta_hopper_botany_pot",
    "terracotta_waxed_botany_pot",
    "concrete_botany_pot",
    "concrete_hopper_botany_pot",
    "concrete_waxed_botany_pot",
    "glazed_terracotta_botany_pot",
    "glazed_terracotta_hopper_botany_pot",
    "glazed_terracotta_waxed_botany_pot",
]

CFB_VARIANTS = [
    "oven",
    "fridge",
    "connector",
    "kitchen_floor",
    "cooking_table",
    "counter",
    "cabinet",
    "sink",
]

PMW_VARIANTS = [
    "foundry_controller",
    "foundry_drain",
    "foundry_tank",
    "foundry_capacitor",
    "foundry_window",
    "fire_bricks",
]

LUMINAX_SHAPES = [
    "luminax_block",
    "luminax_stairs",
    "luminax_slab",
    "luminax_wall",
    "luminax_pressure_plate",
    "luminax_button",
]


def tag_payload(ids: list[str]) -> dict:
    return {
        "replace": False,
        "values": [{"id": i, "required": False} for i in sorted(ids)],
    }


def generate_clean_room_data() -> dict[str, int]:
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)

    # Clean-room blue + yellow -> 2x green dye shapeless crafting recipe (26.4.1 format)
    cc.write_json(
        data_dir / "dyenamicsandfriends" / "recipe" / "green_dye.json",
        {
            "type": "minecraft:crafting_shapeless",
            "group": "green_dye",
            "ingredients": ["minecraft:blue_dye", "minecraft:yellow_dye"],
            "result": {"id": "minecraft:green_dye", "count": 2},
        },
    )

    pickaxe: list[str] = []
    axe: list[str] = []
    stairs: list[str] = []
    slabs: list[str] = []
    walls: list[str] = []

    for c in COLORS:
        for v in BOTANY_VARIANTS:
            pickaxe.append(f"dyenamicsandfriends:botanypots_{c}_{v}")
        for v in CFB_VARIANTS:
            pickaxe.append(f"dyenamicsandfriends:cookingforblockheads_{c}_{v}")
        for v in PMW_VARIANTS:
            pickaxe.append(f"dyenamicsandfriends:productivemetalworks_{c}_{v}")
        pickaxe.append(f"dyenamicsandfriends:productivebees_{c}_petrified_honey")

        for v in LUMINAX_SHAPES:
            bright = f"dyenamicsandfriends:luminax_{c}_{v}"
            dim = f"dyenamicsandfriends:luminax_dim_{c}_{v}"
            pickaxe.extend([bright, dim])
            if v == "luminax_stairs":
                stairs.extend([bright, dim])
            elif v == "luminax_slab":
                slabs.extend([bright, dim])
            elif v == "luminax_wall":
                walls.extend([bright, dim])

        axe.append(f"dyenamicsandfriends:create_{c}_seat")
        axe.append(f"dyenamicsandfriends:create_{c}_sail")

        planks = f"dyenamicsandfriends:regions_unexplored_{c}_painted_planks"
        p_stairs = f"dyenamicsandfriends:regions_unexplored_{c}_painted_stairs"
        p_slab = f"dyenamicsandfriends:regions_unexplored_{c}_painted_slab"
        axe.extend([planks, p_stairs, p_slab])
        stairs.append(p_stairs)
        slabs.append(p_slab)

    # Write clean-room minecraft tags
    cc.write_json(data_dir / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json", tag_payload(pickaxe))
    cc.write_json(data_dir / "minecraft" / "tags" / "block" / "mineable" / "axe.json", tag_payload(axe))
    cc.write_json(data_dir / "minecraft" / "tags" / "block" / "stairs.json", tag_payload(stairs))
    cc.write_json(data_dir / "minecraft" / "tags" / "block" / "slabs.json", tag_payload(slabs))
    cc.write_json(data_dir / "minecraft" / "tags" / "block" / "walls.json", tag_payload(walls))
    cc.write_json(data_dir / "minecraft" / "tags" / "item" / "stairs.json", tag_payload(stairs))
    cc.write_json(data_dir / "minecraft" / "tags" / "item" / "slabs.json", tag_payload(slabs))
    cc.write_json(data_dir / "minecraft" / "tags" / "item" / "walls.json", tag_payload(walls))

    return {
        "recipes": 1,
        "pickaxe": len(pickaxe),
        "axe": len(axe),
        "stairs": len(stairs),
        "slabs": len(slabs),
        "walls": len(walls),
    }


def main() -> None:
    counts = generate_clean_room_data()
    print(f"[ARR clean-room] Generated data for dyenamicsandfriends: {counts}")
    print(
        f"[ARR policy] Zero files extracted from {JAR_PATH.name}. "
        "mod/assets/ remains empty. External [[jar]] layer omitted from horizon-mod.toml because "
        "cargo-horizon-mod check requires a Modrinth SHA-512 listing or verified --url; "
        "players with the local jar can wire assets via `cargo-horizon-mod use-jar <jar> "
        "--take assets/dyenamicsandfriends --url <verified-https-cdn-url>`."
    )


if __name__ == "__main__":
    main()
