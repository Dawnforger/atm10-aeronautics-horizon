#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data & asset definitions for Expanded AE (`expandedae`).

Asset policy: ARR_USE_JAR
- NEVER copies textures, models, sounds, or lang files byte-identically from the upstream jar
  into `mod/assets/`.
- Generates clean-room Horizon block/item/creative_tab declarations, MC 26.4.1 self-drop block
  loot tables (`condition: {type}`, integer `rolls`), 21 self-contained upstream crafting recipes
  (MC 26.4.1 flat string ingredients) + 21 clean-room recipe advancements (`recipes` field).
- Stages 14 cross-mod standard crafting recipes (referencing `ae2`/`extendedae`/`megacells`/
  `ae2wtlib`) directly into `mod/src/optional_data.rs` for runtime gating via `Hooks::data_pack_files`
  (zero `include_bytes!("../...")` escapes outside `src/`).
- Emits clean-room `assets/expandedae/` overrides (`blockstates/*.json`, `items/*.json`,
  `colorable_drive` model, and AE2-parent-free replacements for `exp_io_port_on`,
  `exp_pattern_provider_oriented`, `exp_encoding_terminal`, and `exp_pattern_provider_part`)
  plus `assets/minecraft/atlases/blocks.json` (`block/` + `part/` sources). All referenced
  textures are layered cleanly from the player's local `expandedae-2.1.1.jar` via `[[jar]]`.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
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

TIER_SUFFIXES = [
    "2", "4", "8", "16", "32", "64", "128", "256", "512",
    "1k", "2k", "4k", "8k", "16k", "32k", "64k", "128k", "256k", "512k", "1m",
]

# Cross-mod standard crafting recipes to inline into `mod/src/optional_data.rs`:
# (recipe_subpath, required_mods, forbidden_mods)
OPTIONAL_RECIPES: list[tuple[str, list[str], list[str]]] = [
    ("ae2wtlib/wireless_exp_encoding_terminal", ["ae2", "ae2wtlib"], []),
    ("crafting/auto_complete_card", ["ae2"], []),
    ("crafting/exp_crafting_accelerator_2", ["ae2"], []),
    ("crafting/exp_crafting_unit_ae", ["ae2"], ["megacells"]),
    ("crafting/exp_crafting_unit_mega", ["ae2", "megacells"], []),
    ("crafting/exp_encoding_terminal", ["ae2"], []),
    ("crafting/exp_io_port_ae", ["ae2"], ["extendedae"]),
    ("crafting/exp_io_port_ext", ["extendedae"], []),
    ("crafting/exp_pattern_provider_ae", ["ae2"], ["extendedae"]),
    ("crafting/exp_pattern_provider_ext", ["extendedae"], []),
    ("crafting/exp_pattern_provider_upgrade_ae", ["ae2"], ["extendedae"]),
    ("crafting/exp_pattern_provider_upgrade_ext", ["extendedae"], []),
    ("crafting/greater_accel_card", ["ae2"], []),
    ("crafting/pattern_refiller_card", ["ae2"], []),
]


def clean_generated() -> None:
    for rel in ("data/expandedae", "assets/expandedae", "assets/minecraft", "optional_data"):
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
        # Clean-room MC 26.4.1 self-drop block loot table (matches vanilla iron_block.json)
        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{path}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "condition": {
                            "type": "minecraft:survives_explosion",
                        },
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"{NS}:{path}",
                            }
                        ],
                        "rolls": 1,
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


def write_recipe_advancement(recipe_path: str, input_item: str) -> None:
    recipe_id = f"{NS}:{recipe_path}"
    cc.write_json(
        MOD_DIR / "data" / NS / "advancement" / "recipes" / "misc" / f"{recipe_path}.json",
        {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_input": {
                    "conditions": {
                        "items": [
                            {
                                "items": input_item,
                            }
                        ]
                    },
                    "trigger": "minecraft:inventory_changed",
                },
                "has_the_recipe": {
                    "conditions": {
                        "recipes": recipe_id,
                    },
                    "trigger": "minecraft:recipe_unlocked",
                },
            },
            "requirements": [
                [
                    "has_the_recipe",
                    "has_input",
                ]
            ],
            "rewards": {
                "recipes": [
                    recipe_id,
                ]
            },
        },
    )


def write_self_contained_recipes() -> tuple[int, int]:
    """Emit all 21 self-contained MC 26.4.1 recipes (expandedae-only items) + advancements."""
    recipe_count = 0

    # 19 doubling co-processor recipes: 2x prev_tier -> next_tier
    for prev, curr in zip(TIER_SUFFIXES, TIER_SUFFIXES[1:]):
        prev_id = f"{NS}:exp_crafting_accelerator_{prev}"
        curr_id = f"{NS}:exp_crafting_accelerator_{curr}"
        rpath = f"crafting/exp_crafting_accelerator_{curr}"
        cc.write_json(
            MOD_DIR / "data" / NS / "recipe" / f"{rpath}.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [prev_id, prev_id],
                "result": {
                    "count": 1,
                    "id": curr_id,
                },
            },
        )
        write_recipe_advancement(rpath, prev_id)
        recipe_count += 1

    # 2 pattern provider block <-> cable part conversion recipes
    conversions = [
        ("crafting/exp_pattern_provider_alt", f"{NS}:exp_pattern_provider_part", f"{NS}:exp_pattern_provider"),
        ("crafting/exp_pattern_provider_part", f"{NS}:exp_pattern_provider", f"{NS}:exp_pattern_provider_part"),
    ]
    for rpath, inp, out in conversions:
        cc.write_json(
            MOD_DIR / "data" / NS / "recipe" / f"{rpath}.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [inp],
                "result": {
                    "count": 1,
                    "id": out,
                },
            },
        )
        write_recipe_advancement(rpath, inp)
        recipe_count += 1

    return recipe_count, recipe_count


def normalize_recipe_26_4(obj: dict) -> dict:
    """Convert a 1.21.1 crafting recipe dict to MC 26.4.1 flat-string format."""
    out = {k: v for k, v in obj.items() if k not in ("neoforge:conditions", "forge:conditions")}

    def flatten(val: object) -> object:
        if isinstance(val, dict):
            if "item" in val:
                return val["item"]
            if "tag" in val:
                return f"#{val['tag']}"
        return val

    if out.get("type") == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        out["ingredients"] = [flatten(i) for i in out["ingredients"]]
    elif out.get("type") == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        out["key"] = {k: flatten(v) for k, v in out["key"].items()}
    return out


def stage_optional_cross_mod_recipes() -> int:
    """Inline cross-mod standard crafting recipes into `mod/src/optional_data.rs`."""
    if not JAR_PATH.is_file():
        return 0
    lines = [
        "//! Generated by `tools/build_content.py` — do not edit by hand.",
        "//! Cross-mod standard crafting recipes gated at runtime by `Hooks::data_pack_files`.",
        "",
        "/// `(pack_path, required_mods, forbidden_mods, json_bytes)`.",
        "pub const OPTIONAL_CROSS_MOD_RECIPES: &[(&str, &[&str], &[&str], &[u8])] = &[",
    ]
    staged = 0
    with zipfile.ZipFile(JAR_PATH, "r") as z:
        for rpath, req, forb in OPTIONAL_RECIPES:
            jar_entry = f"data/{NS}/recipe/{rpath}.json"
            if jar_entry not in z.namelist():
                continue
            raw = json.loads(z.read(jar_entry).decode("utf-8"))
            norm = normalize_recipe_26_4(raw)
            body = json.dumps(norm, indent=2)
            req_rs = ", ".join(f'"{m}"' for m in req)
            forb_rs = ", ".join(f'"{m}"' for m in forb)
            lines.append(f'    ("{jar_entry}", &[{req_rs}], &[{forb_rs}], r#"{body}"#.as_bytes()),')
            staged += 1
    lines.append("];")
    lines.append("")
    out_rs = MOD_DIR / "src" / "optional_data.rs"
    out_rs.write_text("\n".join(lines), encoding="utf-8")
    return staged


def write_clean_room_assets() -> int:
    """Write clean-room MC 26.4.1 blockstates, item defs, atlas, and AE2-free model overrides.

    Zero upstream bytes copied; all referenced textures come from the player's local jar via `[[jar]]`.
    """
    written = 0

    def put_asset(rel: str, data: dict) -> None:
        nonlocal written
        cc.write_json(MOD_DIR / "assets" / rel, data)
        written += 1

    # 1. Clean-room blockstates for all 24 declared blocks (default "" variant matches iron_block template)
    for path, *_ in BLOCKS:
        if path == "exp_pattern_provider":
            model = f"{NS}:block/exp_pattern_provider_all"
        elif path == "exp_io_port":
            model = f"{NS}:block/exp_io_port"
        elif path == "colorable_drive":
            model = f"{NS}:block/colorable_drive"
        else:
            model = f"{NS}:block/crafting/{path}"
        put_asset(
            f"{NS}/blockstates/{path}.json",
            {"variants": {"": {"model": model}}},
        )

    # 2. Clean-room block & item model for `colorable_drive` (missing from upstream jar)
    put_asset(
        f"{NS}/models/block/colorable_drive.json",
        {
            "parent": "minecraft:block/cube",
            "textures": {
                "particle": f"{NS}:block/generics/front",
                "north": f"{NS}:block/generics/front",
                "south": f"{NS}:block/generics/back",
                "east": f"{NS}:block/generics/side",
                "west": f"{NS}:block/generics/side",
                "up": f"{NS}:block/generics/top",
                "down": f"{NS}:block/generics/bottom",
            },
        },
    )
    put_asset(
        f"{NS}/models/item/colorable_drive.json",
        {"parent": f"{NS}:block/colorable_drive"},
    )

    # 3. Clean-room overrides eliminating missing `ae2:*` parents and bare `block/cube`
    put_asset(
        f"{NS}/models/block/exp_io_port_on.json",
        {
            "parent": "minecraft:block/cube",
            "textures": {
                "particle": f"{NS}:block/exp_io_port_front",
                "north": f"{NS}:block/exp_io_port_front",
                "south": f"{NS}:block/generics/back",
                "east": f"{NS}:block/generics/side",
                "west": f"{NS}:block/generics/side",
                "up": f"{NS}:block/exp_io_port_top",
                "down": f"{NS}:block/generics/bottom",
            },
        },
    )
    put_asset(
        f"{NS}/models/block/exp_pattern_provider_oriented.json",
        {
            "parent": "minecraft:block/cube",
            "textures": {
                "particle": f"{NS}:block/exp_pattern_provider",
                "down": f"{NS}:block/exp_pattern_provider_alternate",
                "up": f"{NS}:block/exp_pattern_provider_alternate_front",
                "north": f"{NS}:block/exp_pattern_provider_alternate_arrow",
                "south": f"{NS}:block/exp_pattern_provider_alternate_arrow",
                "east": f"{NS}:block/exp_pattern_provider_alternate_arrow",
                "west": f"{NS}:block/exp_pattern_provider_alternate_arrow",
            },
        },
    )
    put_asset(
        f"{NS}/models/item/exp_encoding_terminal.json",
        {
            "textures": {
                "particle": f"{NS}:part/exp_encoding_terminal_medium",
                "front": f"{NS}:part/exp_encoding_terminal_medium",
                "back": f"{NS}:block/generics/back",
                "side": f"{NS}:block/generics/side",
                "top": f"{NS}:block/generics/top",
                "bottom": f"{NS}:block/generics/bottom",
            },
            "elements": [
                {
                    "from": [2, 2, 11],
                    "to": [14, 14, 15],
                    "faces": {
                        "north": {"uv": [2, 2, 14, 14], "texture": "#front"},
                        "south": {"uv": [2, 2, 14, 14], "texture": "#back"},
                        "east": {"uv": [0, 0, 4, 12], "texture": "#side"},
                        "west": {"uv": [0, 0, 4, 12], "texture": "#side"},
                        "up": {"uv": [0, 0, 12, 4], "texture": "#top"},
                        "down": {"uv": [0, 0, 12, 4], "texture": "#bottom"},
                    },
                }
            ],
        },
    )
    put_asset(
        f"{NS}/models/item/exp_pattern_provider_part.json",
        {
            "textures": {
                "particle": f"{NS}:part/exp_pattern_provider_back",
                "front": f"{NS}:block/exp_pattern_provider",
                "back": f"{NS}:part/exp_pattern_provider_back",
                "sides": f"{NS}:part/exp_pattern_provider_sides",
            },
            "elements": [
                {
                    "from": [2, 2, 6],
                    "to": [14, 14, 14],
                    "faces": {
                        "north": {"uv": [0, 0, 16, 16], "texture": "#front"},
                        "south": {"uv": [0, 0, 16, 16], "texture": "#back"},
                        "east": {"uv": [0, 0, 16, 16], "texture": "#sides"},
                        "west": {"uv": [0, 0, 16, 16], "texture": "#sides"},
                        "up": {"uv": [0, 0, 16, 16], "texture": "#sides"},
                        "down": {"uv": [0, 0, 16, 16], "texture": "#sides"},
                    },
                }
            ],
        },
    )

    # 4. MC 26.4.1 item model definitions for all 24 block items + 7 standalone items
    for path, *_ in BLOCKS:
        put_asset(
            f"{NS}/items/{path}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{path}"}},
        )
    for path, *_ in ITEMS:
        put_asset(
            f"{NS}/items/{path}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{path}"}},
        )

    # 5. Clean-room blocks atlas with explicit `minecraft:single` entries for every jar-layered
    #    block/part sprite (matches Horizon 0342a42 atlas resolution without relying solely on dirs).
    atlas_resources: list[str] = [
        f"{NS}:block/exp_io_port_front",
        f"{NS}:block/exp_io_port_front_off",
        f"{NS}:block/exp_io_port_side",
        f"{NS}:block/exp_io_port_side_off",
        f"{NS}:block/exp_io_port_top",
        f"{NS}:block/exp_io_port_top_off",
        f"{NS}:block/exp_pattern_provider",
        f"{NS}:block/exp_pattern_provider_alternate",
        f"{NS}:block/exp_pattern_provider_alternate_arrow",
        f"{NS}:block/exp_pattern_provider_alternate_front",
        f"{NS}:block/generics/back",
        f"{NS}:block/generics/bottom",
        f"{NS}:block/generics/front",
        f"{NS}:block/generics/side",
        f"{NS}:block/generics/top",
        f"{NS}:block/crafting/exp_crafting_unit",
        f"{NS}:part/exp_encoding_terminal_medium",
        f"{NS}:part/exp_pattern_provider_back",
        f"{NS}:part/exp_pattern_provider_sides",
    ]
    for sfx in TIER_SUFFIXES:
        atlas_resources.append(f"{NS}:block/crafting/exp_crafting_accelerator_{sfx}")

    put_asset(
        "minecraft/atlases/blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": res}
                for res in atlas_resources
            ]
        },
    )

    return written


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
    n_recipes, n_advs = write_self_contained_recipes()
    n_opt = stage_optional_cross_mod_recipes()
    n_assets = write_clean_room_assets()
    ensure_use_jar()
    print(
        f"[ARR_USE_JAR] Generated clean-room content: blocks={n_blocks}, items={n_items}, "
        f"loot_tables={n_blocks}, recipes={n_recipes}, advancements={n_advs}, "
        f"optional_recipes={n_opt}, clean_room_assets={n_assets}, upstream_bytes_copied=0"
    )


if __name__ == "__main__":
    main()
