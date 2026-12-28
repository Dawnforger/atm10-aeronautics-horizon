#!/usr/bin/env python3
"""Generate 100% clean-room assets & data for Mama's Herbs and Harvest (`herbsandharvest`).

Asset policy: ARR_USE_JAR
- NEVER reads or copies textures, models, sounds, or lang files from the upstream jar.
- Parses our own clean-room `mod/src/catalog.rs` (143 blocks, 344 standalone items, 45 block items)
  and generates:
  - Clean-room procedural 16x16 PNG textures (deterministic palette from category + id hash)
  - Clean-room blockstates (`multipart` / `variants`) & block/item models
  - Clean-room Horizon 26.4.1 `assets/herbsandharvest/items/<id>.json` item definitions
  - Clean-room `assets/herbsandharvest/lang/en_us.json` (title-cased snake_case names)
  - Clean-room `data/herbsandharvest/` tags, recipes, and loot tables (only `minecraft:` and
    `herbsandharvest:` IDs; zero foreign namespaces, zero `neoforge:conditions`).

NOTE: `herbsandharvest-1.21.1-24.jar` is CurseForge-only (not indexed on Modrinth by SHA-512),
so `[[jar]]` without `--url` fails `cargo-horizon-mod check`. Players with the local jar can
layer original assets above these clean-room placeholders using `cargo-horizon-mod use-jar`.
"""
from __future__ import annotations

import hashlib
import json
import re
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
CATALOG_RS = MOD_DIR / "src" / "catalog.rs"
DATA_DIR = MOD_DIR / "data" / "herbsandharvest"
ASSETS_DIR = MOD_DIR / "assets" / "herbsandharvest"


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png_16x16(path: Path, rgb: tuple[int, int, int], accent: tuple[int, int, int], shape: str = "cube") -> None:
    """Write a minimal valid 16x16 RGBA clean-room procedural PNG."""
    w = h = 16
    raw = bytearray()
    r, g, b = rgb
    ar, ag, ab = accent
    for y in range(h):
        raw.append(0)  # filter type 0
        for x in range(w):
            if shape == "item":
                dx, dy = abs(x - 7.5), abs(y - 7.5)
                if dx + dy > 8.5 or (dx > 5.5 and dy > 3.5):
                    raw.extend((0, 0, 0, 0))
                elif dx + dy > 6.5:
                    raw.extend((max(0, r - 45), max(0, g - 45), max(0, b - 45), 255))
                elif (x + y) % 5 == 0:
                    raw.extend((ar, ag, ab, 255))
                else:
                    raw.extend((r, g, b, 255))
            elif shape == "cross":
                if abs(x - 7.5) > 5.5 or y < 2:
                    raw.extend((0, 0, 0, 0))
                elif (x + y) % 3 == 0:
                    raw.extend((ar, ag, ab, 255))
                else:
                    raw.extend((r, g, b, 255))
            else:
                border = x == 0 or y == 0 or x == 15 or y == 15
                stripe = (x % 4 == 0 and y % 4 == 0)
                if border:
                    raw.extend((max(0, r - 40), max(0, g - 40), max(0, b - 40), 255))
                elif stripe:
                    raw.extend((ar, ag, ab, 255))
                else:
                    raw.extend((r, g, b, 255))

    def chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def palette_for(name: str, role: str) -> tuple[tuple[int, int, int], tuple[int, int, int]]:
    base_map = {
        "CheeseCauldron": (90, 95, 110),
        "SaltBasin": (218, 205, 165),
        "ButterChurn": (160, 118, 68),
        "CheeseShelf": (145, 102, 58),
        "CheeseWheel": (235, 200, 90),
        "CropBasket": (175, 138, 72),
        "Jar": (185, 215, 225),
        "SpiceJar": (190, 165, 115),
        "DinnerPlate": (232, 232, 236),
        "ServedPlate": (225, 210, 190),
        "Crop": (92, 168, 72),
        "DoubleCropTop": (85, 155, 64),
        "GrapeVine": (95, 128, 78),
        "Herb": (76, 158, 86),
        "PottedPlant": (150, 105, 72),
        "Sapling": (98, 152, 62),
        "Leaves": (68, 138, 58),
        "CinnamonLog": (128, 76, 48),
        "Dessert": (226, 180, 140),
        "Cookware": (122, 126, 134),
        "Drinkware": (196, 220, 232),
        "Stand": (170, 132, 82),
        "MilkBucket": (240, 238, 225),
        "RawCheese": (238, 222, 150),
        "CheeseWedge": (240, 196, 78),
        "Seed": (140, 118, 72),
        "Spice": (184, 112, 64),
        "Ingredient": (210, 200, 175),
        "Condiment": (214, 135, 78),
        "Drink": (220, 150, 95),
        "BowlFood": (188, 128, 82),
        "PotFood": (165, 112, 88),
        "PlatedMeal": (205, 162, 118),
        "Produce": (118, 182, 86),
        "Food": (198, 132, 84),
        "GuideBook": (110, 148, 84),
        "PantryItem": (192, 196, 204),
    }
    br, bg, bb = base_map.get(role, (150, 150, 150))
    h = hashlib.sha256(name.encode("utf-8")).digest()
    dr, dg, db = (h[0] % 41) - 20, (h[1] % 41) - 20, (h[2] % 41) - 20
    rgb = (max(20, min(245, br + dr)), max(20, min(245, bg + dg)), max(20, min(245, bb + db)))
    accent = (max(20, min(255, rgb[0] + 28)), max(20, min(255, rgb[1] + 22)), max(20, min(255, rgb[2] - 18)))
    return rgb, accent


def title_case(snake: str) -> str:
    return " ".join(w.capitalize() for w in snake.split("_"))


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


def generate_assets(blocks: list[dict], items: list[dict]) -> tuple[int, int]:
    lang: dict[str, str] = {}
    cross_roles = {"Crop", "DoubleCropTop", "Herb", "Sapling", "GrapeVine", "PottedPlant"}

    for b in blocks:
        name = b["name"]
        role = b["role"]
        rgb, accent = palette_for(name, role)
        is_cross = role in cross_roles

        # Texture
        tex_path = ASSETS_DIR / "textures" / "block" / f"{name}.png"
        write_png_16x16(tex_path, rgb, accent, shape="cross" if is_cross else "cube")

        # Block model
        parent = "minecraft:block/cross" if is_cross else "minecraft:block/cube_all"
        tex_key = "cross" if is_cross else "all"
        write_json(
            ASSETS_DIR / "models" / "block" / f"{name}.json",
            {"parent": parent, "textures": {tex_key: f"herbsandharvest:block/{name}"}},
        )

        # Blockstate (use empty selector "" which matches all states in Horizon/MC cleanly!)
        write_json(
            ASSETS_DIR / "blockstates" / f"{name}.json",
            {"variants": {"": {"model": f"herbsandharvest:block/{name}"}}},
        )

        # Block item model + Horizon 26.4.1 item definition
        if b["has_item"]:
            write_json(
                ASSETS_DIR / "models" / "item" / f"{name}.json",
                {"parent": f"herbsandharvest:block/{name}"},
            )
            write_json(
                ASSETS_DIR / "items" / f"{name}.json",
                {"model": {"type": "minecraft:model", "model": f"herbsandharvest:item/{name}"}},
            )
        lang[f"block.herbsandharvest.{name}"] = title_case(name)

    for it in items:
        name = it["name"]
        role = it["role"]
        rgb, accent = palette_for(name, role)
        write_png_16x16(ASSETS_DIR / "textures" / "item" / f"{name}.png", rgb, accent, shape="item")
        write_json(
            ASSETS_DIR / "models" / "item" / f"{name}.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": f"herbsandharvest:item/{name}"}},
        )
        write_json(
            ASSETS_DIR / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": f"herbsandharvest:item/{name}"}},
        )
        lang[f"item.herbsandharvest.{name}"] = title_case(name)

    write_json(ASSETS_DIR / "lang" / "en_us.json", lang)
    return len(blocks), len(items)


def clean_room_tags() -> int:
    write_json(
        DATA_DIR / "tags" / "block" / "heat_sources.json",
        {
            "replace": False,
            "values": [
                "minecraft:magma_block",
                "minecraft:fire",
                "minecraft:lava",
                "minecraft:campfire",
                "minecraft:soul_campfire",
            ],
        },
    )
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
    herbs = [
        "basil", "bay_leaf", "chive", "cilantro", "dill", "lemongrass",
        "mint", "mustard", "oregano", "parsley", "peppercorn", "rosemary",
        "sage", "thyme",
    ]
    write_json(
        DATA_DIR / "tags" / "item" / "herbs.json",
        {"replace": False, "values": [f"herbsandharvest:fresh_{h}" for h in herbs]},
    )
    spices = [f"herbsandharvest:chopped_{h}" for h in herbs] + [
        "herbsandharvest:ground_cinnamon",
        "herbsandharvest:ground_ginger",
        "herbsandharvest:ground_peppercorn",
        "herbsandharvest:ground_turmeric",
        "herbsandharvest:salt",
        "herbsandharvest:minced_garlic",
        "herbsandharvest:minced_onion",
    ]
    write_json(DATA_DIR / "tags" / "item" / "spices.json", {"replace": False, "values": spices})
    produce = [
        "minecraft:apple", "minecraft:beetroot", "minecraft:carrot", "minecraft:potato",
        "minecraft:sweet_berries", "minecraft:glow_berries", "minecraft:wheat",
        "herbsandharvest:asparagus", "herbsandharvest:avocado", "herbsandharvest:barley",
        "herbsandharvest:blackberry", "herbsandharvest:blueberry", "herbsandharvest:broccoli",
        "herbsandharvest:cabbage", "herbsandharvest:cauliflower", "herbsandharvest:celery",
        "herbsandharvest:cherries", "herbsandharvest:corn", "herbsandharvest:cucumber",
        "herbsandharvest:eggplant", "herbsandharvest:garlic_bulb", "herbsandharvest:ginger_root",
        "herbsandharvest:grapes", "herbsandharvest:green_bean", "herbsandharvest:green_pepper",
        "herbsandharvest:lemon", "herbsandharvest:lettuce", "herbsandharvest:lime",
        "herbsandharvest:oats", "herbsandharvest:onion", "herbsandharvest:orange",
        "herbsandharvest:peach", "herbsandharvest:peanut", "herbsandharvest:pear",
        "herbsandharvest:peas", "herbsandharvest:pineapple", "herbsandharvest:pinto_beans",
        "herbsandharvest:plum", "herbsandharvest:radish", "herbsandharvest:raspberry",
        "herbsandharvest:rice", "herbsandharvest:rye", "herbsandharvest:squash",
        "herbsandharvest:strawberry", "herbsandharvest:sweet_potato", "herbsandharvest:tomato",
        "herbsandharvest:turmeric_root", "herbsandharvest:turnip", "herbsandharvest:zucchini",
    ]
    write_json(DATA_DIR / "tags" / "item" / "produce.json", {"replace": False, "values": produce})
    return 5


def clean_room_recipes() -> int:
    rdir = DATA_DIR / "recipe"
    recipes: dict[str, dict] = {
        "butter_churn": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": [" S ", " S ", "PPP"],
            "key": {"P": "minecraft:oak_planks", "S": "minecraft:stick"},
            "result": {"id": "herbsandharvest:butter_churn", "count": 1},
        },
        "cheese_shelf": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["SSS", "PSP", "P P"],
            "key": {"P": "#minecraft:planks", "S": "#minecraft:wooden_slabs"},
            "result": {"id": "herbsandharvest:cheese_shelf", "count": 1},
        },
        "crop_basket": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["BB", "BB"],
            "key": {"B": "minecraft:bamboo"},
            "result": {"id": "herbsandharvest:crop_basket", "count": 1},
        },
        "jar": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": [" B ", "GGG", "GGG"],
            "key": {"B": "minecraft:oak_slab", "G": "minecraft:glass_pane"},
            "result": {"id": "herbsandharvest:jar", "count": 1},
        },
        "spice_jar_item": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": [" B ", "GG ", "GG "],
            "key": {"B": "minecraft:oak_button", "G": "minecraft:glass_pane"},
            "result": {"id": "herbsandharvest:spice_jar_item", "count": 1},
        },
        "rennet": {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [
                "minecraft:water_bucket",
                "minecraft:glass_bottle",
                "herbsandharvest:thistle",
            ],
            "result": {"id": "herbsandharvest:rennet", "count": 1},
        },
        "dinner_plate": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["Q Q", " Q ", "Q Q"],
            "key": {"Q": "minecraft:quartz"},
            "result": {"id": "herbsandharvest:dinner_plate", "count": 4},
        },
        "cake_stand": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["PPP", " S "],
            "key": {"P": "minecraft:oak_planks", "S": "minecraft:stick"},
            "result": {"id": "herbsandharvest:cake_stand", "count": 1},
        },
        "cupcake_stand": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["BBB", " S ", "BBB"],
            "key": {"B": "minecraft:oak_slab", "S": "minecraft:stick"},
            "result": {"id": "herbsandharvest:cupcake_stand", "count": 1},
        },
        "cup": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["G G", " G "],
            "key": {"G": "minecraft:glass_pane"},
            "result": {"id": "herbsandharvest:cup", "count": 1},
        },
        "pitcher": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["GG ", "GGG", "GG "],
            "key": {"G": "minecraft:glass_pane"},
            "result": {"id": "herbsandharvest:pitcher", "count": 1},
        },
        "pan": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["N N", "III"],
            "key": {"I": "minecraft:iron_ingot", "N": "minecraft:iron_nugget"},
            "result": {"id": "herbsandharvest:pan", "count": 1},
        },
        "empty_pot": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["N N", "I I", "III"],
            "key": {"I": "minecraft:iron_ingot", "N": "minecraft:iron_nugget"},
            "result": {"id": "herbsandharvest:empty_pot", "count": 1},
        },
        "cooked_bacon": {
            "type": "minecraft:smelting",
            "category": "food",
            "ingredient": "herbsandharvest:bacon",
            "result": {"id": "herbsandharvest:cooked_bacon"},
            "experience": 0.35,
            "cookingtime": 200,
        },
        "cooked_chicken_cutlet": {
            "type": "minecraft:smelting",
            "category": "food",
            "ingredient": "herbsandharvest:chicken_cutlet",
            "result": {"id": "herbsandharvest:cooked_chicken_cutlet"},
            "experience": 0.35,
            "cookingtime": 200,
        },
        "cooked_salmon_steak": {
            "type": "minecraft:smelting",
            "category": "food",
            "ingredient": "herbsandharvest:salmon_steak",
            "result": {"id": "herbsandharvest:cooked_salmon_steak"},
            "experience": 0.35,
            "cookingtime": 200,
        },
        "cooked_sausage": {
            "type": "minecraft:smelting",
            "category": "food",
            "ingredient": "herbsandharvest:sausage",
            "result": {"id": "herbsandharvest:cooked_sausage"},
            "experience": 0.35,
            "cookingtime": 200,
        },
        "grilled_cheese": {
            "type": "minecraft:smelting",
            "category": "food",
            "ingredient": "herbsandharvest:cheddar_wedge",
            "result": {"id": "herbsandharvest:grilled_cheese"},
            "experience": 0.35,
            "cookingtime": 200,
        },
    }
    for wheel, wedge in [
        ("aged_cheddar", "cheddar_wedge"),
        ("aged_swiss", "swiss_wedge"),
        ("aged_parmesan", "parmesan_wedge"),
        ("aged_gouda", "gouda_wedge"),
        ("chevre", "chevre_wedge"),
        ("feta", "feta_wedge"),
        ("caravane", "caravane_wedge"),
        ("ricotta", "ricotta_wedge"),
    ]:
        recipes[f"cheese_wedge_{wheel}"] = {
            "type": "minecraft:crafting_shapeless",
            "category": "food",
            "ingredients": [f"herbsandharvest:{wheel}"],
            "result": {"id": f"herbsandharvest:{wedge}", "count": 4},
        }
    for name, body in recipes.items():
        write_json(rdir / f"{name}.json", body)
    return len(recipes)


def clean_room_loot() -> int:
    ldir = DATA_DIR / "loot_table" / "blocks"
    drops = {
        "butter_churn": "herbsandharvest:butter_churn",
        "cheese_shelf": "herbsandharvest:cheese_shelf",
        "crop_basket": "herbsandharvest:crop_basket",
        "jar": "herbsandharvest:jar",
        "dinner_plate": "herbsandharvest:dinner_plate",
        "salt_basin": "herbsandharvest:salt_basin",
        "cake_stand": "herbsandharvest:cake_stand",
        "cupcake_stand": "herbsandharvest:cupcake_stand",
        "cup": "herbsandharvest:cup",
        "pitcher": "herbsandharvest:pitcher",
        "pan": "herbsandharvest:pan",
        "empty_pot": "herbsandharvest:empty_pot",
        "charcuterie_board": "herbsandharvest:charcuterie_board",
        "thistle": "herbsandharvest:thistle",
        "cheese_cauldron": "minecraft:cauldron",
    }
    for block_id, drop_id in drops.items():
        write_json(
            ldir / f"{block_id}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "bonus_rolls": 0,
                        "entries": [{"type": "minecraft:item", "name": drop_id}],
                        "conditions": [{"condition": "minecraft:survives_explosion"}],
                    }
                ],
            },
        )
    return len(drops)


def main() -> None:
    for root in (MOD_DIR / "assets", MOD_DIR / "data"):
        if root.exists():
            shutil.rmtree(root)
        root.mkdir(parents=True, exist_ok=True)

    blocks, items = parse_catalog()
    n_blocks, n_items = generate_assets(blocks, items)
    n_tags = clean_room_tags()
    n_recipes = clean_room_recipes()
    n_loot = clean_room_loot()
    print(
        f"[ARR_USE_JAR clean-room procedural] assets: blocks={n_blocks}, standalone_items={n_items} | "
        f"data: tags={n_tags}, recipes={n_recipes}, loot_tables={n_loot}"
    )


if __name__ == "__main__":
    main()
