#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data definitions and wire client jar assets
for XyCraft Override (`xycraft_override`).

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into
  `mod/assets/` or the `.hmod`.
- Wires the player's local jar passively via `[[jar]]` with
  `take = ["assets/xycraft_override"]` (client-only passive asset layer).
- Emits clean-room Horizon 26.4.1 registry declarations (`data/xycraft_override/horizon/block/`),
  drop-self loot tables, vanilla block tags (`data/minecraft/tags/block/`), mod tags
  (`data/xycraft_override/tags/block/`), shaped/stonecutting recipes, and minimal
  26.4.1 `assets/xycraft_override/items/<id>.json` model-pointer definitions.
"""
from __future__ import annotations

import argparse
import json
import math
import shutil
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/xycraft_override-0.7.53.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "ARR_USE_JAR"
MOD_ID = "xycraft_override"

COLORS = ("blue", "green", "red", "dark", "light")

# Exact 28 block families verified against OverrideContent$Block bytecode in
# xycraft_override-0.7.53.jar.
# Tuple: (base_id, template_block, kind, recipe_ingredient, is_colored)
#   kind in {"connected", "colored", "pillar_oak", "pillar_purpur", "crying_obsidian", "magma"}
FAMILIES = [
    ("smooth_smooth_stone", "minecraft:smooth_stone", "connected", "minecraft:smooth_stone", False),
    ("smooth_polished_tuff", "minecraft:polished_tuff", "connected", "minecraft:polished_tuff", False),
    ("stone_bricks", "minecraft:stone_bricks", "colored", "minecraft:stone_bricks", True),
    ("mossy_stone_bricks", "minecraft:mossy_stone_bricks", "colored", "minecraft:mossy_stone_bricks", True),
    ("chiseled_stone_bricks", "minecraft:chiseled_stone_bricks", "colored", "minecraft:chiseled_stone_bricks", True),
    ("chiseled_sandstone", "minecraft:chiseled_sandstone", "colored", "minecraft:chiseled_sandstone", True),
    ("chiseled_red_sandstone", "minecraft:chiseled_red_sandstone", "colored", "minecraft:chiseled_red_sandstone", True),
    ("prismarine_bricks", "minecraft:prismarine_bricks", "colored", "minecraft:prismarine_bricks", True),
    ("mud_bricks", "minecraft:mud_bricks", "colored", "minecraft:mud_bricks", True),
    ("bricks", "minecraft:bricks", "colored", "minecraft:bricks", True),
    ("chiseled_wood_pillar", "minecraft:oak_planks", "pillar_oak", "#minecraft:planks", True),
    ("polished_blackstone_bricks", "minecraft:polished_blackstone", "colored", "minecraft:polished_blackstone", True),
    ("deepslate_bricks", "minecraft:deepslate_bricks", "colored", "minecraft:polished_deepslate", True),
    ("deepslate_tiles", "minecraft:deepslate_tiles", "colored", "minecraft:deepslate_tiles", True),
    ("chiseled_deepslate", "minecraft:chiseled_deepslate", "colored", "minecraft:chiseled_deepslate", True),
    ("chiseled_nether_bricks", "minecraft:chiseled_nether_bricks", "colored", "minecraft:chiseled_nether_bricks", True),
    ("chiseled_polished_blackstone", "minecraft:chiseled_polished_blackstone", "colored", "minecraft:chiseled_polished_blackstone", True),
    ("gilded_blackstone", "minecraft:gilded_blackstone", "colored", "minecraft:gilded_blackstone", True),
    ("end_stone_bricks", "minecraft:end_stone_bricks", "colored", "minecraft:end_stone_bricks", True),
    ("purpur_pillar", "minecraft:purpur_pillar", "pillar_purpur", "minecraft:purpur_pillar", True),
    ("crying_obsidian", "minecraft:crying_obsidian", "crying_obsidian", "minecraft:crying_obsidian", True),
    ("purpur_block", "minecraft:purpur_block", "colored", "minecraft:purpur_block", True),
    ("quartz_bricks", "minecraft:quartz_bricks", "colored", "minecraft:quartz_bricks", True),
    ("nether_bricks", "minecraft:nether_bricks", "colored", "minecraft:nether_bricks", True),
    ("red_nether_bricks", "minecraft:red_nether_bricks", "colored", "minecraft:red_nether_bricks", True),
    ("magma", "minecraft:magma_block", "magma", "minecraft:magma_block", True),
    ("chiseled_tuff", "minecraft:chiseled_tuff", "colored", "minecraft:chiseled_tuff", True),
    ("chiseled_tuff_bricks", "minecraft:chiseled_tuff_bricks", "colored", "minecraft:chiseled_tuff_bricks", True),
]

STONE_BRICK_BASES = {"stone_bricks", "mossy_stone_bricks", "chiseled_stone_bricks"}
PURPUR_BASES = {"purpur_block", "purpur_pillar"}

MEKANISM_CONNECTED_TAGS = {
    "boiler": ["mekanism:boiler_casing", "mekanism:boiler_valve"],
    "evaporation": [
        "mekanism:thermal_evaporation_block",
        "mekanism:thermal_evaporation_controller",
        "mekanism:thermal_evaporation_valve",
    ],
    "induction_frame": ["mekanism:induction_casing", "mekanism:induction_port"],
    "induction_internal": [
        "mekanism:basic_induction_cell",
        "mekanism:advanced_induction_cell",
        "mekanism:elite_induction_cell",
        "mekanism:ultimate_induction_cell",
        "mekanism:basic_induction_provider",
        "mekanism:advanced_induction_provider",
        "mekanism:elite_induction_provider",
        "mekanism:ultimate_induction_provider",
    ],
    "sps": ["mekanism:sps_casing", "mekanism:sps_port"],
}


def iter_blocks():
    for base, template, kind, ingredient, is_colored in FAMILIES:
        if is_colored:
            for color in COLORS:
                yield f"{base}_{color}", base, template, kind, ingredient, color
        else:
            yield base, base, template, kind, ingredient, None


def block_decl(template: str, kind: str) -> dict:
    decl: dict = {
        "template": template,
        "item": True,
    }
    if kind == "pillar_oak":
        decl["state_properties"] = {
            "allow_spawns": {"type": "boolean"},
            "axis": {"type": "enum", "values": ["x", "y", "z"]},
        }
        decl["default_state"] = {
            "allow_spawns": "false",
            "axis": "y",
        }
    elif kind == "pillar_purpur":
        # minecraft:purpur_pillar already defines `axis` (x/y/z).
        decl["state_properties"] = {
            "allow_spawns": {"type": "boolean"},
        }
        decl["default_state"] = {
            "allow_spawns": "false",
        }
    elif kind == "magma":
        # minecraft:magma_block template already randomly ticks natively.
        pass
    return decl


# Clean-room Xychorium glow palette matching upstream RGB hex tints (alpha=255).
# Used to synthesize original procedural 16x16 cloud backdrop PNGs so colored blocks
# render cleanly in Horizon 26.4.1 without NeoForge's missing xycraft_core:fxsprite.
CLOUD_PALETTE: dict[str, tuple[tuple[int, int, int], tuple[int, int, int]]] = {
    "blue": ((0x0C, 0x3E, 0xC8), (0x3D, 0x98, 0xFF)),
    "green": ((0x00, 0xB8, 0x24), (0x54, 0xFF, 0x5E)),
    "red": ((0xC0, 0x0C, 0x18), (0xFF, 0x4A, 0x3D)),
    "dark": ((0x14, 0x14, 0x18), (0x38, 0x3A, 0x48)),
    "light": ((0xD4, 0xDE, 0xEC), (0xFF, 0xFF, 0xFF)),
}

# Families whose top/bottom faces use a distinct `end` texture rather than `tex`.
TOP_END_TEXTURES: dict[str, str] = {
    "chiseled_sandstone": "minecraft:block/sandstone_top",
    "chiseled_red_sandstone": "minecraft:block/red_sandstone_top",
    "chiseled_tuff": "xycraft_override:block/chiseled_tuff_top",
    "chiseled_tuff_bricks": "minecraft:block/chiseled_tuff_bricks_top",
}

# Pillar families (`end` + `side` textures, with `up` face rotated 180 and `*_horizontal` variants).
PILLAR_TEXTURES: dict[str, tuple[str, str]] = {
    "chiseled_wood_pillar": (
        "xycraft_override:block/chiseled_wood_pillar_top",
        "xycraft_override:block/chiseled_wood_pillar_side",
    ),
    "purpur_pillar": (
        "xycraft_override:block/purpur_pillar_top",
        "xycraft_override:block/purpur_pillar",
    ),
}

# Slight inset on the inner glow cube prevents Z-fighting with the outer cutout overlay.
CLOUD_MIN = 0.02
CLOUD_MAX = 15.98


def _png_chunk(tag: bytes, payload: bytes) -> bytes:
    crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
    return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)


def write_procedural_cloud_png(out_path: Path, low: tuple[int, int, int], high: tuple[int, int, int]) -> None:
    """Write a clean-room 16x16 seamless crystalline-cloud RGBA PNG using stdlib only."""
    size = 16
    raw_rows = bytearray()
    for y in range(size):
        raw_rows.append(0)  # PNG filter type: None
        v = (y / size) * 2.0 * math.pi
        for x in range(size):
            u = (x / size) * 2.0 * math.pi
            # Seamless periodic interference pattern (tiles across all edges).
            w1 = math.sin(u + v) * 0.45
            w2 = math.cos(2.0 * u - v) * 0.35
            w3 = math.sin(u - 2.0 * v + 0.7) * 0.20
            t = max(0.0, min(1.0, 0.5 + 0.48 * (w1 + w2 + w3)))
            r = int(round(low[0] + (high[0] - low[0]) * t))
            g = int(round(low[1] + (high[1] - low[1]) * t))
            b = int(round(low[2] + (high[2] - low[2]) * t))
            raw_rows.extend((r, g, b, 255))

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw_rows), level=9)
    png = b"\x89PNG\r\n\x1a\n" + _png_chunk(b"IHDR", ihdr) + _png_chunk(b"IDAT", idat) + _png_chunk(b"IEND", b"")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(png)


def _cloud_element() -> dict:
    return {
        "from": [CLOUD_MIN, CLOUD_MIN, CLOUD_MIN],
        "to": [CLOUD_MAX, CLOUD_MAX, CLOUD_MAX],
        "shade": False,
        "faces": {
            face: {"texture": "#cloud", "cullface": face}
            for face in ("down", "up", "north", "south", "west", "east")
        },
    }


def colored_block_model(base: str, color: str) -> dict:
    """Clean-room 2-layer MC 26.4.1 block model replacing xycraft_core:block/cloudfx."""
    cloud_tex = f"{MOD_ID}:block/cloud_{color}"
    if base in PILLAR_TEXTURES:
        end_tex, side_tex = PILLAR_TEXTURES[base]
        return {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "cloud": cloud_tex,
                "end": end_tex,
                "side": side_tex,
                "particle": side_tex,
            },
            "elements": [
                _cloud_element(),
                {
                    "from": [0, 0, 0],
                    "to": [16, 16, 16],
                    "faces": {
                        "down": {"texture": "#end", "cullface": "down"},
                        "up": {"texture": "#end", "cullface": "up", "rotation": 180},
                        "north": {"texture": "#side", "cullface": "north"},
                        "south": {"texture": "#side", "cullface": "south"},
                        "west": {"texture": "#side", "cullface": "west"},
                        "east": {"texture": "#side", "cullface": "east"},
                    },
                },
            ],
        }
    side_tex = f"{MOD_ID}:block/{base}"
    if base in TOP_END_TEXTURES:
        return {
            "parent": "minecraft:block/block",
            "render_type": "minecraft:cutout",
            "textures": {
                "cloud": cloud_tex,
                "end": TOP_END_TEXTURES[base],
                "tex": side_tex,
                "particle": side_tex,
            },
            "elements": [
                _cloud_element(),
                {
                    "from": [0, 0, 0],
                    "to": [16, 16, 16],
                    "faces": {
                        "down": {"texture": "#end", "cullface": "down"},
                        "up": {"texture": "#end", "cullface": "up"},
                        "north": {"texture": "#tex", "cullface": "north"},
                        "south": {"texture": "#tex", "cullface": "south"},
                        "west": {"texture": "#tex", "cullface": "west"},
                        "east": {"texture": "#tex", "cullface": "east"},
                    },
                },
            ],
        }
    return {
        "parent": "minecraft:block/block",
        "render_type": "minecraft:cutout",
        "textures": {
            "cloud": cloud_tex,
            "tex": side_tex,
            "particle": side_tex,
        },
        "elements": [
            _cloud_element(),
            {
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "faces": {
                    face: {"texture": "#tex", "cullface": face}
                    for face in ("down", "up", "north", "south", "west", "east")
                },
            },
        ],
    }


def connected_block_model(name: str) -> dict:
    """Clean-room cube_all override replacing xycraft_core:connected_textures loader."""
    return {
        "parent": "minecraft:block/cube_all",
        "textures": {
            "all": f"{MOD_ID}:block/connected/{name}_single",
        },
    }


def drop_self_loot_table(block_name: str) -> dict:
    """Drop-self loot table in Horizon / MC 26.4.1 schema."""
    full_id = f"{MOD_ID}:{block_name}"
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": full_id}],
                "rolls": 1,
            }
        ],
        "random_sequence": f"{MOD_ID}:blocks/{block_name}",
    }


JAR_URL = "https://mediafilez.forgecdn.net/files/6872/531/xycraft_override-0.7.53.jar"

def ensure_use_jar() -> None:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        return
    if not JAR_PATH.exists():
        print(f"[ARR] Warning: source jar not found at {JAR_PATH}; skipping use-jar staging.")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/xycraft_override"])
    updated = manifest.read_text(encoding="utf-8")
    if 'url = "' not in updated:
        updated = updated.replace(
            'take = ["assets/xycraft_override"]',
            f'url = "{JAR_URL}"\ntake = ["assets/xycraft_override"]',
        )
        manifest.write_text(updated, encoding="utf-8")
    print(f"[ARR] Wired client-only [[jar]] layer for assets/xycraft_override from {JAR_PATH.name}")


def clean_generated_dirs() -> None:
    for sub in (
        MOD_DIR / "data" / MOD_ID,
        MOD_DIR / "data" / "minecraft",
        MOD_DIR / "assets" / MOD_ID,
        PORT_DIR / "optional_data" / "xycraft_world",
    ):
        if sub.exists():
            shutil.rmtree(sub)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--with-xycraft-world-recipes",
        action="store_true",
        help="Emit the 135 xycraft_world-dependent shaped recipes into active mod/data/ instead of optional_data/.",
    )
    args = parser.parse_args()
    assert ASSET_POLICY == "ARR_USE_JAR"
    clean_generated_dirs()
    ensure_use_jar()

    shaped_out_dir = (
        MOD_DIR / "data" / MOD_ID / "recipe" / "shaped"
        if args.with_xycraft_world_recipes
        else PORT_DIR / "optional_data" / "xycraft_world" / "recipe" / "shaped"
    )

    pickaxe: list[str] = []
    needs_diamond: list[str] = []
    dragon_immune: list[str] = []
    infiniburn: list[str] = []
    stone_bricks_tag: list[str] = []
    purpur_tag: list[str] = []
    tuff_group: list[str] = ["minecraft:polished_tuff"]
    smooth_stone_group: list[str] = ["minecraft:smooth_stone"]

    block_count = 0
    model_count = 0
    recipe_count = 0
    tab_items: list[str] = []

    # 0. Clean-room procedural Xychorium cloud backdrop textures (zero upstream bytes).
    for color_name, (low, high) in CLOUD_PALETTE.items():
        write_procedural_cloud_png(
            MOD_DIR / "assets" / MOD_ID / "textures" / "block" / f"cloud_{color_name}.png",
            low,
            high,
        )

    for name, base, template, kind, ingredient, color in iter_blocks():
        full_id = f"{MOD_ID}:{name}"
        block_count += 1
        tab_items.append(full_id)

        # 1. Clean-room Horizon 26.4.1 block declaration
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "horizon" / "block" / f"{name}.json",
            block_decl(template, kind),
        )

        # 2. Clean-room MC 26.4.1 block model overrides (eliminates missing cloudfx & custom loaders)
        if color is not None:
            model_json = colored_block_model(base, color)
            cc.write_json(
                MOD_DIR / "assets" / MOD_ID / "models" / "block" / f"{name}.json",
                model_json,
            )
            model_count += 1
            if base in PILLAR_TEXTURES:
                cc.write_json(
                    MOD_DIR / "assets" / MOD_ID / "models" / "block" / f"{name}_horizontal.json",
                    model_json,
                )
                model_count += 1
        else:
            cc.write_json(
                MOD_DIR / "assets" / MOD_ID / "models" / "block" / f"{name}.json",
                connected_block_model(name),
            )
            model_count += 1

        # 3. Clean-room 26.4.1 item model pointer (no upstream model/texture bytes copied)
        cc.write_item_definition(MOD_DIR, MOD_ID, name, model_id=f"{MOD_ID}:block/{name}")

        # 4. Clean-room drop-self loot table (MC 26.4.1 schema)
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "loot_table" / "blocks" / f"{name}.json",
            drop_self_loot_table(name),
        )

        # 4. Tag memberships (matching jar tags exactly)
        pickaxe.append(full_id)
        if base == "crying_obsidian":
            needs_diamond.append(full_id)
            dragon_immune.append(full_id)
        if base == "magma":
            infiniburn.append(full_id)
        if base in STONE_BRICK_BASES:
            stone_bricks_tag.append(full_id)
        if base in PURPUR_BASES:
            purpur_tag.append(full_id)
        if name == "smooth_polished_tuff":
            tuff_group.insert(0, full_id)
        if name == "smooth_smooth_stone":
            smooth_stone_group.insert(0, full_id)

        # 5. Clean-room recipes in MC 26.4.1 format (flat string keys, no neoforge:difference).
        # The 135 shaped recipes depend on xycraft_world:xychorium_gem_* which is absent in
        # standalone verification, so they are staged in optional_data/xycraft_world/ unless
        # --with-xycraft-world-recipes is passed (keeps active mod/data/ at 0 startup errors).
        if color is not None:
            gem = f"xycraft_world:xychorium_gem_{color}"
            cc.write_json(
                shaped_out_dir / f"{name}.json",
                {
                    "type": "minecraft:crafting_shaped",
                    "category": "building",
                    "key": {"1": gem, "2": ingredient},
                    "pattern": ["12", "21"],
                    "result": {"count": 2, "id": full_id},
                },
            )
            recipe_count += 1
            if base == "chiseled_wood_pillar":
                # Mirror recipe matching upstream chiseled_wood_pillar_*_r.json
                cc.write_json(
                    shaped_out_dir / f"{name}_r.json",
                    {
                        "type": "minecraft:crafting_shaped",
                        "category": "building",
                        "key": {"1": ingredient, "2": gem},
                        "pattern": ["12", "21"],
                        "result": {"count": 2, "id": full_id},
                    },
                )
                recipe_count += 1
        else:
            # Bidirectional stonecutting matching upstream xycraft_world stonecutting recipes
            # using plain vanilla ingredients (avoids neoforge:difference and foreign namespaces).
            cc.write_json(
                MOD_DIR / "data" / MOD_ID / "recipe" / "stonecutting" / f"{name}.json",
                {
                    "type": "minecraft:stonecutting",
                    "ingredient": ingredient,
                    "result": {"count": 1, "id": full_id},
                },
            )
            cc.write_json(
                MOD_DIR / "data" / MOD_ID / "recipe" / "stonecutting" / f"{name}_to_vanilla.json",
                {
                    "type": "minecraft:stonecutting",
                    "ingredient": full_id,
                    "result": {"count": 1, "id": ingredient},
                },
            )
            recipe_count += 2

    # Vanilla block tags (allowed namespace: minecraft)
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json", {"values": pickaxe})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "needs_diamond_tool.json", {"values": needs_diamond})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "dragon_immune.json", {"values": dragon_immune})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "infiniburn_overworld.json", {"values": infiniburn})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "stone_bricks.json", {"values": stone_bricks_tag})

    # Mod-owned tags (moved from legacy plural `tags/blocks/` and foreign `xycraft` namespace)
    cc.write_json(MOD_DIR / "data" / MOD_ID / "tags" / "block" / "purpur_blocks.json", {"values": purpur_tag})
    cc.write_json(MOD_DIR / "data" / MOD_ID / "tags" / "item" / "crafting_groups" / "tuff.json", {"values": tuff_group})
    cc.write_json(MOD_DIR / "data" / MOD_ID / "tags" / "item" / "groupings" / "smooth_stone.json", {"values": smooth_stone_group})
    for tag_name, members in MEKANISM_CONNECTED_TAGS.items():
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "tags" / "block" / "connected" / "mekanism" / f"{tag_name}.json",
            {"values": [{"id": m, "required": False} for m in members]},
        )

    # Creative tab matching OverrideCreativeTab (itemGroup.xycraft_override_tab, icon chiseled_stone_bricks_red).
    cc.write_json(
        MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / "xycraft_override_tab.json",
        {
            "title": "itemGroup.xycraft_override_tab",
            "icon": f"{MOD_ID}:chiseled_stone_bricks_red",
            "items": tab_items,
        },
    )

    active_recipes = recipe_count if args.with_xycraft_world_recipes else 4
    staged_note = "" if args.with_xycraft_world_recipes else f" ({recipe_count - 4} xycraft_world shaped staged in optional_data/)"
    print(
        f"[ARR_USE_JAR] Generated {block_count} blocks, {model_count} clean-room block models, "
        f"{len(CLOUD_PALETTE)} procedural cloud textures, {block_count} item defs, "
        f"{block_count} loot tables (26.4.1), {active_recipes} active recipes{staged_note}, "
        f"1 creative tab, 5 minecraft tags, 8 mod tags (zero upstream assets copied)."
    )


if __name__ == "__main__":
    main()
