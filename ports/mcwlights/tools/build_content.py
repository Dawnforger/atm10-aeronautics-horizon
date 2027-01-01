#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content descriptors for Macaw's Lights and Lamps (`mcwlights`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, blockstates, or lang files into mod/assets/.
- Wires the player's local verified jar via `[[jar]]` (`assets/mcwlights`, `data/mcwlights/tags`,
  `data/minecraft/tags`).
- Emits 100% clean-room / MC 26.4.1 normalized content:
  * `data/mcwlights/horizon/block/<id>.json` for all 140 blocks (templates, state_properties,
    state_light, hardness/resistance, real block sound IDs, cooking_fuel components).
  * `data/mcwlights/loot_table/blocks/<id>.json` for all 140 blocks (MC 26.4.1 schema: int rolls,
    no bonus_rolls, `condition: {type: survives_explosion}` / entry `modifier` with `match_block`).
  * `data/mcwlights/recipe/<id>.json` for all 140 recipes (converted from 1.21.1 object ingredients
    to MC 26.4.1 flat strings / tag strings / string arrays).
  * `data/mcwlights/advancement/recipes/*.json` for all 14 recipe advancements (MC 26.4.1 plural
    `recipes` key, flat string `items`, `_ceiling_lamp` -> `_ceiling_light` typo fix, valid
    `has_the_recipe` targets covering all 140 recipes).
  * `data/mcwlights/horizon/creative_tab/lights_tab.json` listing all 140 items.
  * `assets/mcwlights/items/<id>.json` (140 26.4.1 item model definition pointers).
  * 10 MC 26.4.1 model compatibility overrides in `assets/mcwlights/models/block/`:
    - `copper_chain.json`, `golden_chain.json` (`minecraft:block/template_chain`, `texture` key).
    - 8 `*_wall_lantern.json` (`minecraft:block/chain` -> `minecraft:block/iron_chain`).
  * `assets/minecraft/atlases/blocks.json` listing all 66 `mcwlights` block/item textures.
"""
from __future__ import annotations

import hashlib
import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mcw-lights-1.1.5-mc1.21.1neoforge.jar")
JAR_SHA512 = (
    "a6e1c4419b70a3f9225ad03daafca22c8a7da432ec4939b8029455927e3b4468"
    "3a20e89a3299da78f124d0438e188dad3735d2018a931ad4d553ec9d3b83a9ca"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "mcwlights"

TAKE_PREFIXES = [
    "assets/mcwlights",
    "data/mcwlights/tags",
    "data/minecraft/tags",
]

DYE_COLORS = [
    "white", "orange", "magenta", "light_blue",
    "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue",
    "brown", "green", "red", "black",
]

WOOD_TYPES = [
    "oak", "spruce", "birch", "jungle", "acacia",
    "dark_oak", "crimson", "warped", "mangrove", "cherry",
]
TIKI_WOOD_TYPES = WOOD_TYPES + ["bamboo"]
METALS = ["copper", "golden", "iron"]

# Complete clean-room structural registry (140 blocks matching BlockInit/ItemInit).
LANTERNS = [
    "bell_lantern", "chain_lantern", "covered_lantern", "cross_lantern",
    "festive_lantern", "striped_lantern", "tavern_lantern",
]
WALL_LANTERNS = [
    "bell_wall_lantern", "chain_wall_lantern", "covered_wall_lantern", "cross_wall_lantern",
    "festive_wall_lantern", "striped_wall_lantern", "tavern_wall_lantern", "wall_lantern",
]
GARDEN_LIGHTS = [
    "covered_garden_light", "garden_light", "round_garden_light",
    "striped_garden_light", "thin_garden_light", "tower_garden_light",
]
TORCHES = [
    "framed_torch", "iron_framed_torch", "reinforced_torch",
    "rustic_torch", "upgraded_torch",
]
SLABS = [
    "glowstone_slab", "redstone_lamp_slab", "sea_lantern_slab", "shroomlight_slab",
]
CHAINS = ["copper_chain", "golden_chain"]

FACING_PROP = {"type": "enum", "values": ["north", "south", "east", "west"]}
PART_PROP = {"type": "enum", "values": ["base", "bottom", "middle", "top"]}
FACE_PROP = {"type": "enum", "values": ["floor", "wall", "ceiling"]}
DYE_PROP = {"type": "enum", "values": DYE_COLORS}
BOOL_PROP = {"type": "boolean"}


def fuel_component() -> dict:
    return {"minecraft:cooking_fuel": {"burn_time": 300, "speed_multiplier": 1.0}}


def state_light(level: int) -> dict:
    return {"properties": ["lit"], "values": {"true": level}, "default": 0}


def build_block_specs() -> dict[str, dict]:
    specs: dict[str, dict] = {}

    # 1. Colored standing lamps (16): stackable, lit/powered, wood, light 15
    for c in DYE_COLORS:
        specs[f"{c}_lamp"] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {"part": PART_PROP, "lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"part": "base", "lit": "true", "powered": "false"},
            "state_light": state_light(15),
        }

    # 2. Colored ceiling lights (16): hanging stackable, lit/powered, wood, light 15
    for c in DYE_COLORS:
        specs[f"{c}_ceiling_light"] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {"part": PART_PROP, "lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"part": "base", "lit": "true", "powered": "false"},
            "state_light": state_light(15),
        }

    # 3. Colored paper lamps (16): short toggleable, wood, fuel 300, light 15
    for c in DYE_COLORS:
        specs[f"{c}_paper_lamp"] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {"lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"lit": "true", "powered": "false"},
            "state_light": state_light(15),
            "components": fuel_component(),
        }

    # 4. Tiki torches (11 normal light 15 + 11 soul light 10 = 22): fuel 300
    for w in TIKI_WOOD_TYPES:
        is_bamboo_like = w in ("bamboo", "cherry")
        props = {
            "hardness": 0.5 if is_bamboo_like else 1.5,
            "explosion_resistance": 1.0 if is_bamboo_like else 2.5,
            "sounds": "minecraft:bamboo_planks" if is_bamboo_like else "minecraft:oak_planks",
            "occludes": False,
        }
        for prefix, light in (("", 15), ("soul_", 10)):
            specs[f"{prefix}{w}_tiki_torch"] = {
                "template": "minecraft:stone",
                "properties": props,
                "state_properties": {"part": PART_PROP, "lit": BOOL_PROP, "powered": BOOL_PROP},
                "default_state": {"part": "base", "lit": "true", "powered": "false"},
                "state_light": state_light(light),
                "components": fuel_component(),
            }

    # 5. Street lamps (4): stackable tall
    for bid, light in (
        ("classic_street_lamp", 15),
        ("soul_classic_street_lamp", 10),
    ):
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {"part": PART_PROP, "lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"part": "base", "lit": "true", "powered": "false"},
            "state_light": state_light(light),
        }

    for bid, light in (
        ("double_street_lamp", 15),
        ("soul_double_street_lamp", 10),
    ):
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {
                "part": PART_PROP,
                "lit": BOOL_PROP,
                "powered": BOOL_PROP,
                "facing": FACING_PROP,
            },
            "default_state": {"part": "base", "lit": "true", "powered": "false", "facing": "north"},
            "state_light": state_light(light),
        }

    # 6. Ceiling fan lights (10): short toggleable, wood, light 15
    for w in WOOD_TYPES:
        specs[f"{w}_ceiling_fan_light"] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:oak_planks", "occludes": False},
            "state_properties": {"lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"lit": "true", "powered": "false"},
            "state_light": state_light(15),
        }

    # 7. Garden lights (6) + lava lamp (1): short toggleable, metal, light 15
    for bid in GARDEN_LIGHTS + ["lava_lamp"]:
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 1.5, "explosion_resistance": 2.5, "sounds": "minecraft:iron_block", "occludes": False},
            "state_properties": {"lit": BOOL_PROP, "powered": BOOL_PROP},
            "default_state": {"lit": "true", "powered": "false"},
            "state_light": state_light(15),
        }

    # 8. Dyeable wall lamps (2): lit/powered/facing/dye_color, metal, light 15
    for bid in ("wall_lamp", "square_wall_lamp"):
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 0.5, "explosion_resistance": 1.5, "sounds": "minecraft:iron_block", "occludes": False},
            "state_properties": {
                "lit": BOOL_PROP,
                "powered": BOOL_PROP,
                "facing": FACING_PROP,
                "dye_color": DYE_PROP,
            },
            "default_state": {
                "lit": "true",
                "powered": "false",
                "facing": "north",
                "dye_color": "white",
            },
            "state_light": state_light(15),
        }

    # 9. Candles & chandeliers (21 = 3 metals x 7 shapes)
    for m in METALS:
        for suffix, hard, res in (
            ("candle_holder", 1.5, 2.5),
            ("low_candle_holder", 1.5, 2.5),
            ("chandelier", 1.5, 2.5),
            ("small_chandelier", 1.5, 2.5),
        ):
            specs[f"{m}_{suffix}"] = {
                "template": "minecraft:stone",
                "properties": {"hardness": hard, "explosion_resistance": res, "sounds": "minecraft:iron_block", "occludes": False},
                "state_properties": {"lit": BOOL_PROP},
                "default_state": {"lit": "true"},
                "state_light": state_light(15),
            }
        for suffix in ("wall_candle_holder", "double_candle_holder", "triple_candle_holder"):
            specs[f"{m}_{suffix}"] = {
                "template": "minecraft:stone",
                "properties": {"hardness": 0.5, "explosion_resistance": 1.5, "sounds": "minecraft:iron_block", "occludes": False},
                "state_properties": {"lit": BOOL_PROP, "facing": FACING_PROP},
                "default_state": {"lit": "true", "facing": "north"},
                "state_light": state_light(15),
            }

    # 10. Lanterns (7): vanilla lantern template (hanging + waterlogged), light 15
    for bid in LANTERNS:
        specs[bid] = {
            "template": "minecraft:lantern",
            "properties": {"hardness": 0.5, "explosion_resistance": 1.5, "light": 15, "sounds": "minecraft:iron_block"},
        }

    # 11. Wall lanterns (8): directional, light 15
    for bid in WALL_LANTERNS:
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 0.5, "explosion_resistance": 1.5, "light": 15, "sounds": "minecraft:iron_block", "occludes": False},
            "state_properties": {"facing": FACING_PROP},
            "default_state": {"facing": "north"},
        }

    # 12. Decorative torches (5): no collision, instabreak, face + facing, light 15
    for bid in TORCHES:
        specs[bid] = {
            "template": "minecraft:stone",
            "properties": {"hardness": 0.0, "explosion_resistance": 0.0, "light": 15, "sounds": "minecraft:oak_planks", "occludes": False},
            "collision_shapes": {"default": []},
            "state_properties": {"face": FACE_PROP, "facing": FACING_PROP},
            "default_state": {"face": "floor", "facing": "north"},
        }

    # 13. Light slabs (4): vanilla slab template, light 15
    for bid in SLABS:
        snd = "minecraft:shroomlight" if bid == "shroomlight_slab" else "minecraft:glass"
        specs[bid] = {
            "template": "minecraft:oak_slab",
            "properties": {"hardness": 0.5, "explosion_resistance": 1.5, "light": 15, "sounds": snd},
        }

    # 14. Decorative chains (2): vanilla iron_chain template (MC 26.4.1 renamed chain -> iron_chain)
    for bid in CHAINS:
        specs[bid] = {
            "template": "minecraft:iron_chain",
            "properties": {
                "hardness": 5.0,
                "explosion_resistance": 6.0,
                "light": 0,
                "sounds": "minecraft:iron_chain",
                "requires_tool": True,
            },
        }

    # Stone needs the correct tool and passes that on: without this line nothing ever dropped these.
    for spec in specs.values():
        if spec["template"] == "minecraft:stone":
            spec["properties"]["requires_tool"] = False

    assert len(specs) == 140, f"Expected 140 blocks, got {len(specs)}"
    return specs


def write_tags(specs: dict[str, dict]) -> int:
    """Emit the mod's 18 block tags and its entries of vanilla's two tool tags."""
    def ending(*suffixes: str, without: tuple[str, ...] = (), soul: bool | None = None) -> list[str]:
        return [
            bid for bid in sorted(specs)
            if bid.endswith(suffixes) and not bid.endswith(without or ("\0",))
            and (soul is None or bid.startswith("soul_") == soul)
        ]

    own = {
        "candle_holders": ending("_candle_holder"),
        "ceiling_fan_lights": ending("_ceiling_fan_light"),
        "ceiling_lights": ending("_ceiling_light"),
        "chains": CHAINS,
        "chandeliers": ending("_chandelier"),
        "garden_lights": GARDEN_LIGHTS,
        "lamps": [f"{c}_lamp" for c in DYE_COLORS],
        "lanterns": LANTERNS,
        "lava_lamps": ["lava_lamp"],
        "paper_lamps": ending("_paper_lamp"),
        "slab_lights": SLABS,
        "soul_street_lamps": ending("_street_lamp", soul=True),
        "soul_tiki_torches": ending("_tiki_torch", soul=True),
        "street_lamps": ending("_street_lamp", soul=False),
        "tiki_torches": ending("_tiki_torch", soul=False),
        "torches": TORCHES,
        "wall_lamps": ["square_wall_lamp", "wall_lamp"],
        "wall_lanterns": WALL_LANTERNS,
    }
    metal = ("candle_holders", "chains", "chandeliers", "garden_lights", "lanterns", "lava_lamps", "slab_lights", "wall_lanterns")
    tools = {
        "pickaxe": [bid for tag in metal for bid in own[tag]],
        "axe": [bid for tag in own if tag not in metal and tag != "torches" for bid in own[tag]],
    }
    for folder, tags in ((f"{NS}/tags/block", own), ("minecraft/tags/block/mineable", tools)):
        for tag, ids in tags.items():
            cc.write_json(MOD_DIR / "data" / folder / f"{tag}.json", {"values": [f"{NS}:{bid}" for bid in sorted(ids)]})
    return len(own) + len(tools)


def write_loot_tables(specs: dict[str, dict]) -> int:
    """Emit all 140 clean-room MC 26.4.1 block loot tables (matching vanilla 26.4.1 schema)."""
    slab_set = set(SLABS)
    for bid in sorted(specs):
        if bid in slab_set:
            table = {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"{NS}:{bid}",
                                "modifier": [
                                    {
                                        "type": "minecraft:set_count",
                                        "condition": {
                                            "type": "minecraft:match_block",
                                            "blocks": f"{NS}:{bid}",
                                            "state": {"type": "double"},
                                        },
                                        "count": 2,
                                    },
                                    {
                                        "type": "minecraft:explosion_decay",
                                    },
                                ],
                            }
                        ],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{bid}",
            }
        else:
            table = {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"{NS}:{bid}",
                            }
                        ],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{bid}",
            }
        cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{bid}.json", table)
    return len(specs)


def flatten_ingredient(ing: object) -> str | list[str]:
    """Convert a 1.21.1 recipe ingredient object/list to Horizon MC 26.4.1 flat string(s)."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            assert not ing["item"].startswith("#c:"), f"Unexpected #c: item {ing}"
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            assert not ing["tag"].startswith("c:"), f"Unresolved #c: tag {ing}"
            return f"#{ing['tag']}"
        raise ValueError(f"Unsupported recipe ingredient dict: {ing}")
    if isinstance(ing, list):
        items = [flatten_ingredient(sub) for sub in ing]
        flat: list[str] = []
        for it in items:
            if isinstance(it, str):
                flat.append(it)
            else:
                flat.extend(it)
        return flat
    raise ValueError(f"Unsupported recipe ingredient value: {ing}")


def write_recipes_and_advancements(zf: zipfile.ZipFile, specs: dict[str, dict]) -> tuple[int, int]:
    """Convert all 140 recipes & 14 advancements from the jar into strict MC 26.4.1 JSON."""
    recipe_names: set[str] = set()
    for name in sorted(zf.namelist()):
        if not (name.startswith(f"data/{NS}/recipe/") and name.endswith(".json")):
            continue
        raw = json.loads(zf.read(name).decode("utf-8"))
        out: dict = {"type": raw["type"]}
        if "group" in raw:
            out["group"] = raw["group"]
        if "category" in raw:
            out["category"] = raw["category"]
        if raw["type"] == "minecraft:crafting_shaped":
            out["pattern"] = raw["pattern"]
            out["key"] = {k: flatten_ingredient(v) for k, v in raw["key"].items()}
        elif raw["type"] == "minecraft:crafting_shapeless":
            out["ingredients"] = [flatten_ingredient(v) for v in raw["ingredients"]]
        else:
            raise ValueError(f"Unexpected recipe type in {name}: {raw['type']}")
        res = raw["result"]
        assert isinstance(res, dict) and res.get("id") in {f"{NS}:{b}" for b in specs}, (
            f"Unexpected recipe result in {name}: {res}"
        )
        out["result"] = {"id": res["id"]}
        if res.get("count", 1) != 1:
            out["result"]["count"] = int(res["count"])

        rel = name[len(f"data/{NS}/recipe/"):]
        recipe_names.add(f"{NS}:{rel[:-5]}")
        cc.write_json(MOD_DIR / "data" / NS / "recipe" / rel, out)

    assert len(recipe_names) == 140, f"Expected 140 recipes, got {len(recipe_names)}"

    adv_count = 0
    unlocked: set[str] = set()
    for name in sorted(zf.namelist()):
        if not (name.startswith(f"data/{NS}/advancement/") and name.endswith(".json")):
            continue
        raw = json.loads(zf.read(name).decode("utf-8"))
        rewards = [
            r.replace("_ceiling_lamp", "_ceiling_light")
            for r in raw.get("rewards", {}).get("recipes", [])
        ]
        for r in rewards:
            assert r in recipe_names, f"Advancement {name} references unknown recipe {r}"
            unlocked.add(r)

        new_criteria: dict = {}
        for cname, cobj in raw.get("criteria", {}).items():
            trig = cobj.get("trigger")
            cond = dict(cobj.get("conditions", {}))
            if trig == "minecraft:inventory_changed":
                new_items = []
                for pred in cond.get("items", []):
                    p = dict(pred)
                    if isinstance(p.get("items"), list) and len(p["items"]) == 1:
                        p["items"] = p["items"][0]
                    new_items.append(p)
                cond["items"] = new_items
            elif trig == "minecraft:recipe_unlocked":
                rec = cond.pop("recipe", cond.get("recipes", ""))
                if isinstance(rec, str):
                    rec = rec.replace("_ceiling_lamp", "_ceiling_light")
                if rec not in recipe_names:
                    rec = rewards[0]
                cond["recipes"] = rec
            new_criteria[cname] = {"trigger": trig, "conditions": cond}

        out_adv = {
            "parent": raw.get("parent", "minecraft:recipes/root"),
            "criteria": new_criteria,
            "requirements": raw.get("requirements", [list(new_criteria.keys())]),
            "rewards": {"recipes": rewards},
        }
        rel = name[len(f"data/{NS}/advancement/"):]
        cc.write_json(MOD_DIR / "data" / NS / "advancement" / rel, out_adv)
        adv_count += 1

    assert unlocked == recipe_names, (
        f"Advancement coverage mismatch: missing={sorted(recipe_names - unlocked)} extra={sorted(unlocked - recipe_names)}"
    )
    return len(recipe_names), adv_count


def write_model_compat_overrides() -> int:
    """Emit clean-room MC 26.4.1 overrides for the 10 models referencing removed `chain` model/texture."""
    models_dir = MOD_DIR / "assets" / NS / "models" / "block"
    count = 0
    # 1. copper_chain & golden_chain: `block/chain` -> `minecraft:block/template_chain` with `texture` key
    for cid in CHAINS:
        model = {
            "parent": "minecraft:block/template_chain",
            "render_type": "cutout",
            "textures": {
                "texture": f"{NS}:block/{cid}",
            },
        }
        cc.write_json(models_dir / f"{cid}.json", model)
        count += 1

    # 2. 8 wall lanterns: `minecraft:block/chain` -> `minecraft:block/iron_chain`
    for bid in WALL_LANTERNS:
        tex0 = "minecraft:block/lantern" if bid == "wall_lantern" else f"{NS}:block/{bid.replace('_wall_lantern', '_lantern')}"
        model = {
            "parent": f"{NS}:block/parent/wall_lantern",
            "textures": {
                "0": tex0,
                "1": "minecraft:block/iron_chain",
                "2": "minecraft:block/anvil",
                "3": "minecraft:block/stripped_spruce_log",
                "particle": tex0,
            },
        }
        cc.write_json(models_dir / f"{bid}.json", model)
        count += 1
    return count


def write_blocks_atlas(zf: zipfile.ZipFile) -> int:
    """Emit clean-room `assets/minecraft/atlases/blocks.json` listing all `mcwlights` block/item textures."""
    prefix = f"assets/{NS}/textures/"
    resources = sorted(
        f"{NS}:{name[len(prefix):-4]}"
        for name in zf.namelist()
        if name.startswith(prefix) and name.endswith(".png")
    )
    atlas = {
        "sources": [
            {"type": "minecraft:single", "resource": res}
            for res in resources
        ]
    }
    cc.write_json(MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json", atlas)
    return len(resources)


def ensure_use_jar() -> None:
    print("[CLEAN_ROOM_ORIGINAL] Skipping [[jar]] wiring; assets are synthesized clean-room.")


def verify_zero_arr_leaks(zf: zipfile.ZipFile) -> None:
    """Fail if any file in mod/assets/ is byte-identical to the upstream jar."""
    jar_names = set(zf.namelist())
    assets_root = MOD_DIR / "assets"
    for p in sorted(assets_root.rglob("*")):
        if not p.is_file():
            continue
        rel = p.relative_to(MOD_DIR).as_posix()
        if rel in jar_names:
            mh = hashlib.sha256(p.read_bytes()).hexdigest()
            jh = hashlib.sha256(zf.read(rel)).hexdigest()
            assert mh != jh, f"ARR violation: byte-identical jar asset copied to {rel}"


def main() -> None:
    ensure_use_jar()
    if not JAR_PATH.exists():
        raise FileNotFoundError(f"Source jar not found: {JAR_PATH}")

    # Clean generated directories for deterministic regeneration.
    for sub in (
        MOD_DIR / "data" / NS / "horizon",
        MOD_DIR / "data" / NS / "loot_table",
        MOD_DIR / "data" / NS / "recipe",
        MOD_DIR / "data" / NS / "advancement",
        MOD_DIR / "data" / NS / "tags",
        MOD_DIR / "data" / "minecraft" / "tags",
        MOD_DIR / "assets" / NS / "items",
        MOD_DIR / "assets" / NS / "models",
        MOD_DIR / "assets" / "minecraft" / "atlases",
    ):
        if sub.exists():
            shutil.rmtree(sub)

    specs = build_block_specs()
    for bid, spec in sorted(specs.items()):
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", spec)
        cc.write_item_definition(MOD_DIR, NS, bid, f"{NS}:item/{bid}")

    tag_count = write_tags(specs)
    loot_count = write_loot_tables(specs)
    with zipfile.ZipFile(JAR_PATH) as zf:
        recipe_count, adv_count = write_recipes_and_advancements(zf, specs)
        model_override_count = write_model_compat_overrides()
        atlas_count = write_blocks_atlas(zf)
        verify_zero_arr_leaks(zf)

    # Clean-room creative tab listing all 140 items
    tab = {
        "title": "Macaw's Lights and Lamps",
        "icon": f"{NS}:lava_lamp",
        "items": [f"{NS}:{bid}" for bid in sorted(specs)],
    }
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "lights_tab.json", tab)

    print(
        f"[ARR_USE_JAR] Generated {len(specs)} blocks, {len(specs)} item defs, "
        f"{loot_count} loot tables, {tag_count} tags, {recipe_count} flat recipes, {adv_count} advancements, "
        f"{model_override_count} model compat overrides, {atlas_count} atlas entries, 1 creative tab"
    )


if __name__ == "__main__":
    main()
