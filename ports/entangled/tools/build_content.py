#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations & wire external jar for Entangled.

Asset policy: CLEAN_ROOM_ORIGINAL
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

# Only layer passive textures/unbound/item models, atlas sources, and compatible tags from the jar.
# Clean-room overrides supply fixed bound/bound_invalid models (minecraft:block/block parent),
# vanilla en_us display-name keys, MC 26.4.1 loot_table, recipes, and recipe advancements.
TAKE_PREFIXES = [
    "assets/entangled",
    "assets/minecraft/atlases",
    "data/entangled/tags",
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

def _hollow_frame_elements(tex_ref: str = "#all") -> list[dict]:
    """Clean-room 3-pixel-thick hollow cubic frame elements (12 edge beams)."""
    # 4 vertical pillars, 4 X-axis bars, 4 Z-axis bars.
    boxes = [
        # Vertical corner pillars
        ([0, 0, 0], [3, 16, 3]),
        ([13, 0, 0], [16, 16, 3]),
        ([0, 0, 13], [3, 16, 16]),
        ([13, 0, 13], [16, 16, 16]),
        # X-axis rails
        ([3, 0, 0], [13, 3, 3]),
        ([3, 13, 0], [13, 16, 3]),
        ([3, 0, 13], [13, 3, 16]),
        ([3, 13, 13], [13, 16, 16]),
        # Z-axis rails
        ([0, 0, 3], [3, 3, 13]),
        ([0, 13, 3], [3, 16, 13]),
        ([13, 0, 3], [16, 3, 13]),
        ([13, 13, 3], [16, 16, 13]),
    ]
    elements = []
    for frm, to in boxes:
        elements.append(
            {
                "from": frm,
                "to": to,
                "faces": {
                    "down": {"uv": [frm[0], frm[2], to[0], to[2]], "texture": tex_ref},
                    "up": {"uv": [frm[0], frm[2], to[0], to[2]], "texture": tex_ref},
                    "north": {"uv": [frm[0], 16 - to[1], to[0], 16 - frm[1]], "texture": tex_ref},
                    "south": {"uv": [frm[0], 16 - to[1], to[0], 16 - frm[1]], "texture": tex_ref},
                    "west": {"uv": [frm[2], 16 - to[1], to[2], 16 - frm[1]], "texture": tex_ref},
                    "east": {"uv": [frm[2], 16 - to[1], to[2], 16 - frm[1]], "texture": tex_ref},
                },
            }
        )
    return elements


def write_clean_room_assets() -> None:
    # Horizon 26.4.1 item model definitions (tiny clean-room JSON pointers).
    cc.write_item_definition(MOD_DIR, "entangled", "block", "entangled:item/block")
    cc.write_item_definition(MOD_DIR, "entangled", "item", "entangled:item/item")

    # Clean-room overrides for bound / bound_invalid block models.
    # Fixes upstream's un-namespaced `"parent": "block/cube_all"` while reusing the
    # textures layered from [[jar]] (`entangled:blocks/side` and `entangled:blocks/warning`).
    cc.write_json(
        MOD_DIR / "assets" / "entangled" / "models" / "block" / "bound.json",
        {
            "parent": "minecraft:block/block",
            "textures": {
                "all": "entangled:blocks/side",
                "particle": "entangled:blocks/side",
            },
            "elements": _hollow_frame_elements("#all"),
        },
    )

    invalid_elements = _hollow_frame_elements("#all")
    invalid_elements.append(
        {
            "from": [0.01, 0.01, 0.01],
            "to": [15.99, 15.99, 15.99],
            "faces": {
                face: {"uv": [0, 0, 16, 16], "texture": "#warning"}
                for face in ("down", "up", "north", "south", "west", "east")
            },
        }
    )
    cc.write_json(
        MOD_DIR / "assets" / "entangled" / "models" / "block" / "bound_invalid.json",
        {
            "parent": "minecraft:block/block",
            "textures": {
                "all": "entangled:blocks/side",
                "warning": "entangled:blocks/warning",
                "particle": "entangled:blocks/side",
            },
            "elements": invalid_elements,
        },
    )

    # Clean-room standard vanilla translation keys (upstream only ships corelib's
    # `entangled.block.block` / `entangled.item.item`, causing raw keys in Horizon).
    cc.write_json(
        MOD_DIR / "assets" / "entangled" / "lang" / "en_us.json",
        {
            "block.entangled.block": "Entangled Block",
            "item.entangled.item": "Entangled Binder",
        },
    )


def write_clean_room_loot_and_advancements() -> None:
    # MC 26.4.1 block loot table (int rolls, singular condition:{type}).
    cc.write_json(
        MOD_DIR / "data" / "entangled" / "loot_table" / "blocks" / "block.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": "entangled:block",
                        }
                    ],
                    "rolls": 1,
                }
            ],
            "random_sequence": "entangled:blocks/block",
        },
    )

    # MC 26.4.1 recipe unlock advancements (`recipes` string field, vanilla item trigger).
    for recipe_name in ("block", "item"):
        cc.write_json(
            MOD_DIR / "data" / "entangled" / "advancement" / "recipes" / "misc" / f"{recipe_name}.json",
            {
                "parent": "minecraft:recipes/root",
                "criteria": {
                    "has_ender_pearl": {
                        "conditions": {
                            "items": [
                                {
                                    "items": "minecraft:ender_pearl",
                                }
                            ]
                        },
                        "trigger": "minecraft:inventory_changed",
                    },
                    "has_the_recipe": {
                        "conditions": {
                            "recipes": f"entangled:{recipe_name}",
                        },
                        "trigger": "minecraft:recipe_unlocked",
                    },
                },
                "requirements": [
                    ["has_the_recipe", "has_ender_pearl"],
                ],
                "rewards": {
                    "recipes": [f"entangled:{recipe_name}"],
                },
            },
        )


def write_clean_room_recipes() -> None:
    # Entangled Block shaped recipe (MC 26.4.1 format using vanilla item IDs;
    # vanilla Horizon 26.4.1 does not ship NeoForge `c:` common item tags).
    cc.write_json(
        MOD_DIR / "data" / "entangled" / "recipe" / "block.json",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": ["ABA", "BCB", "ABA"],
            "key": {
                "A": "minecraft:ender_pearl",
                "B": "minecraft:obsidian",
                "C": "minecraft:chest",
            },
            "result": {"id": "entangled:block"},
        },
    )

    # Entangled Binder shaped recipe (MC 26.4.1 format using vanilla item IDs).
    cc.write_json(
        MOD_DIR / "data" / "entangled" / "recipe" / "item.json",
        {
            "type": "minecraft:crafting_shaped",
            "pattern": [" AB", " CA", "C  "],
            "key": {
                "A": "minecraft:ender_pearl",
                "B": "minecraft:diamond",
                "C": "minecraft:obsidian",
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
    raise RuntimeError("CLEAN_ROOM_ORIGINAL: [[jar]] staging disabled")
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
    write_clean_room_assets()
    write_clean_room_loot_and_advancements()
    write_clean_room_recipes()
    print("[CLEAN_ROOM_ORIGINAL] Standalone clean-room declarations, assets, tags, loot, advancements, and recipes ready.")


if __name__ == "__main__":
    main()
