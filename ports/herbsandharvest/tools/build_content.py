#!/usr/bin/env python3
"""Build clean-room Horizon 26.4.1 shims & data for Mama's Herbs and Harvest (`herbsandharvest`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into `mod/assets/`.
- Real assets come passively from `[[jar]]` (`herbsandharvest-1.21.1-24.jar`, SHA-512 verified).
- Writes ONLY minimal clean-room Horizon 26.4.1 compatibility shims in `mod/assets/`:
  1. `assets/herbsandharvest/items/<id>.json` for all 389 declared items (45 block + 344 standalone).
  2. `assets/minecraft/atlases/blocks.json` listing vanilla atlas sources, all nested `block/*`
     texture subdirectories, and the 30 `herbsandharvest:item/*` sprites referenced by block models.
  3. Clean-room `assets/herbsandharvest/blockstates/<name>.json` overrides ONLY where upstream
     blockstate properties differ from declared Horizon template/Rust properties (including
     `salt_basin.json` multipart replacing `neoforge:composite`, `cheese_shelf.json` omitting
     `output_0`/`output_1`, and `crop_basket.json` omitting `facing`).
  4. Clean-room title-cased `assets/herbsandharvest/lang/en_us.json` ONLY for keys absent from
     the upstream jar (75 blocks + 17 items).
- Writes full MC 26.4.1-compliant `mod/data/`:
  - ALL 196 recipes (flat string format; every `#c:` tag resolved to vanilla/mod items).
  - ALL 143 block loot tables (123 converted to MC 26.4.1 schema: singular `condition`,
    int `rolls`, no `bonus_rolls`, `modifier` instead of `functions`, `match_block`,
    `minecraft:tool/can_shear` / `minecraft:tool/can_silk_touch`; plus 20 clean-room tables).
  - Clean-room `data/herbsandharvest/tags/` and `data/minecraft/tags/` (`replace: false`).
"""
from __future__ import annotations

import json
import re
import shutil
import zipfile
from pathlib import Path
from typing import Any

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
CATALOG_RS = MOD_DIR / "src" / "catalog.rs"
DATA_DIR = MOD_DIR / "data" / "herbsandharvest"
MC_DATA_DIR = MOD_DIR / "data" / "minecraft"
ASSETS_DIR = MOD_DIR / "assets" / "herbsandharvest"
MC_ASSETS_DIR = MOD_DIR / "assets" / "minecraft"

JAR_SHA512 = "b2e404800392f8ddbffe3ee47053ef5cd8c8feb6e23581317acffdc683122955ee08e3f304587fdb2b3e403ebc7f30a005cab16a03cd72673c9b341e76eb79ef"
STAGED_JAR = Path.home() / ".local" / "share" / "horizon" / "jars" / f"{JAR_SHA512}.jar"
FALLBACK_JAR = Path("/home/dawn/Desktop/atm10A server files/mods/herbsandharvest-1.21.1-24.jar")
VANILLA_ITEMS_DIR = Path("/home/dawn/.local/share/horizon-launcher/versions/nightly-2026-12-25-0342a42/.local/horizon-client/26.4.1/assets/minecraft/items")

MISSING_C_TAG_FALLBACKS: dict[str, list[str]] = {
    "c:foods/cooked_pork": ["minecraft:cooked_porkchop"],
    "c:foods/pork": ["minecraft:porkchop"],
    "c:foods/raw_beef": ["minecraft:beef"],
    "c:foods/raw_mutton": ["minecraft:mutton"],
    "c:foods/raw_pork": ["minecraft:porkchop"],
}

# Clean-room blockstate overrides for blocks whose declared/template properties differ from upstream.
DIRECT_MULTIPART_OVERRIDES: dict[str, str] = {
    # Leaves (minecraft:oak_leaves has distance/persistent/waterlogged, no age)
    "fruit_leaves": "herbsandharvest:block/fruit_leaves",
    "avocado_fruit_leaves": "herbsandharvest:block/avocado_fruit_leaves_age_2",
    "cherry_fruit_leaves": "herbsandharvest:block/cherry_fruit_leaves_age_2",
    "lemon_fruit_leaves": "herbsandharvest:block/lemon_fruit_leaves_age_2",
    "lime_fruit_leaves": "herbsandharvest:block/lime_fruit_leaves_age_2",
    "orange_fruit_leaves": "herbsandharvest:block/orange_fruit_leaves_age_2",
    "peach_fruit_leaves": "herbsandharvest:block/peach_fruit_leaves_age_2",
    "pear_fruit_leaves": "herbsandharvest:block/pear_fruit_leaves_age_2",
    "plum_fruit_leaves": "herbsandharvest:block/plum_fruit_leaves_age_2",
    # Cinnamon logs (minecraft:oak_log has axis, no age)
    "cinnamon_tree_bottom": "herbsandharvest:block/tree/cinnamon_bottom_3",
    "cinnamon_tree_top": "herbsandharvest:block/tree/cinnamon_top_3",
    # Grape vines (minecraft:vine has cardinal/up booleans, no berries)
    "grape_vine": "herbsandharvest:block/grape_vine_full",
    "grape_vine_plant": "herbsandharvest:block/grape_vine_plant_full",
    # Thistle (minecraft:poppy has no half)
    "thistle": "herbsandharvest:block/thistle_bottom",
    # Crop basket (declared fill_level only, no facing)
    "crop_basket": "herbsandharvest:block/crop_basket_base",
    # Cookware (minecraft:iron_block has no properties)
    "pan": "herbsandharvest:block/dinner/pan",
    "empty_pot": "herbsandharvest:block/pot/pot",
    "pot": "herbsandharvest:block/pot/pot",
    "chicken_pan": "herbsandharvest:block/dinner/chicken/chicken_8",
    "eggplant_pan": "herbsandharvest:block/dinner/eggplant/eggplant_8",
    "lamb_pan": "herbsandharvest:block/dinner/lamb/lamb_8",
    "lasagna_pan": "herbsandharvest:block/dinner/lasagna/lasagna_8",
    "meatloaf_pan": "herbsandharvest:block/dinner/meatloaf/loaf_8",
    "pears_pan": "herbsandharvest:block/dinner/pears/pears_8",
    "pork_pan": "herbsandharvest:block/dinner/pork/pork_8",
    "roast_pan": "herbsandharvest:block/dinner/roast/roast_8",
    "salmon_pan": "herbsandharvest:block/dinner/salmon/salmon_8",
    "wellington_pan": "herbsandharvest:block/dinner/beef/beef_8",
    # Stands (minecraft:oak_planks has no properties)
    "cake_stand": "herbsandharvest:block/display/cake_stand/cake_stand",
    "cupcake_stand": "herbsandharvest:block/display/cupcake_stand/cupcake_stand",
    "charcuterie_board": "herbsandharvest:block/board/charcuterie_board",
    # Drinkware (minecraft:glass has no properties)
    "cup": "herbsandharvest:block/cup/cup_empty",
    "pitcher": "herbsandharvest:block/pitcher/pitcher_empty",
    # Plates (minecraft:quartz_block has no properties)
    "dinner_plate": "herbsandharvest:block/plate/plate",
    "served_plate": "herbsandharvest:block/plate/plate",
}

# Desserts on minecraft:cake template (bites=0..6) -> clean-room slice mapping.
DESSERT_BITES_MODELS: dict[str, list[str]] = {
    "cake_block": [
        "herbsandharvest:block/dessert/cake/yellow/yellow_cake",
        "herbsandharvest:block/dessert/cake/yellow/yellow_cake_7",
        "herbsandharvest:block/dessert/cake/yellow/yellow_cake_6",
        "herbsandharvest:block/dessert/cake/yellow/yellow_cake_5",
        "herbsandharvest:block/dessert/cake/yellow/yellow_cake_4",
        "herbsandharvest:block/dessert/cake/yellow/yellow_cake_3",
        "herbsandharvest:block/dessert/cake/yellow/yellow_cake_2",
    ],
    "cheesecake_block": [
        "herbsandharvest:block/dessert/cheesecake/plain/cheesecake",
        "herbsandharvest:block/dessert/cheesecake/plain/cheesecake_7",
        "herbsandharvest:block/dessert/cheesecake/plain/cheesecake_6",
        "herbsandharvest:block/dessert/cheesecake/plain/cheesecake_5",
        "herbsandharvest:block/dessert/cheesecake/plain/cheesecake_4",
        "herbsandharvest:block/dessert/cheesecake/plain/cheesecake_3",
        "herbsandharvest:block/dessert/cheesecake/plain/cheesecake_2",
    ],
    "pie_block": [
        "herbsandharvest:block/dessert/pie/apple/apple_pie",
        "herbsandharvest:block/dessert/pie/apple/apple_pie_1",
        "herbsandharvest:block/dessert/pie/apple/apple_pie_2",
        "herbsandharvest:block/dessert/pie/apple/apple_pie_3",
        "herbsandharvest:block/dessert/pie/apple/apple_pie_4",
        "herbsandharvest:block/dessert/pie/apple/apple_pie_5",
        "herbsandharvest:block/dessert/pie/apple/apple_pie_6",
    ],
    "pineapple_cake_block": [
        "herbsandharvest:block/dessert/cake/pineapple/pineapple_8",
        "herbsandharvest:block/dessert/cake/pineapple/pineapple_7",
        "herbsandharvest:block/dessert/cake/pineapple/pineapple_6",
        "herbsandharvest:block/dessert/cake/pineapple/pineapple_5",
        "herbsandharvest:block/dessert/cake/pineapple/pineapple_4",
        "herbsandharvest:block/dessert/cake/pineapple/pineapple_3",
        "herbsandharvest:block/dessert/cake/pineapple/pineapple_2",
    ],
    "plum_pudding_block": [
        "herbsandharvest:block/dessert/pudding/pudding_4",
        "herbsandharvest:block/dessert/pudding/pudding_4",
        "herbsandharvest:block/dessert/pudding/pudding_3",
        "herbsandharvest:block/dessert/pudding/pudding_3",
        "herbsandharvest:block/dessert/pudding/pudding_2",
        "herbsandharvest:block/dessert/pudding/pudding_2",
        "herbsandharvest:block/dessert/pudding/pudding_1",
    ],
}

# Clean-room loot drops for the 20 declared blocks that lack an upstream loot table.
EXTRA_LOOT_DROPS: dict[str, str | None] = {
    "cheese_wheel": "herbsandharvest:cheddar_wedge",
    "cinnamon_tree_bottom": "herbsandharvest:cinnamon_tree_bottom",
    "cinnamon_tree_top": "herbsandharvest:cinnamon_tree_top",
    "dinner_plate": "herbsandharvest:dinner_plate",
    "chicken_pan": "herbsandharvest:chicken_pan",
    "eggplant_pan": "herbsandharvest:eggplant_pan",
    "lamb_pan": "herbsandharvest:lamb_pan",
    "lasagna_pan": "herbsandharvest:lasagna_pan",
    "meatloaf_pan": "herbsandharvest:meatloaf_pan",
    "pears_pan": "herbsandharvest:pears_pan",
    "pork_pan": "herbsandharvest:pork_pan",
    "roast_pan": "herbsandharvest:roast_pan",
    "salmon_pan": "herbsandharvest:salmon_pan",
    "wellington_pan": "herbsandharvest:wellington_pan",
    "cake_block": None,
    "cheesecake_block": None,
    "pie_block": None,
    "pineapple_cake_block": None,
    "plum_pudding_block": None,
    "served_plate": "herbsandharvest:dinner_plate",
}


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def title_case(snake: str) -> str:
    return " ".join(w.capitalize() for w in snake.split("_"))


def open_jar() -> zipfile.ZipFile:
    if STAGED_JAR.is_file():
        return zipfile.ZipFile(STAGED_JAR, "r")
    if FALLBACK_JAR.is_file():
        return zipfile.ZipFile(FALLBACK_JAR, "r")
    raise FileNotFoundError(f"Could not find herbsandharvest jar at {STAGED_JAR} or {FALLBACK_JAR}")


def parse_catalog() -> tuple[list[dict], list[dict]]:
    txt = CATALOG_RS.read_text(encoding="utf-8")
    blocks = []
    for m in re.finditer(
        r'BlockSpec\s*\{\s*name:\s*"([^"]+)",\s*template:\s*"([^"]+)",\s*sounds:\s*"([^"]+)",\s*has_item:\s*(true|false),\s*role:\s*BlockRole::(\w+)\s*\}',
        txt,
    ):
        blocks.append({
            "name": m.group(1),
            "template": m.group(2),
            "sounds": m.group(3),
            "has_item": m.group(4) == "true",
            "role": m.group(5),
        })
    items = []
    for m in re.finditer(
        r'ItemSpec\s*\{\s*name:\s*"([^"]+)",\s*template:\s*"([^"]+)",\s*max_stack:\s*(\d+),\s*role:\s*ItemRole::(\w+)\s*\}',
        txt,
    ):
        items.append({
            "name": m.group(1),
            "template": m.group(2),
            "max_stack": int(m.group(3)),
            "role": m.group(4),
        })
    return blocks, items


def model_exists_in_jar(jar_names: set[str], model_id: str) -> bool:
    if not model_id.startswith("herbsandharvest:"):
        return True
    rel = model_id.split(":", 1)[1]
    return f"assets/herbsandharvest/models/{rel}.json" in jar_names


def generate_asset_shims(zf: zipfile.ZipFile, jar_names: set[str], blocks: list[dict], items: list[dict]) -> dict[str, int]:
    # 1. Horizon 26.4.1 items/<id>.json for ALL 389 items (45 block items + 344 standalone)
    item_def_count = 0
    for b in blocks:
        if b["has_item"]:
            name = b["name"]
            write_json(
                ASSETS_DIR / "items" / f"{name}.json",
                {"model": {"type": "minecraft:model", "model": f"herbsandharvest:item/{name}"}},
            )
            item_def_count += 1
    for it in items:
        name = it["name"]
        write_json(
            ASSETS_DIR / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": f"herbsandharvest:item/{name}"}},
        )
        item_def_count += 1

    # 2. Atlas definition: vanilla 4 + nested block/* subdirs + 30 item/* sprites used in block models
    nested_block_dirs: set[str] = set()
    item_sprites_in_blocks: set[str] = set()
    for n in jar_names:
        if n.startswith("assets/herbsandharvest/textures/block/") and n.endswith(".png"):
            rel = n[len("assets/herbsandharvest/textures/block/"):]
            if "/" in rel:
                nested_block_dirs.add(rel.rsplit("/", 1)[0])
        if n.startswith("assets/herbsandharvest/models/block/") and n.endswith(".json"):
            try:
                mj = json.loads(zf.read(n).decode("utf-8", errors="replace"))
            except Exception:
                continue
            for tv in (mj.get("textures") or {}).values():
                if isinstance(tv, str) and tv.startswith("herbsandharvest:item/"):
                    item_sprites_in_blocks.add(tv)

    atlas_sources: list[dict[str, str]] = [
        {"type": "minecraft:directory", "source": "block", "prefix": "block/"},
        {"type": "minecraft:directory", "source": "entity/conduit", "prefix": "entity/conduit/"},
        {"type": "minecraft:single", "resource": "minecraft:entity/bell/bell_body"},
        {"type": "minecraft:single", "resource": "minecraft:entity/enchantment/enchanting_table_book"},
    ]
    for sub in sorted(nested_block_dirs):
        atlas_sources.append({"type": "minecraft:directory", "source": f"block/{sub}", "prefix": f"block/{sub}/"})
    for spr in sorted(item_sprites_in_blocks):
        atlas_sources.append({"type": "minecraft:single", "resource": spr})
    write_json(MC_ASSETS_DIR / "atlases" / "blocks.json", {"sources": atlas_sources})

    # 3. Clean-room blockstate overrides (only for property mismatches + neoforge:composite removal)
    overrides = 0
    for block_name, model_id in sorted(DIRECT_MULTIPART_OVERRIDES.items()):
        assert model_exists_in_jar(jar_names, model_id), f"Missing jar model {model_id} for {block_name}"
        write_json(ASSETS_DIR / "blockstates" / f"{block_name}.json", {"multipart": [{"apply": {"model": model_id}}]})
        overrides += 1

    # Dessert blocks on minecraft:cake (bites=0..6)
    for block_name, models in sorted(DESSERT_BITES_MODELS.items()):
        assert len(models) == 7
        variants = {}
        for bites, model_id in enumerate(models):
            assert model_exists_in_jar(jar_names, model_id), f"Missing jar model {model_id} for {block_name} bites={bites}"
            variants[f"bites={bites}"] = {"model": model_id}
        write_json(ASSETS_DIR / "blockstates" / f"{block_name}.json", {"variants": variants})
        overrides += 1

    # Salt Basin: clean-room multipart eliminating all 3 neoforge:composite models & stage_1 dup key
    sb_parts: list[dict[str, Any]] = [
        {"apply": {"model": "herbsandharvest:block/salt_basin/salt_basin_cutout_layer"}},
        {"when": {"stage": "0"}, "apply": {"model": "herbsandharvest:block/salt_basin/salt_basin_translucent_layer_0"}},
        {"when": {"stage": "1"}, "apply": {"model": "herbsandharvest:block/salt_basin/salt_basin_translucent_layer_1"}},
        {"when": {"stage": "2"}, "apply": {"model": "herbsandharvest:block/salt_basin/salt_basin_translucent_layer_2"}},
    ]
    for p in sb_parts:
        assert model_exists_in_jar(jar_names, p["apply"]["model"])
    write_json(ASSETS_DIR / "blockstates" / "salt_basin.json", {"multipart": sb_parts})
    overrides += 1

    # Cheese Shelf: clean-room multipart matching declared processing/slot_0/slot_1 (omitting output_0/output_1)
    shelf_parts: list[dict[str, Any]] = [
        {"apply": {"model": "herbsandharvest:block/cheese_shelf"}},
    ]
    for ch in ("cheddar", "swiss", "parmesan", "gouda"):
        m0 = f"herbsandharvest:block/cheese/bottom/{ch}_0"
        m1 = f"herbsandharvest:block/cheese/top/{ch}_1"
        assert model_exists_in_jar(jar_names, m0)
        assert model_exists_in_jar(jar_names, m1)
        shelf_parts.append({"when": {"slot_0": ch}, "apply": {"model": m0}})
        shelf_parts.append({"when": {"slot_1": ch}, "apply": {"model": m1}})
    write_json(ASSETS_DIR / "blockstates" / "cheese_shelf.json", {"multipart": shelf_parts})
    overrides += 1

    # Cheese Wheel: clean-room multipart with STRING wedge values ("1".."4") for Horizon 0342a42
    wheel_parts: list[dict[str, Any]] = []
    for ch in ("cheddar", "swiss", "parmesan", "gouda", "chevre", "ricotta", "caravane", "feta"):
        for wedges in ("4", "3", "2", "1"):
            wm = f"herbsandharvest:block/cheese/wedges/{ch}_{wedges}"
            assert model_exists_in_jar(jar_names, wm), f"Missing jar model {wm}"
            wheel_parts.append({"when": {"cheese": ch, "wedges": wedges}, "apply": {"model": wm}})
    write_json(ASSETS_DIR / "blockstates" / "cheese_wheel.json", {"multipart": wheel_parts})
    overrides += 1

    # Cheese Cauldron: clean-room multipart with STRING heated values ("true"/"false") for Horizon 0342a42
    cauldron_parts: list[dict[str, Any]] = [
        {"when": {"heated": "true"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cheese_cauldron_hot"}},
        {"when": {"heated": "false"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cheese_cauldron"}},
        {"when": {"milk": "cow"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cauldron_milk"}},
        {"when": {"milk": "camel"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cauldron_milk"}},
        {"when": {"milk": "sheep"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cauldron_milk"}},
        {"when": {"milk": "goat"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cauldron_milk"}},
        {"when": {"stage": "milk"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cauldron_milk"}},
        {"when": {"stage": "cream"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cauldron_cream"}},
        {"when": {"stage": "curdling"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cauldron_curdling"}},
        {"when": {"stage": "curds"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cauldron_curds"}},
        {"when": {"stage": "empty"}, "apply": {"model": "herbsandharvest:block/cheese_cauldron/cheese_cauldron"}},
    ]
    for p in cauldron_parts:
        assert model_exists_in_jar(jar_names, p["apply"]["model"])
    write_json(ASSETS_DIR / "blockstates" / "cheese_cauldron.json", {"multipart": cauldron_parts})
    overrides += 1

    # 4. Clean-room lang en_us.json ONLY for keys absent from the jar
    jar_lang = json.loads(zf.read("assets/herbsandharvest/lang/en_us.json").decode("utf-8"))
    missing_lang: dict[str, str] = {}
    for b in blocks:
        k = f"block.herbsandharvest.{b['name']}"
        if k not in jar_lang:
            missing_lang[k] = title_case(b["name"])
    for it in items:
        k = f"item.herbsandharvest.{it['name']}"
        if k not in jar_lang:
            missing_lang[k] = title_case(it["name"])
    write_json(ASSETS_DIR / "lang" / "en_us.json", missing_lang)

    return {
        "item_defs": item_def_count,
        "atlas_sources": len(atlas_sources),
        "blockstate_overrides": overrides,
        "lang_keys_added": len(missing_lang),
    }


def resolve_tag(tag_map: dict[str, list], tag_id: str, seen: set[str] | None = None) -> list[str]:
    seen = seen or set()
    if tag_id in seen:
        return []
    seen.add(tag_id)
    if tag_id in MISSING_C_TAG_FALLBACKS:
        return list(MISSING_C_TAG_FALLBACKS[tag_id])
    out: list[str] = []
    for v in tag_map.get(tag_id, []):
        if isinstance(v, dict):
            v = v.get("id", "")
        if not isinstance(v, str) or not v:
            continue
        if v.startswith("#"):
            out.extend(resolve_tag(tag_map, v[1:], seen))
        else:
            out.append(v)
    # Deterministic dedupe preserving order
    return list(dict.fromkeys(out))


def convert_ingredient(ing: Any, tag_map: dict[str, list], valid_items: set[str]) -> str | list[str]:
    if isinstance(ing, str):
        if ing.startswith("#minecraft:"):
            return ing
        if ing.startswith("#c:"):
            resolved = [i for i in resolve_tag(tag_map, ing[1:]) if i in valid_items]
            assert resolved, f"Empty resolved tag {ing}"
            return resolved[0] if len(resolved) == 1 else resolved
        assert ing in valid_items, f"Unknown ingredient {ing}"
        return ing
    if isinstance(ing, list):
        flat: list[str] = []
        for elem in ing:
            c = convert_ingredient(elem, tag_map, valid_items)
            if isinstance(c, list):
                flat.extend(c)
            else:
                flat.append(c)
        flat = list(dict.fromkeys(flat))
        return flat[0] if len(flat) == 1 else flat
    if isinstance(ing, dict):
        if "tag" in ing:
            t = ing["tag"]
            if t.startswith("minecraft:"):
                return f"#{t}"
            resolved = [i for i in resolve_tag(tag_map, t) if i in valid_items]
            assert resolved, f"Empty resolved tag {t}"
            return resolved[0] if len(resolved) == 1 else resolved
        if "item" in ing:
            it = ing["item"]
            assert it in valid_items, f"Unknown ingredient item {it}"
            return it
    raise ValueError(f"Unsupported ingredient form: {ing!r}")


def generate_recipes(zf: zipfile.ZipFile, jar_names: set[str], valid_items: set[str]) -> int:
    tag_map: dict[str, list] = {}
    for n in jar_names:
        if n.startswith("data/c/tags/item/") and n.endswith(".json"):
            t = "c:" + n[len("data/c/tags/item/"):-5]
            tag_map[t] = json.loads(zf.read(n).decode("utf-8")).get("values", [])

    rdir = DATA_DIR / "recipe"
    count = 0
    for n in sorted(jar_names):
        if not (n.startswith("data/herbsandharvest/recipe/") and n.endswith(".json")):
            continue
        name = Path(n).stem
        src = json.loads(zf.read(n).decode("utf-8"))
        rtype = src.get("type")
        res_id = src["result"]["id"]
        assert res_id in valid_items, f"Unknown recipe result {res_id} in {n}"
        out: dict[str, Any] = {"type": rtype}
        if "category" in src:
            out["category"] = src["category"]
        if "group" in src:
            out["group"] = src["group"]

        if rtype == "minecraft:crafting_shaped":
            out["pattern"] = src["pattern"]
            out["key"] = {k: convert_ingredient(v, tag_map, valid_items) for k, v in src["key"].items()}
            out["result"] = {"id": res_id, "count": int(src["result"].get("count", 1))}
        elif rtype == "minecraft:crafting_shapeless":
            out["ingredients"] = [convert_ingredient(v, tag_map, valid_items) for v in src["ingredients"]]
            out["result"] = {"id": res_id, "count": int(src["result"].get("count", 1))}
        elif rtype == "minecraft:smelting":
            ing = convert_ingredient(src["ingredient"], tag_map, valid_items)
            out["ingredient"] = ing
            out["result"] = {"id": res_id}
            if "experience" in src:
                out["experience"] = src["experience"]
            if "cookingtime" in src:
                out["cookingtime"] = int(src["cookingtime"])
        else:
            raise ValueError(f"Unexpected recipe type {rtype} in {n}")

        write_json(rdir / f"{name}.json", out)
        count += 1
    return count


def num_int_if_whole(v: Any) -> Any:
    if isinstance(v, float) and v.is_integer():
        return int(v)
    if isinstance(v, dict):
        return {k: num_int_if_whole(val) for k, val in v.items()}
    return v


def convert_condition(c: dict[str, Any]) -> Any:
    ctype = c["condition"]
    if ctype == "minecraft:block_state_property":
        return {
            "type": "minecraft:match_block",
            "blocks": c["block"],
            "state": c["properties"],
        }
    if ctype == "minecraft:survives_explosion":
        return {"type": "minecraft:survives_explosion"}
    if ctype == "minecraft:table_bonus":
        return {
            "type": "minecraft:table_bonus",
            "enchantment": c["enchantment"],
            "chances": c["chances"],
        }
    if ctype == "minecraft:match_tool":
        pred = c.get("predicate", {})
        if pred.get("items") == "minecraft:shears":
            return "minecraft:tool/can_shear"
        if "predicates" in pred and "minecraft:enchantments" in pred["predicates"]:
            return "minecraft:tool/can_silk_touch"
        return {"type": "minecraft:survives_explosion"}
    if ctype == "minecraft:any_of":
        return {"type": "minecraft:any_of", "terms": [convert_condition(t) for t in c["terms"]]}
    if ctype == "minecraft:inverted":
        return {"type": "minecraft:inverted", "term": convert_condition(c["term"])}
    raise ValueError(f"Unhandled loot condition: {c!r}")


def wrap_conditions(conds: list[dict[str, Any]]) -> Any | None:
    if not conds:
        return None
    converted = [convert_condition(c) for c in conds]
    if len(converted) == 1:
        return converted[0]
    return {"type": "minecraft:all_of", "terms": converted}


def convert_modifier(fn: dict[str, Any]) -> dict[str, Any]:
    ftype = fn["function"]
    out: dict[str, Any] = {"type": ftype}
    for k, v in fn.items():
        if k == "function":
            continue
        out[k] = num_int_if_whole(v)
    return out


def convert_entry(e: dict[str, Any]) -> dict[str, Any]:
    out: dict[str, Any] = {"type": e["type"]}
    if "name" in e:
        out["name"] = e["name"]
    if "children" in e:
        out["children"] = [convert_entry(ch) for ch in e["children"]]
    if "conditions" in e:
        cond = wrap_conditions(e["conditions"])
        if cond is not None:
            out["condition"] = cond
    if "functions" in e and e["functions"]:
        mods = [convert_modifier(f) for f in e["functions"]]
        out["modifier"] = mods[0] if len(mods) == 1 else mods
    return out


def generate_loot_tables(zf: zipfile.ZipFile, jar_names: set[str], blocks: list[dict]) -> int:
    ldir = DATA_DIR / "loot_table" / "blocks"
    count = 0
    for b in blocks:
        name = b["name"]
        jar_path = f"data/herbsandharvest/loot_table/blocks/{name}.json"
        if name == "thistle":
            # Template minecraft:poppy has no `half` property -> always drop thistle cleanly.
            write_json(
                ldir / f"{name}.json",
                {
                    "type": "minecraft:block",
                    "pools": [
                        {
                            "rolls": 1,
                            "condition": {"type": "minecraft:survives_explosion"},
                            "entries": [{"type": "minecraft:item", "name": "herbsandharvest:thistle"}],
                        }
                    ],
                    "random_sequence": f"herbsandharvest:blocks/{name}",
                },
            )
            count += 1
            continue

        if jar_path in jar_names:
            src = json.loads(zf.read(jar_path).decode("utf-8"))
            pools = []
            for p in src.get("pools", []):
                pool_out: dict[str, Any] = {
                    "rolls": int(p.get("rolls", 1)),
                    "entries": [convert_entry(e) for e in p.get("entries", [])],
                }
                if "conditions" in p:
                    cond = wrap_conditions(p["conditions"])
                    if cond is not None:
                        pool_out["condition"] = cond
                pools.append(pool_out)
            out: dict[str, Any] = {
                "type": src.get("type", "minecraft:block"),
                "pools": pools,
                "random_sequence": f"herbsandharvest:blocks/{name}",
            }
            write_json(ldir / f"{name}.json", out)
            count += 1
        elif name in EXTRA_LOOT_DROPS:
            drop = EXTRA_LOOT_DROPS[name]
            pools = []
            if drop is not None:
                pools.append({
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": drop}],
                })
            write_json(
                ldir / f"{name}.json",
                {
                    "type": "minecraft:block",
                    "pools": pools,
                    "random_sequence": f"herbsandharvest:blocks/{name}",
                },
            )
            count += 1
        else:
            raise AssertionError(f"Block {name} has no loot table mapping")
    return count


def generate_tags(blocks: list[dict], items: list[dict]) -> int:
    count = 0
    write_json(
        DATA_DIR / "tags" / "block" / "heat_sources.json",
        {
            "replace": False,
            "values": [
                "minecraft:magma_block",
                "minecraft:fire",
                "minecraft:soul_fire",
                "minecraft:lava",
                "minecraft:campfire",
                "minecraft:soul_campfire",
            ],
        },
    )
    count += 1
    write_json(
        DATA_DIR / "tags" / "item" / "milk.json",
        {
            "replace": False,
            "values": [
                "minecraft:milk_bucket",
                "herbsandharvest:goat_milk_bucket",
                "herbsandharvest:sheep_milk_bucket",
                "herbsandharvest:camel_milk_bucket",
            ],
        },
    )
    count += 1
    herbs = [f"herbsandharvest:{i['name']}" for i in items if i["role"] == "Herb"]
    write_json(DATA_DIR / "tags" / "item" / "herbs.json", {"replace": False, "values": herbs})
    count += 1
    spices = [f"herbsandharvest:{i['name']}" for i in items if i["role"] == "Spice"]
    write_json(DATA_DIR / "tags" / "item" / "spices.json", {"replace": False, "values": spices})
    count += 1
    produce = [
        "minecraft:apple", "minecraft:beetroot", "minecraft:carrot", "minecraft:potato",
        "minecraft:sweet_berries", "minecraft:glow_berries", "minecraft:wheat",
    ] + [f"herbsandharvest:{i['name']}" for i in items if i["role"] == "Produce"]
    write_json(DATA_DIR / "tags" / "item" / "produce.json", {"replace": False, "values": produce})
    count += 1

    # Vanilla minecraft tags (replace: false)
    leaves = [f"herbsandharvest:{b['name']}" for b in blocks if b["role"] == "Leaves"]
    write_json(MC_DATA_DIR / "tags" / "block" / "leaves.json", {"replace": False, "values": leaves})
    write_json(MC_DATA_DIR / "tags" / "block" / "mineable" / "hoe.json", {"replace": False, "values": leaves})
    write_json(MC_DATA_DIR / "tags" / "item" / "leaves.json", {"replace": False, "values": leaves})
    count += 3
    seeds = [f"herbsandharvest:{i['name']}" for i in items if i["role"] == "Seed"]
    write_json(MC_DATA_DIR / "tags" / "item" / "villager_plantable_seeds.json", {"replace": False, "values": seeds})
    count += 1
    vines = [f"herbsandharvest:{b['name']}" for b in blocks if b["role"] == "GrapeVine"]
    write_json(MC_DATA_DIR / "tags" / "block" / "climbable.json", {"replace": False, "values": vines})
    write_json(MC_DATA_DIR / "tags" / "block" / "cave_vines.json", {"replace": False, "values": vines})
    count += 2
    return count


def validate_generated_data() -> None:
    forbidden = ("#c:", "neoforge:", "farmersdelight:", "botanypots:", "\"bonus_rolls\"", "\"functions\"")
    for p in sorted((MOD_DIR / "data").rglob("*.json")):
        txt = p.read_text(encoding="utf-8")
        json.loads(txt)
        for bad in forbidden:
            assert bad not in txt, f"Forbidden token {bad} found in {p}"


def validate_blockstate_when_strings(zf: zipfile.ZipFile, jar_names: set[str], blocks: list[dict]) -> None:
    for b in blocks:
        rel = f"assets/herbsandharvest/blockstates/{b['name']}.json"
        mod_p = MOD_DIR / rel
        raw = mod_p.read_bytes() if mod_p.is_file() else (zf.read(rel) if rel in jar_names else None)
        assert raw is not None, f"Missing blockstate {rel}"
        bs = json.loads(raw.decode("utf-8"))
        for part in bs.get("multipart", []):
            w = part.get("when", {})
            for src in (w.get("OR", []) + w.get("AND", []) + [w]):
                if isinstance(src, dict):
                    for k, v in src.items():
                        if k not in ("OR", "AND"):
                            assert isinstance(v, str), f"Non-string when value {k}={v!r} in {rel}"


def main() -> None:
    for root in (MOD_DIR / "assets", MOD_DIR / "data"):
        if root.exists():
            shutil.rmtree(root)
        root.mkdir(parents=True, exist_ok=True)

    blocks, items = parse_catalog()
    mc_items = {f"minecraft:{p.stem}" for p in VANILLA_ITEMS_DIR.glob("*.json")}
    valid_items = mc_items | {f"herbsandharvest:{i['name']}" for i in items} | {
        f"herbsandharvest:{b['name']}" for b in blocks if b["has_item"]
    }

    with open_jar() as zf:
        jar_names = set(zf.namelist())
        shims = generate_asset_shims(zf, jar_names, blocks, items)
        n_recipes = generate_recipes(zf, jar_names, valid_items)
        n_loot = generate_loot_tables(zf, jar_names, blocks)
        n_tags = generate_tags(blocks, items)
        validate_blockstate_when_strings(zf, jar_names, blocks)

    validate_generated_data()
    print(
        f"[ARR_USE_JAR [[jar]] shims] items={shims['item_defs']} atlas_sources={shims['atlas_sources']} "
        f"blockstate_overrides={shims['blockstate_overrides']} missing_lang_added={shims['lang_keys_added']} | "
        f"data: recipes={n_recipes}, loot_tables={n_loot}, tags={n_tags}"
    )


if __name__ == "__main__":
    main()
