#!/usr/bin/env python3
"""Generate clean-room asset overrides and Horizon 26.4.1 data for Forbidden Arcanus.

Asset policy: ARR_USE_JAR
- ZERO upstream textures, models, sounds, or lang files are copied into mod/assets/.
- Client assets layer from the player's local jar via [[jar]] (exact SHA-512 verified).
- Clean-room assets written under mod/assets/:
  * Missing item def (`aureal_tank_max.json`) & `builtin/entity`-free `essence_utrem_jar.json`
  * Horizon 26.4.1 model parent fixes (`magical_farmland`, `magical_farmland_moist`, `template_utrem_jar`)
  * Template-matched blockstate overrides for 10 blocks + clean-room 8x8x8 obsidian skull block models
  * Clean-room en_us.json containing ONLY keys absent from the upstream jar
- Gameplay data written under mod/data/:
  * 139 block loot tables converted to MC 26.4.1 schema (singular condition, int rolls, modifier, match_block)
  * 168 vanilla-compatible recipes (flat string ingredients, all #c: tags resolved to concrete items)
  * Block/item tags (minecraft + forbidden_arcanus, foreign refs removed or marked required: false)
  * Recipe unlock advancements matching MC 26.4.1 schema
"""
from __future__ import annotations

import json
import re
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/forbidden_arcanus-1.21.1-2.6.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# Concrete replacements for NeoForge `#c:` item tags in active recipes so Horizon
# never reports `recipes: invalid ingredient` when running standalone.
C_TAG_MAP: dict[str, str] = {
    "c:chests/wooden": "minecraft:chest",
    "c:dyes/black": "minecraft:black_dye",
    "c:dyes/blue": "minecraft:blue_dye",
    "c:dyes/brown": "minecraft:brown_dye",
    "c:dyes/cyan": "minecraft:cyan_dye",
    "c:dyes/gray": "minecraft:gray_dye",
    "c:dyes/green": "minecraft:green_dye",
    "c:dyes/light_blue": "minecraft:light_blue_dye",
    "c:dyes/light_gray": "minecraft:light_gray_dye",
    "c:dyes/lime": "minecraft:lime_dye",
    "c:dyes/magenta": "minecraft:magenta_dye",
    "c:dyes/orange": "minecraft:orange_dye",
    "c:dyes/pink": "minecraft:pink_dye",
    "c:dyes/purple": "minecraft:purple_dye",
    "c:dyes/red": "minecraft:red_dye",
    "c:dyes/white": "minecraft:white_dye",
    "c:dyes/yellow": "minecraft:yellow_dye",
    "c:gems/diamond": "minecraft:diamond",
    "c:glass_blocks/colorless": "minecraft:glass",
    "c:ingots/deorum": "forbidden_arcanus:deorum_ingot",
    "c:ingots/gold": "minecraft:gold_ingot",
    "c:ingots/iron": "minecraft:iron_ingot",
    "c:mushrooms": "minecraft:brown_mushroom",
    "c:nuggets/deorum": "forbidden_arcanus:deorum_nugget",
    "c:rods/wooden": "minecraft:stick",
}

OBSIDIAN_SKULL_VARIANTS = [
    ("obsidian_skull", "obsidian_skull"),
    ("obsidian_wall_skull", "obsidian_skull"),
    ("aurealic_obsidian_skull", "aurealic_obsidian_skull"),
    ("aurealic_obsidian_wall_skull", "aurealic_obsidian_skull"),
    ("cracked_obsidian_skull", "cracked_obsidian_skull"),
    ("cracked_obsidian_wall_skull", "cracked_obsidian_skull"),
    ("eternal_obsidian_skull", "eternal_obsidian_skull"),
    ("eternal_obsidian_wall_skull", "eternal_obsidian_skull"),
    ("fading_obsidian_skull", "fading_obsidian_skull"),
    ("fading_obsidian_wall_skull", "fading_obsidian_skull"),
    ("fragmented_obsidian_skull", "fragmented_obsidian_skull"),
    ("fragmented_obsidian_wall_skull", "fragmented_obsidian_skull"),
]

# Clean-room English display names ONLY for registry entries missing from the jar en_us.json.
MISSING_BLOCK_NAMES: dict[str, str] = {
    "aurealic_obsidian_wall_skull": "Aurealic Obsidian Skull",
    "black_hole": "Black Hole",
    "clibano_center": "Clibano Center",
    "clibano_corner": "Clibano Corner",
    "clibano_main_part": "Clibano Combustion",
    "clibano_side_horizontal": "Clibano Side",
    "clibano_side_vertical": "Clibano Side",
    "cracked_obsidian_wall_skull": "Cracked Obsidian Skull",
    "desk": "Desk",
    "essence_utrem_jar": "Essence Utrem Jar",
    "eternal_obsidian_wall_skull": "Eternal Obsidian Skull",
    "fading_obsidian_wall_skull": "Fading Obsidian Skull",
    "forbiddenomicon": "Forbiddenomicon",
    "fragmented_obsidian_wall_skull": "Fragmented Obsidian Skull",
    "hephaestus_forge_tier_1": "Hephaestus Forge (Tier 1)",
    "hephaestus_forge_tier_2": "Hephaestus Forge (Tier 2)",
    "hephaestus_forge_tier_3": "Hephaestus Forge (Tier 3)",
    "hephaestus_forge_tier_4": "Hephaestus Forge (Tier 4)",
    "hephaestus_forge_tier_5": "Hephaestus Forge (Tier 5)",
    "obsidian_wall_skull": "Obsidian Skull",
    "potted_aurum_sapling": "Potted Aurum Sapling",
    "potted_fungyss": "Potted Fungyss",
    "potted_growing_edelwood": "Potted Growing Edelwood",
    "potted_yellow_orchid": "Potted Yellow Orchid",
    "research_desk": "Research Desk",
    "upwind": "Upwind",
    "whirlwind": "Whirlwind",
}

MISSING_ITEM_NAMES: dict[str, str] = {
    "aureal_tank_max": "Aureal Tank (Max)",
    "blood_test_tube": "Blood Test Tube",
    "edelwood_powder_snow_bucket": "Edelwood Powder Snow Bucket",
    "lens_of_veritatis": "Lens of Veritatis",
}


def write_json(path: Path, obj: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_clean_room_assets(zf: zipfile.ZipFile) -> dict[str, int]:
    """Write minimal clean-room asset overrides (items, blockstates, missing parents, missing lang)."""
    assets_root = MOD_DIR / "assets" / "forbidden_arcanus"
    for sub in ("blockstates", "models", "lang"):
        d = assets_root / sub
        if d.exists():
            shutil.rmtree(d)

    counts = {"items": 0, "blockstates": 0, "models": 0, "lang_keys": 0}

    # 1. Item definition overrides
    write_json(
        assets_root / "items" / "aureal_tank_max.json",
        {"model": {"type": "minecraft:model", "model": "forbidden_arcanus:item/aureal_tank/aureal_tank_max"}},
    )
    write_json(
        assets_root / "items" / "essence_utrem_jar.json",
        {"model": {"type": "minecraft:model", "model": "forbidden_arcanus:block/utrem_jar"}},
    )
    counts["items"] = 2

    # 2. Missing parent model overrides (Horizon 0342a42 lacks template_farmland and builtin/entity)
    write_json(
        assets_root / "models" / "item" / "template_utrem_jar.json",
        {"parent": "forbidden_arcanus:block/utrem_jar"},
    )
    write_json(
        assets_root / "models" / "block" / "magical_farmland.json",
        {
            "parent": "minecraft:block/template_cube_bottom_top_indented",
            "textures": {
                "bottom": "forbidden_arcanus:block/magical_dirt",
                "side": "forbidden_arcanus:block/magical_dirt",
                "top": "forbidden_arcanus:block/magical_farmland",
            },
        },
    )
    write_json(
        assets_root / "models" / "block" / "magical_farmland_moist.json",
        {
            "parent": "minecraft:block/template_cube_bottom_top_indented",
            "textures": {
                "bottom": "forbidden_arcanus:block/magical_dirt",
                "side": "forbidden_arcanus:block/magical_dirt",
                "top": "forbidden_arcanus:block/magical_farmland_moist",
            },
        },
    )
    counts["models"] = 3

    # 3. Clean-room 8x8x8 skull cube models (replaces particle-only BER stub in jar)
    skull_models_written: set[str] = set()
    for block_id, tex_name in OBSIDIAN_SKULL_VARIANTS:
        if tex_name not in skull_models_written:
            skull_models_written.add(tex_name)
            tex = f"forbidden_arcanus:block/obsidian_skull/{tex_name}"
            write_json(
                assets_root / "models" / "block" / f"skull_{tex_name}.json",
                {
                    "textures": {"all": tex, "particle": tex},
                    "elements": [
                        {
                            "from": [4, 0, 4],
                            "to": [12, 8, 12],
                            "faces": {
                                "north": {"uv": [2, 2, 4, 4], "texture": "#all"},
                                "east": {"uv": [0, 2, 2, 4], "texture": "#all"},
                                "south": {"uv": [6, 2, 8, 4], "texture": "#all"},
                                "west": {"uv": [4, 2, 6, 4], "texture": "#all"},
                                "up": {"uv": [2, 0, 4, 2], "texture": "#all"},
                                "down": {"uv": [4, 0, 6, 2], "texture": "#all"},
                            },
                        }
                    ],
                },
            )
            counts["models"] += 1
        write_json(
            assets_root / "blockstates" / f"{block_id}.json",
            {"variants": {"": {"model": f"forbidden_arcanus:block/skull_{tex_name}"}}},
        )
        counts["blockstates"] += 1

    # 4. Template-matched blockstate overrides (10 blocks whose jar blockstates have custom/missing props)
    def facing_bs(model: str) -> dict:
        return {
            "variants": {
                "facing=east": {"model": model, "y": 90},
                "facing=north": {"model": model},
                "facing=south": {"model": model, "y": 180},
                "facing=west": {"model": model, "y": 270},
            }
        }

    def axis_bs(model: str) -> dict:
        return {
            "variants": {
                "axis=x": {"model": model, "x": 90, "y": 90},
                "axis=y": {"model": model},
                "axis=z": {"model": model, "x": 90},
            }
        }

    blockstate_overrides: dict[str, dict] = {
        "arcane_crystal_obelisk": {"variants": {"": {"model": "forbidden_arcanus:block/arcane_crystal_obelisk_lower"}}},
        "corrupted_arcane_crystal_obelisk": {"variants": {"": {"model": "forbidden_arcanus:block/corrupted_arcane_crystal_obelisk_lower"}}},
        "arcane_polished_darkstone_pillar": axis_bs("forbidden_arcanus:block/arcane_polished_darkstone_pillar"),
        "edelwood_log": axis_bs("forbidden_arcanus:block/edelwood_log"),
        "carved_edelwood_log": facing_bs("forbidden_arcanus:block/carved_edelwood_log"),
        "clibano_center": {"variants": {"": {"model": "forbidden_arcanus:block/clibano/clibano_center_front_off"}}},
        "clibano_corner": {"variants": {"": {"model": "forbidden_arcanus:block/clibano_corner"}}},
        "clibano_main_part": {"variants": {"": {"model": "forbidden_arcanus:block/clibano_core"}}},
        "clibano_side_horizontal": {"variants": {"": {"model": "forbidden_arcanus:block/clibano_side_horizontal_off"}}},
        "clibano_side_vertical": {"variants": {"": {"model": "forbidden_arcanus:block/clibano_side_vertical_off"}}},
    }
    # Check clibano_center model path in jar (it's clibano_center_front_off, not clibano/clibano_center_front_off)
    if "assets/forbidden_arcanus/models/block/clibano_center_front_off.json" in zf.namelist():
        blockstate_overrides["clibano_center"] = {
            "variants": {"": {"model": "forbidden_arcanus:block/clibano_center_front_off"}}
        }
    for bid, bs in blockstate_overrides.items():
        write_json(assets_root / "blockstates" / f"{bid}.json", bs)
        counts["blockstates"] += 1

    # 5. Clean-room lang file containing ONLY missing keys (never duplicate/copy jar en_us.json)
    jar_lang = json.loads(zf.read("assets/forbidden_arcanus/lang/en_us.json"))
    missing_lang: dict[str, str] = {}
    for bid, label in sorted(MISSING_BLOCK_NAMES.items()):
        k = f"block.forbidden_arcanus.{bid}"
        if k not in jar_lang:
            missing_lang[k] = label
    for iid, label in sorted(MISSING_ITEM_NAMES.items()):
        k = f"item.forbidden_arcanus.{iid}"
        if k not in jar_lang:
            missing_lang[k] = label
    write_json(assets_root / "lang" / "en_us.json", missing_lang)
    counts["lang_keys"] = len(missing_lang)

    # 6. Clean-room block atlas (`assets/minecraft/atlases/blocks.json`) registering
    # every non-GUI block/item sprite (including nested subdirs like block/obsidian_skull/*).
    atlas_sprites = sorted(
        f"forbidden_arcanus:{n[len('assets/forbidden_arcanus/textures/'):-4]}"
        for n in zf.namelist()
        if n.endswith(".png")
        and (
            n.startswith("assets/forbidden_arcanus/textures/block/")
            or n.startswith("assets/forbidden_arcanus/textures/item/")
        )
    )
    write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": [{"type": "minecraft:single", "resource": s} for s in atlas_sprites]},
    )
    counts["atlas_sprites"] = len(atlas_sprites)
    return counts


# ---------------------------------------------------------------------------
# Horizon 26.4.1 Data Conversion
# ---------------------------------------------------------------------------

def _is_silk_touch_cond(c: dict) -> bool:
    if c.get("condition") != "minecraft:match_tool":
        return False
    enchs = c.get("predicate", {}).get("predicates", {}).get("minecraft:enchantments", [])
    return any(e.get("enchantments") == "minecraft:silk_touch" for e in enchs)


def _is_shears_cond(c: dict) -> bool:
    return (
        c.get("condition") == "minecraft:match_tool"
        and c.get("predicate", {}).get("items") == "minecraft:shears"
    )


def convert_cond_26(c: dict) -> object | None:
    """Convert a single 1.21.1 loot condition to Horizon 26.4.1 format."""
    if _is_silk_touch_cond(c):
        return "minecraft:tool/can_silk_touch"
    if _is_shears_cond(c):
        return "minecraft:tool/can_shear"
    ctype = c.get("condition", "")
    if ctype == "minecraft:survives_explosion":
        return {"type": "minecraft:survives_explosion"}
    if ctype == "minecraft:block_state_property":
        block = c.get("block", "")
        props = c.get("properties", {})
        # Obelisks use template amethyst_block (no `part` property).
        if block in ("forbidden_arcanus:arcane_crystal_obelisk", "forbidden_arcanus:corrupted_arcane_crystal_obelisk"):
            return None
        return {"type": "minecraft:match_block", "blocks": block, "state": props}
    if ctype == "minecraft:table_bonus":
        return {
            "type": "minecraft:table_bonus",
            "enchantment": c["enchantment"],
            "chances": c["chances"],
        }
    if ctype == "minecraft:any_of":
        terms = [t for t in (convert_cond_26(x) for x in c.get("terms", [])) if t is not None]
        if not terms:
            return None
        return terms[0] if len(terms) == 1 else {"type": "minecraft:any_of", "terms": terms}
    if ctype == "minecraft:all_of":
        terms = [t for t in (convert_cond_26(x) for x in c.get("terms", [])) if t is not None]
        if not terms:
            return None
        return terms[0] if len(terms) == 1 else {"type": "minecraft:all_of", "terms": terms}
    if ctype == "minecraft:inverted":
        term = convert_cond_26(c.get("term", {}))
        return {"type": "minecraft:inverted", "term": term} if term is not None else None
    if ctype == "minecraft:random_chance":
        return {"type": "minecraft:random_chance", "chance": c["chance"]}
    raise ValueError(f"Unhandled loot condition: {c}")


def fold_conds_26(conds: list[dict]) -> object | None:
    terms = [t for t in (convert_cond_26(c) for c in conds) if t is not None]
    if not terms:
        return None
    return terms[0] if len(terms) == 1 else {"type": "minecraft:all_of", "terms": terms}


def _to_int_if_whole(v: object) -> object:
    if isinstance(v, float) and v.is_integer():
        return int(v)
    if isinstance(v, dict):
        return {k: _to_int_if_whole(val) for k, val in v.items()}
    return v


def convert_func_26(f: dict) -> dict | None:
    ftype = f.get("function", "")
    if ftype == "minecraft:copy_components":
        return None
    if ftype == "minecraft:explosion_decay":
        return {"type": "minecraft:explosion_decay"}
    if ftype == "minecraft:apply_bonus":
        out: dict = {
            "type": "minecraft:apply_bonus",
            "enchantment": f["enchantment"],
            "formula": f["formula"],
        }
        if "parameters" in f:
            out["parameters"] = _to_int_if_whole(f["parameters"])
        return out
    if ftype == "minecraft:set_count":
        out = {"type": "minecraft:set_count", "count": _to_int_if_whole(f["count"])}
        cond = fold_conds_26(f.get("conditions", []))
        if cond is not None:
            out["condition"] = cond
        return out
    if ftype == "minecraft:limit_count":
        return {"type": "minecraft:limit_count", "limit": _to_int_if_whole(f["limit"])}
    raise ValueError(f"Unhandled loot function: {f}")


def convert_entry_26(e: dict) -> dict:
    out: dict = {"type": e["type"]}
    if "name" in e:
        out["name"] = e["name"]
    cond = fold_conds_26(e.get("conditions", []))
    if cond is not None:
        out["condition"] = cond
    if "functions" in e:
        mods = [m for m in (convert_func_26(f) for f in e["functions"]) if m is not None]
        if mods:
            out["modifier"] = mods
    if "children" in e:
        out["children"] = [convert_entry_26(ch) for ch in e["children"]]
    return out


def convert_loot_table_26(lt: dict) -> dict:
    out: dict = {"type": lt.get("type", "minecraft:block")}
    if "pools" in lt:
        pools = []
        for p in lt["pools"]:
            np: dict = {"rolls": int(p.get("rolls", 1))}
            cond = fold_conds_26(p.get("conditions", []))
            if cond is not None:
                np["condition"] = cond
            np["entries"] = [convert_entry_26(e) for e in p.get("entries", [])]
            pools.append(np)
        out["pools"] = pools
    if "random_sequence" in lt:
        out["random_sequence"] = lt["random_sequence"]
    return out


def flatten_ingredient(ing: object) -> str:
    if isinstance(ing, str):
        if ing.startswith("#"):
            tag = ing[1:]
            return C_TAG_MAP.get(tag, ing)
        return ing
    if isinstance(ing, dict):
        if ing.get("type") == "neoforge:components":
            # Simplify NeoForge component-filtered potion ingredient to base item ID.
            return str(ing["items"])
        if "item" in ing:
            return str(ing["item"])
        if "tag" in ing:
            tag = str(ing["tag"])
            return C_TAG_MAP.get(tag, f"#{tag}")
    raise ValueError(f"Unsupported recipe ingredient: {ing}")


def convert_recipe_26(r: dict) -> dict | None:
    rtype = r.get("type", "")
    if rtype.startswith("forbidden_arcanus:"):
        return None
    out: dict = {"type": rtype}
    if "category" in r:
        out["category"] = r["category"]
    if "group" in r:
        out["group"] = r["group"]
    if rtype == "minecraft:crafting_shaped":
        out["pattern"] = r["pattern"]
        out["key"] = {k: flatten_ingredient(v) for k, v in r["key"].items()}
        out["result"] = r["result"]
    elif rtype == "minecraft:crafting_shapeless":
        out["ingredients"] = [flatten_ingredient(v) for v in r["ingredients"]]
        out["result"] = r["result"]
    elif rtype == "minecraft:stonecutting":
        out["ingredient"] = flatten_ingredient(r["ingredient"])
        out["result"] = r["result"]
    elif rtype in ("minecraft:smelting", "minecraft:blasting"):
        out["ingredient"] = flatten_ingredient(r["ingredient"])
        out["result"] = r["result"]
        if "experience" in r:
            out["experience"] = r["experience"]
        if "cookingtime" in r:
            out["cookingtime"] = int(r["cookingtime"])
    elif rtype == "minecraft:smithing_transform":
        out["template"] = flatten_ingredient(r["template"])
        out["base"] = flatten_ingredient(r["base"])
        out["addition"] = flatten_ingredient(r["addition"])
        out["result"] = r["result"]
    else:
        raise ValueError(f"Unhandled recipe type: {rtype}")
    return out


def write_data(zf: zipfile.ZipFile) -> dict[str, int]:
    data_root = MOD_DIR / "data"
    if data_root.exists():
        shutil.rmtree(data_root)

    counts = {"loot_tables": 0, "recipes": 0, "tags": 0, "advancements": 0}
    emitted_recipes: set[str] = set()

    # 1. Block loot tables (139)
    for name in sorted(zf.namelist()):
        if name.startswith("data/forbidden_arcanus/loot_table/blocks/") and name.endswith(".json"):
            raw = json.loads(zf.read(name))
            converted = convert_loot_table_26(raw)
            write_json(MOD_DIR / name, converted)
            counts["loot_tables"] += 1

    # 2. Vanilla-compatible recipes (168; keep ender_pearl_from_fragments in forbidden_arcanus namespace)
    for name in sorted(zf.namelist()):
        if (name.startswith("data/forbidden_arcanus/recipe/") or name.startswith("data/minecraft/recipe/")) and name.endswith(".json"):
            raw = json.loads(zf.read(name))
            converted = convert_recipe_26(raw)
            if converted is None:
                continue
            out_name = name
            if name == "data/minecraft/recipe/ender_pearl.json":
                out_name = "data/forbidden_arcanus/recipe/ender_pearl_from_fragments.json"
            write_json(MOD_DIR / out_name, converted)
            m = re.match(r"data/([^/]+)/recipe/(.+)\.json$", out_name)
            if m:
                emitted_recipes.add(f"{m.group(1)}:{m.group(2)}")
            counts["recipes"] += 1

    # 3. Tags (block + item only; skip #c:/#forge: and undeclared upstream refs like reinforced_deorum_pickaxe)
    cat_text = (MOD_DIR / "src" / "catalog.rs").read_text(encoding="utf-8")
    decl_blocks = {
        f"forbidden_arcanus:{m}"
        for m in re.findall(r'BlockSpec\s*\{\s*id:\s*"([^"]+)"', cat_text)
    }
    decl_items = {
        f"forbidden_arcanus:{m}"
        for m in re.findall(r'BlockSpec\s*\{\s*id:\s*"([^"]+)",.*?has_item:\s*true', cat_text)
    } | {
        f"forbidden_arcanus:{m}"
        for m in re.findall(r'ItemSpec\s*\{\s*id:\s*"([^"]+)"', cat_text)
    }
    for name in sorted(zf.namelist()):
        if not name.endswith(".json"):
            continue
        if not (
            name.startswith("data/minecraft/tags/block/")
            or name.startswith("data/minecraft/tags/item/")
            or name.startswith("data/forbidden_arcanus/tags/block/")
            or name.startswith("data/forbidden_arcanus/tags/item/")
        ):
            continue
        is_block_tag = "/tags/block/" in name
        declared_fa = decl_blocks if is_block_tag else decl_items
        raw = json.loads(zf.read(name))
        new_values = []
        for entry in raw.get("values", []):
            if isinstance(entry, str):
                bare = entry.lstrip("#")
                if bare.startswith(("c:", "forge:")):
                    continue
                if not entry.startswith("#") and entry.startswith("forbidden_arcanus:") and entry not in declared_fa:
                    continue
                new_values.append(entry)
            elif isinstance(entry, dict):
                vid = str(entry.get("id", ""))
                if vid.lstrip("#").startswith(("c:", "forge:")):
                    continue
                if not vid.startswith("#") and vid.startswith("forbidden_arcanus:") and vid not in declared_fa:
                    continue
                new_values.append(entry)
        if not new_values and not raw.get("replace"):
            continue
        out = dict(raw)
        out["values"] = new_values
        write_json(MOD_DIR / name, out)
        counts["tags"] += 1

    # 4. Recipe advancements (MC 26.4.1 schema: `recipes` string in recipe_unlocked, only for emitted recipes)
    for name in sorted(zf.namelist()):
        if not (
            name.startswith("data/forbidden_arcanus/advancement/recipes/")
            or name.startswith("data/minecraft/advancement/recipes/")
        ) or not name.endswith(".json"):
            continue
        raw = json.loads(zf.read(name))
        out_name = name
        remap_rec: dict[str, str] = {}
        if name == "data/minecraft/advancement/recipes/misc/ender_pearl.json":
            out_name = "data/forbidden_arcanus/advancement/recipes/misc/ender_pearl_from_fragments.json"
            remap_rec["minecraft:ender_pearl"] = "forbidden_arcanus:ender_pearl_from_fragments"
        rewards = [remap_rec.get(r, r) for r in raw.get("rewards", {}).get("recipes", [])]
        rewards = [r for r in rewards if r in emitted_recipes]
        if not rewards:
            continue
        new_criteria = {}
        for cname, cdata in raw.get("criteria", {}).items():
            trig = cdata.get("trigger")
            conds = dict(cdata.get("conditions", {}))
            if trig == "minecraft:recipe_unlocked":
                rec = conds.pop("recipe", conds.pop("recipes", None))
                rec = remap_rec.get(rec, rec)
                if rec not in emitted_recipes:
                    continue
                conds["recipes"] = rec
            elif trig == "minecraft:inventory_changed":
                new_items = []
                for it in conds.get("items", []):
                    tag = it.get("tag")
                    items_val = it.get("items")
                    if isinstance(tag, str) and tag.lstrip("#") in C_TAG_MAP:
                        new_items.append({"items": C_TAG_MAP[tag.lstrip("#")]})
                    elif isinstance(items_val, str) and items_val.startswith("#") and items_val[1:] in C_TAG_MAP:
                        new_items.append({"items": C_TAG_MAP[items_val[1:]]})
                    else:
                        new_items.append(it)
                conds["items"] = new_items
            new_criteria[cname] = {"trigger": trig, "conditions": conds}
        if not new_criteria:
            continue
        new_reqs = []
        for grp in raw.get("requirements", []):
            fg = [c for c in grp if c in new_criteria]
            if fg:
                new_reqs.append(fg)
        if not new_reqs:
            continue
        out = {
            "parent": raw.get("parent", "minecraft:recipes/root"),
            "criteria": new_criteria,
            "requirements": new_reqs,
            "rewards": {"recipes": rewards},
        }
        write_json(MOD_DIR / out_name, out)
        counts["advancements"] += 1

    return counts


def main() -> None:
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/forbidden_arcanus"])
    with zipfile.ZipFile(JAR_PATH) as zf:
        asset_counts = write_clean_room_assets(zf)
        data_counts = write_data(zf)
    print(f"[ARR_USE_JAR] Staged {JAR_PATH.name} (take=['assets/forbidden_arcanus'])")
    print(f"  clean-room assets: {asset_counts}")
    print(f"  converted 26.4.1 data: {data_counts}")


if __name__ == "__main__":
    main()
