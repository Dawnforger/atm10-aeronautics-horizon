#!/usr/bin/env python3
"""Generate & verify clean-room assets and MC 26.4.1 data for Productive Bees (`productivebees`).

Asset policy: ARR_USE_JAR
- ZERO upstream textures, models, sounds, or lang files are copied into mod/assets/.
- Clean-room blockstate overrides fix template property mismatches so Horizon resolves
  real upstream models & textures from the player's staged [[jar]] instead of silently
  falling back to vanilla templates.
- Clean-room MC 26.4.1 items/*.json cover all 108 declared blocks and 73 declared items,
  including two-layer constant-tinted honeycombs and distinct vanilla-model upgrades.
- Clean-room MC 26.4.1 data/productivebees/ provides 108 block loot tables, core
  crafting recipes, and productivebees block/item tags.
"""
from __future__ import annotations

import hashlib
import json
import re
import zipfile
from pathlib import Path

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/productivebees-1.21.1-13.14.0.jar")
VANILLA_RES = Path(
    "/home/dawn/.local/share/horizon-launcher/versions/"
    "nightly-2026-12-25-0342a42/.local/horizon-client/26.4.1"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
SRC_DIR = MOD_DIR / "src"
ASSETS_DIR = MOD_DIR / "assets" / "productivebees"
DATA_DIR = MOD_DIR / "data" / "productivebees"

# Signed 32-bit opaque ARGB constant tint for MC 26.4.1 items/*.json
def argb_i32(rgb: int) -> int:
    val = 0xFF000000 | (rgb & 0xFFFFFF)
    return val - 0x100000000 if val >= 0x80000000 else val


def parse_rust_catalogs() -> tuple[list[str], list[str], list[tuple[str, str]], list[tuple[str, str]], dict[str, tuple[int, int]]]:
    rules_txt = (SRC_DIR / "rules.rs").read_text(encoding="utf-8")
    bees_txt = (SRC_DIR / "bees.rs").read_text(encoding="utf-8")

    woods = ["oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry", "bamboo", "crimson", "warped"]
    dyes = [
        "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
        "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
    ]
    core_blocks = re.findall(r'BlockDef\s*\{\s*path:\s*"([^"]+)",\s*template:\s*"([^"]+)"', rules_txt)
    core_items = re.findall(r'ItemDef\s*\{\s*path:\s*"([^"]+)",\s*template:\s*"([^"]+)"', rules_txt)

    bee_colors: dict[str, tuple[int, int]] = {}
    for m in re.finditer(
        r'BeeSpec\s*\{\s*id:\s*"([^"]+)",[^}]*?primary_color:\s*0x([0-9a-fA-F]+),\s*secondary_color:\s*0x([0-9a-fA-F]+)',
        bees_txt,
    ):
        bee_colors[m.group(1)] = (int(m.group(2), 16), int(m.group(3), 16))
    return woods, dyes, core_blocks, core_items, bee_colors


EXTRA_COMB_COLORS: dict[str, tuple[int, int]] = {
    "amber": (0xFA9310, 0x804F40),
    "bronze": (0xC98C52, 0x804F40),
    "cobalt": (0x2D5BE3, 0x1A2E6E),
    "chocolate": (0x6B3E26, 0x3D2212),
    "quartz": (0xEDE5DD, 0x804F40),
    "bone": (0xC1C1C1, 0x888888),
    "powdery": (0x4EA83E, 0x1E3819),
    "ghostly": (0xEEEEEE, 0x888888),
    "milky": (0xF7F7F7, 0xB8C4CC),
    "allthemodium": (0xF2F24F, 0xD0581F),
}

UPGRADE_ITEM_MODELS: dict[str, str] = {
    "upgrade_base": "minecraft:item/paper",
    "upgrade_productivity": "minecraft:item/copper_ingot",
    "upgrade_productivity_2": "minecraft:item/gold_ingot",
    "upgrade_productivity_3": "minecraft:item/diamond",
    "upgrade_productivity_4": "minecraft:item/netherite_ingot",
    "upgrade_time": "minecraft:item/clock",
    "upgrade_time_2": "minecraft:item/recovery_compass",
    "upgrade_simulator": "minecraft:item/amethyst_shard",
    "upgrade_block": "minecraft:item/honeycomb_block",
    "upgrade_range": "minecraft:item/spyglass",
    "upgrade_child": "minecraft:item/egg",
    "upgrade_adult": "minecraft:item/golden_carrot",
    "upgrade_stability": "minecraft:item/ender_eye",
    "upgrade_gene_sampler": "minecraft:item/shears",
    "upgrade_anti_teleport": "minecraft:item/chorus_fruit",
    "upgrade_entity_filter": "minecraft:item/name_tag",
    "upgrade_pollen_sieve": "minecraft:item/brush",
    "upgrade_biome": "minecraft:item/compass",
}

FACING_Y = {"north": None, "east": 90, "south": 180, "west": 270}


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def generate_blockstate_overrides(
    woods: list[str],
    core_blocks: list[tuple[str, str]],
    jar_names: set[str],
    zf: zipfile.ZipFile,
) -> int:
    bs_dir = ASSETS_DIR / "blockstates"
    bs_dir.mkdir(parents=True, exist_ok=True)
    generated: set[Path] = set()

    # 0. Clean-room untinted oak beehive & expansion box models (jar includes full-color oak PNGs,
    # while tinted_hive/*/small relies on runtime BlockColor tinting unavailable in Horizon 0342a42).
    models_dir = ASSETS_DIR / "models" / "block"
    models_dir.mkdir(parents=True, exist_ok=True)
    untinted_oak_hive = models_dir / "advanced_oak_beehive_untinted.json"
    write_json(untinted_oak_hive, {
        "parent": "minecraft:block/orientable_with_bottom",
        "textures": {
            "top": "productivebees:block/advanced_beehive/oak_beehive_end",
            "bottom": "productivebees:block/advanced_beehive/oak_beehive_end",
            "side": "productivebees:block/advanced_beehive/oak_beehive_side",
            "front": "productivebees:block/advanced_beehive/oak_beehive_front",
            "particle": "productivebees:block/advanced_beehive/oak_beehive_side",
        },
    })
    untinted_oak_hive_honey = models_dir / "advanced_oak_beehive_untinted_honey.json"
    write_json(untinted_oak_hive_honey, {
        "parent": "minecraft:block/orientable_with_bottom",
        "textures": {
            "top": "productivebees:block/advanced_beehive/oak_beehive_end",
            "bottom": "productivebees:block/advanced_beehive/oak_beehive_end",
            "side": "productivebees:block/advanced_beehive/oak_beehive_side",
            "front": "productivebees:block/advanced_beehive/oak_beehive_front_honey",
            "particle": "productivebees:block/advanced_beehive/oak_beehive_side",
        },
    })
    untinted_oak_exp = models_dir / "expansion_box_oak_untinted.json"
    write_json(untinted_oak_exp, {
        "parent": "minecraft:block/cube_column",
        "textures": {
            "end": "productivebees:block/advanced_beehive/oak_beehive_end",
            "side": "productivebees:block/advanced_beehive/oak_beehive_side",
        },
    })

    # 1. Vanilla-wood & Canvas Advanced Beehives (template: minecraft:beehive => facing x honey_level)
    for w in woods:
        for path in [f"advanced_{w}_beehive", f"advanced_{w}_canvas_beehive"]:
            variants = {}
            for facing, y in FACING_Y.items():
                for hl in range(6):
                    if path == "advanced_oak_beehive":
                        hive_model = (
                            "productivebees:block/advanced_oak_beehive_untinted_honey"
                            if hl == 5
                            else "productivebees:block/advanced_oak_beehive_untinted"
                        )
                    else:
                        hive_model = f"productivebees:block/tinted_hive/{w}/small"
                    entry: dict[str, object] = {"model": hive_model}
                    if y is not None:
                        entry["y"] = y
                    variants[f"facing={facing},honey_level={hl}"] = entry
            out = bs_dir / f"{path}.json"
            write_json(out, {"variants": variants})
            generated.add(out)

        # 2. Vanilla-wood & Canvas Expansion Boxes (template: minecraft:oak_planks => "")
        for path in [f"expansion_box_{w}", f"expansion_box_{w}_canvas"]:
            exp_model = (
                "productivebees:block/expansion_box_oak_untinted"
                if path == "expansion_box_oak"
                else f"productivebees:block/tinted_expansion_box/{w}/small"
            )
            out = bs_dir / f"{path}.json"
            write_json(out, {"variants": {"": {"model": exp_model}}})
            generated.add(out)

    # 3. Core blocks whose upstream blockstate properties don't match their vanilla template
    single_model_overrides = {
        "centrifuge": "productivebees:block/centrifuge/idle",
        "powered_centrifuge": "productivebees:block/centrifuge/powered_idle",
        "heated_centrifuge": "productivebees:block/centrifuge/heated_idle",
        "honey_generator": "productivebees:block/honey_generator",
        "bottler": "productivebees:block/bottler/empty",
        "amber": "productivebees:block/amber",
    }
    axis_model_overrides = {
        "sugar_cane_nest": "productivebees:block/nest/sugar_cane_nest",
        "bumble_bee_nest": "productivebees:block/nest/bumble_bee_nest",
    }
    for path, tmpl in core_blocks:
        if path in single_model_overrides:
            out = bs_dir / f"{path}.json"
            write_json(out, {"variants": {"": {"model": single_model_overrides[path]}}})
            generated.add(out)
        elif path == "feeder":
            # template: minecraft:oak_slab => type=bottom|double|top
            out = bs_dir / f"{path}.json"
            write_json(out, {
                "variants": {
                    "type=bottom": {"model": "productivebees:block/feeder"},
                    "type=double": {"model": "productivebees:block/feeder"},
                    "type=top": {"model": "productivebees:block/feeder"},
                }
            })
            generated.add(out)
        elif path.endswith("_wood_nest"):
            # template: minecraft:*_log => axis=x|y|z
            model = f"productivebees:block/nest/{path}"
            out = bs_dir / f"{path}.json"
            write_json(out, {
                "variants": {
                    "axis=y": {"model": model},
                    "axis=z": {"model": model, "x": 90},
                    "axis=x": {"model": model, "x": 90, "y": 90},
                }
            })
            generated.add(out)
        elif path in axis_model_overrides:
            model = axis_model_overrides[path]
            out = bs_dir / f"{path}.json"
            write_json(out, {
                "variants": {
                    "axis=y": {"model": model},
                    "axis=z": {"model": model, "x": 90},
                    "axis=x": {"model": model, "x": 90, "y": 90},
                }
            })
            generated.add(out)
        elif path.endswith("_nest") and tmpl != "minecraft:beehive":
            # facing-only nests placed on no-property templates
            up_bs = f"assets/productivebees/blockstates/{path}.json"
            if up_bs in jar_names:
                data = json.loads(zf.read(up_bs).decode("utf-8", "replace"))
                vkeys = set((data.get("variants") or {}).keys())
                if vkeys and vkeys != {""}:
                    first_model = None
                    for v in (data.get("variants") or {}).values():
                        it = v[0] if isinstance(v, list) else v
                        if isinstance(it, dict) and "model" in it:
                            first_model = it["model"]
                            break
                    if first_model:
                        out = bs_dir / f"{path}.json"
                        write_json(out, {"variants": {"": {"model": first_model}}})
                        generated.add(out)

    # Remove stale overrides
    for existing in bs_dir.glob("*.json"):
        if existing not in generated:
            existing.unlink()
    return len(generated)


def generate_item_defs(
    all_blocks: list[tuple[str, str]],
    core_items: list[tuple[str, str]],
    bee_colors: dict[str, tuple[int, int]],
    jar_names: set[str],
) -> int:
    items_dir = ASSETS_DIR / "items"
    items_dir.mkdir(parents=True, exist_ok=True)
    count = 0

    for path, _ in all_blocks:
        out = items_dir / f"{path}.json"
        if f"assets/productivebees/models/item/{path}.json" not in jar_names:
            raise SystemExit(f"[ERROR] Block {path} missing upstream item model in jar!")
        write_json(out, {"model": {"type": "minecraft:model", "model": f"productivebees:item/{path}"}})
        count += 1

    for path, _ in core_items:
        out = items_dir / f"{path}.json"
        if path == "honey_bucket":
            write_json(out, {"model": {"type": "minecraft:model", "model": "minecraft:item/honey_bottle"}})
        elif f"assets/productivebees/models/item/{path}.json" in jar_names:
            write_json(out, {"model": {"type": "minecraft:model", "model": f"productivebees:item/{path}"}})
        elif path.startswith("honeycomb_"):
            key = path[len("honeycomb_"):]
            prim, sec = bee_colors.get(key) or EXTRA_COMB_COLORS.get(key) or (0xF2B705, 0x804F40)
            write_json(out, {
                "model": {
                    "type": "minecraft:model",
                    "model": "productivebees:item/configurable_honeycomb",
                    "tints": [
                        {"type": "minecraft:constant", "value": argb_i32(prim)},
                        {"type": "minecraft:constant", "value": argb_i32(sec)},
                    ],
                }
            })
        elif path in UPGRADE_ITEM_MODELS:
            write_json(out, {"model": {"type": "minecraft:model", "model": UPGRADE_ITEM_MODELS[path]}})
        else:
            raise SystemExit(f"[ERROR] No item model strategy for {path}!")
        count += 1
    return count


def generate_loot_tables(all_blocks: list[tuple[str, str]]) -> int:
    lt_dir = DATA_DIR / "loot_table" / "blocks"
    lt_dir.mkdir(parents=True, exist_ok=True)
    expected: set[Path] = set()
    for path, _ in all_blocks:
        out = lt_dir / f"{path}.json"
        write_json(out, {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"productivebees:{path}"}],
                    "rolls": 1,
                }
            ],
            "random_sequence": f"productivebees:blocks/{path}",
        })
        expected.add(out)
    for existing in lt_dir.glob("*.json"):
        if existing not in expected:
            existing.unlink()
    return len(expected)


def shaped(pattern: list[str], key: dict[str, str], result_id: str, count: int = 1) -> dict[str, object]:
    res: dict[str, object] = {"id": result_id}
    if count != 1:
        res["count"] = count
    return {"type": "minecraft:crafting_shaped", "pattern": pattern, "key": key, "result": res}


def shapeless(ingredients: list[str], result_id: str, count: int = 1) -> dict[str, object]:
    res: dict[str, object] = {"id": result_id}
    if count != 1:
        res["count"] = count
    return {"type": "minecraft:crafting_shapeless", "ingredients": ingredients, "result": res}


def generate_recipes(woods: list[str], dyes: list[str]) -> dict[str, dict[str, object]]:
    recipes: dict[str, dict[str, object]] = {}
    for w in woods:
        planks = f"minecraft:{w}_planks"
        slab = f"minecraft:{w}_slab"
        hive_id = f"productivebees:advanced_{w}_beehive"
        exp_id = f"productivebees:expansion_box_{w}"
        recipes[f"hives/advanced_{w}_beehive"] = shaped(
            ["PPP", "HCH", "SPS"],
            {"P": planks, "H": "minecraft:honeycomb", "C": "minecraft:beehive", "S": slab},
            hive_id,
        )
        recipes[f"expansion_boxes/expansion_box_{w}"] = shaped(
            ["PPP", "PHP", "PPP"],
            {"P": planks, "H": "minecraft:honeycomb"},
            exp_id,
        )
        recipes[f"hives/advanced_{w}_canvas_beehive"] = shaped(
            ["PPP", "PHP", "PPP"],
            {"P": "minecraft:paper", "H": hive_id},
            f"productivebees:advanced_{w}_canvas_beehive",
        )
        recipes[f"expansion_boxes/expansion_box_{w}_canvas"] = shaped(
            ["PPP", "PHP", "PPP"],
            {"P": "minecraft:paper", "H": exp_id},
            f"productivebees:expansion_box_{w}_canvas",
        )

    for d in dyes:
        recipes[f"petrified_honey/{d}_petrified_honey"] = shaped(
            ["HHH", "HDH", "HHH"],
            {"H": "productivebees:petrified_honey", "D": f"minecraft:{d}_dye"},
            f"productivebees:{d}_petrified_honey",
            8,
        )

    # Core hives & machines
    recipes["bamboo_hive"] = shaped(["BBB", "BHB", "BBB"], {"B": "minecraft:bamboo", "H": "minecraft:honeycomb"}, "productivebees:bamboo_hive")
    recipes["dragon_egg_hive"] = shaped(["ECE", "EBE", "EDE"], {"E": "minecraft:end_stone", "C": "minecraft:dragon_egg", "B": "productivebees:advanced_oak_beehive", "D": "productivebees:draconic_chunk"}, "productivebees:dragon_egg_hive")
    recipes["centrifuge"] = shaped(["I I", "IGI", "III"], {"I": "minecraft:iron_ingot", "G": "minecraft:grindstone"}, "productivebees:centrifuge")
    recipes["powered_centrifuge"] = shaped(["RIR", "ICI", "RIR"], {"R": "minecraft:redstone", "I": "minecraft:iron_ingot", "C": "productivebees:centrifuge"}, "productivebees:powered_centrifuge")
    recipes["heated_centrifuge"] = shaped(["III", "UDU", "CGC"], {"I": "minecraft:iron_ingot", "C": "minecraft:copper_block", "D": "productivebees:inactive_dragon_egg", "U": "productivebees:upgrade_time", "G": "productivebees:powered_centrifuge"}, "productivebees:heated_centrifuge")
    recipes["breeding_chamber"] = shaped(["IRI", "IUI", "III"], {"I": "minecraft:iron_ingot", "R": "minecraft:rose_bush", "U": "productivebees:upgrade_child"}, "productivebees:breeding_chamber")
    recipes["incubator"] = shaped(["IDI", "IHI", "III"], {"I": "minecraft:iron_ingot", "D": "minecraft:daylight_detector", "H": "minecraft:hay_block"}, "productivebees:incubator")
    recipes["honey_generator"] = shaped(["IHI", "IFI", "III"], {"I": "minecraft:iron_ingot", "H": "productivebees:honey_bucket", "F": "minecraft:furnace"}, "productivebees:honey_generator")
    recipes["bottler"] = shaped(["I I", "IGI", "III"], {"I": "minecraft:iron_ingot", "G": "minecraft:glass_bottle"}, "productivebees:bottler")
    recipes["catcher"] = shaped(["III", "WCW", "WWW"], {"I": "minecraft:iron_bars", "W": "#minecraft:planks", "C": "productivebees:bee_cage"}, "productivebees:catcher")
    recipes["feeder"] = shaped(["SSS", "S S"], {"S": "minecraft:oak_slab"}, "productivebees:feeder", 3)
    recipes["gene_indexer"] = shaped(["IRI", "IBI", "III"], {"I": "minecraft:iron_ingot", "R": "minecraft:redstone_block", "B": "minecraft:bookshelf"}, "productivebees:gene_indexer")
    recipes["cryo_stasis"] = shaped(["IPI", "ICI", "III"], {"I": "minecraft:iron_ingot", "P": "minecraft:packed_ice", "C": "productivebees:sturdy_bee_cage"}, "productivebees:cryo_stasis")

    # Core items & decorative blocks
    recipes["bee_cage"] = shaped([" H ", "HWH", " H "], {"H": "minecraft:honeycomb", "W": "#minecraft:planks"}, "productivebees:bee_cage", 4)
    recipes["sturdy_bee_cage"] = shaped(["IHI", "GCG", "IHI"], {"I": "minecraft:iron_ingot", "H": "minecraft:honeycomb", "G": "minecraft:glass", "C": "productivebees:bee_cage"}, "productivebees:sturdy_bee_cage")
    recipes["honey_treat"] = shapeless(["minecraft:honeycomb", "minecraft:honey_bottle"], "productivebees:honey_treat")
    recipes["treat_on_a_stick"] = shaped(["F  ", " T "], {"F": "minecraft:fishing_rod", "T": "productivebees:honey_treat"}, "productivebees:treat_on_a_stick")
    recipes["bee_bomb"] = shaped(["GCP"], {"G": "minecraft:glass_bottle", "C": "productivebees:bee_cage", "P": "minecraft:gunpowder"}, "productivebees:bee_bomb")
    recipes["bee_bomb_angry"] = shapeless(["productivebees:bee_bomb", "minecraft:redstone"], "productivebees:bee_bomb_angry")
    recipes["nest_locator"] = shaped(["GIG", "GNG", "GGG"], {"G": "minecraft:gold_nugget", "I": "minecraft:iron_bars", "N": "minecraft:note_block"}, "productivebees:nest_locator")
    recipes["wax_block"] = shaped(["WW", "WW"], {"W": "productivebees:wax"}, "productivebees:wax_block")
    recipes["wax_from_block"] = shapeless(["productivebees:wax_block"], "productivebees:wax", 4)
    recipes["petrified_honey"] = shaped(["HH", "HH"], {"H": "minecraft:honey_block"}, "productivebees:petrified_honey", 4)
    recipes["draconic_chunk"] = shaped(["DDD", "DOD", "DDD"], {"D": "productivebees:draconic_dust", "O": "minecraft:obsidian"}, "productivebees:draconic_chunk")
    recipes["bee_nest_diamond_helmet"] = shapeless(["minecraft:diamond_helmet", "minecraft:beehive"], "productivebees:bee_nest_diamond_helmet")

    # Comb block <-> honeycomb conversions
    for comb in ("powdery", "ghostly", "milky"):
        recipes[f"comb_block/{comb}_comb_to_block"] = shaped(
            ["CC", "CC"],
            {"C": f"productivebees:honeycomb_{comb}"},
            f"productivebees:comb_{comb}",
        )
        recipes[f"comb_block/{comb}_block_to_comb"] = shapeless(
            [f"productivebees:comb_{comb}"],
            f"productivebees:honeycomb_{comb}",
            4,
        )

    # Upgrades
    recipes["upgrades/upgrade_base"] = shaped(["HWH", "WPW", "HWH"], {"H": "minecraft:honeycomb", "W": "productivebees:wax", "P": "minecraft:paper"}, "productivebees:upgrade_base")
    recipes["upgrades/upgrade_productivity"] = shaped(["CHC", "HBP", "CHC"], {"C": "minecraft:honeycomb_block", "H": "minecraft:honey_bottle", "B": "productivebees:upgrade_base", "P": "minecraft:copper_ingot"}, "productivebees:upgrade_productivity")
    recipes["upgrades/upgrade_productivity_2"] = shaped([" G ", "UBU", " G "], {"G": "minecraft:gold_block", "U": "productivebees:upgrade_productivity", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_productivity_2")
    recipes["upgrades/upgrade_productivity_3"] = shaped([" D ", "UBU", " D "], {"D": "minecraft:diamond_block", "U": "productivebees:upgrade_productivity_2", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_productivity_3")
    recipes["upgrades/upgrade_productivity_4"] = shaped([" N ", "UBU", " N "], {"N": "minecraft:netherite_ingot", "U": "productivebees:upgrade_productivity_3", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_productivity_4")
    recipes["upgrades/upgrade_time"] = shaped(["RCR", "CBC", "RCR"], {"R": "minecraft:redstone", "C": "minecraft:sugar", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_time")
    recipes["upgrades/upgrade_time_2"] = shaped([" G ", "UBU", " G "], {"G": "minecraft:clock", "U": "productivebees:upgrade_time", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_time_2")
    recipes["upgrades/upgrade_simulator"] = shaped(["EPE", "PBP", "EPE"], {"E": "minecraft:ender_pearl", "P": "minecraft:amethyst_shard", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_simulator")
    recipes["upgrades/upgrade_block"] = shaped(["HHH", "HBH", "HHH"], {"H": "minecraft:honeycomb_block", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_block")
    recipes["upgrades/upgrade_range"] = shaped(["PPP", "PBP", "PPP"], {"P": "minecraft:piston", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_range")
    recipes["upgrades/upgrade_child"] = shaped(["EEE", "EBE", "EEE"], {"E": "minecraft:egg", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_child")
    recipes["upgrades/upgrade_adult"] = shaped(["GGG", "GBG", "GGG"], {"G": "minecraft:golden_carrot", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_adult")
    recipes["upgrades/upgrade_stability"] = shaped(["OOO", "OBO", "OOO"], {"O": "minecraft:obsidian", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_stability")
    recipes["upgrades/upgrade_gene_sampler"] = shaped(["III", "SBS", "III"], {"I": "minecraft:iron_ingot", "S": "minecraft:shears", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_gene_sampler")
    recipes["upgrades/upgrade_anti_teleport"] = shaped(["CCC", "CBC", "CCC"], {"C": "minecraft:chorus_fruit", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_anti_teleport")
    recipes["upgrades/upgrade_entity_filter"] = shaped(["NNN", "NBN", "NNN"], {"N": "minecraft:paper", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_entity_filter")
    recipes["upgrades/upgrade_pollen_sieve"] = shaped(["FFF", "FBF", "FFF"], {"F": "minecraft:string", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_pollen_sieve")
    recipes["upgrades/upgrade_biome"] = shaped(["CCC", "CBC", "CCC"], {"C": "minecraft:compass", "B": "productivebees:upgrade_base"}, "productivebees:upgrade_biome")

    rec_dir = DATA_DIR / "recipe"
    expected: set[Path] = set()
    for rel, obj in recipes.items():
        out = rec_dir / f"{rel}.json"
        write_json(out, obj)
        expected.add(out)
    for existing in rec_dir.rglob("*.json"):
        if existing not in expected:
            existing.unlink()
    return recipes


def generate_tags(woods: list[str], dyes: list[str], core_blocks: list[tuple[str, str]], core_items: list[tuple[str, str]]) -> int:
    tags_dir = DATA_DIR / "tags"
    hives = [f"productivebees:advanced_{w}_beehive" for w in woods] + [f"productivebees:advanced_{w}_canvas_beehive" for w in woods]
    boxes = [f"productivebees:expansion_box_{w}" for w in woods] + [f"productivebees:expansion_box_{w}_canvas" for w in woods]
    nests = [f"productivebees:{p}" for p, _ in core_blocks if p.endswith("_nest")]
    petrified = ["productivebees:petrified_honey"] + [f"productivebees:{d}_petrified_honey" for d in dyes]
    upgrades = [f"productivebees:{p}" for p, _ in core_items if p.startswith("upgrade_")]
    combs = [f"productivebees:{p}" for p, _ in core_items if p.startswith("honeycomb_")]

    tag_files = {
        "block/advanced_beehives.json": {"values": hives + ["productivebees:dragon_egg_hive", "productivebees:bamboo_hive"]},
        "block/canvas_beehives.json": {"values": [f"productivebees:advanced_{w}_canvas_beehive" for w in woods]},
        "block/expansion_boxes.json": {"values": boxes},
        "block/canvas_expansion_boxes.json": {"values": [f"productivebees:expansion_box_{w}_canvas" for w in woods]},
        "block/solitary_nests.json": {"values": nests},
        "block/petrified_honey.json": {"values": petrified},
        "item/upgrades.json": {"values": upgrades},
        "item/honeycombs.json": {"values": combs},
    }
    for rel, body in tag_files.items():
        write_json(tags_dir / rel, body)
    return len(tag_files)


def verify_all(
    all_blocks: list[tuple[str, str]],
    core_items: list[tuple[str, str]],
    recipes: dict[str, dict[str, object]],
    zf: zipfile.ZipFile,
    jar_names: set[str],
) -> None:
    # 1. ARR compliance: zero binary textures/sounds copied and zero byte-identical files vs jar
    jar_hashes = {
        hashlib.sha256(zf.read(n)).hexdigest()
        for n in jar_names
        if not n.endswith("/")
    }
    leaks = []
    forbidden_ext = []
    for p in (MOD_DIR / "assets").rglob("*"):
        if not p.is_file():
            continue
        if p.suffix.lower() in (".png", ".ogg", ".wav", ".bbmodel"):
            forbidden_ext.append(str(p))
        if hashlib.sha256(p.read_bytes()).hexdigest() in jar_hashes:
            leaks.append(str(p))
    if forbidden_ext:
        raise SystemExit(f"[ARR VIOLATION] Forbidden media files in mod/assets: {forbidden_ext}")
    if leaks:
        raise SystemExit(f"[ARR VIOLATION] Byte-identical upstream files in mod/assets: {leaks}")

    # 2. Verify every declared block's effective blockstate matches its MC 26.4.1 template properties
    vanilla_bs_dir = VANILLA_RES / "assets" / "minecraft" / "blockstates"
    mismatches = []
    for path, tmpl in all_blocks:
        tname = tmpl.split(":", 1)[1]
        tbs = json.loads((vanilla_bs_dir / f"{tname}.json").read_text(encoding="utf-8"))
        expected_keys = set((tbs.get("variants") or {}).keys())
        ov_path = ASSETS_DIR / "blockstates" / f"{path}.json"
        if ov_path.is_file():
            bs = json.loads(ov_path.read_text(encoding="utf-8"))
        else:
            bs = json.loads(zf.read(f"assets/productivebees/blockstates/{path}.json").decode("utf-8", "replace"))
        actual_keys = set((bs.get("variants") or {}).keys())
        if actual_keys != expected_keys:
            mismatches.append((path, tmpl, sorted(expected_keys)[:3], sorted(actual_keys)[:3]))
    if mismatches:
        raise SystemExit(f"[BLOCKSTATE MISMATCH] {len(mismatches)} mismatch(es): {mismatches[:5]}")

    # 3. Verify every recipe references only valid minecraft: or productivebees: items/tags
    vanilla_items = {
        f"minecraft:{p.stem}"
        for p in (VANILLA_RES / "assets" / "minecraft" / "items").glob("*.json")
    }
    pb_items = {f"productivebees:{p}" for p, _ in all_blocks} | {f"productivebees:{p}" for p, _ in core_items}
    known_items = vanilla_items | pb_items
    bad_refs = []
    for rname, robj in recipes.items():
        res_id = str((robj.get("result") or {}).get("id", ""))  # type: ignore[union-attr]
        if res_id not in known_items:
            bad_refs.append((rname, "result", res_id))
        refs = []
        if robj.get("type") == "minecraft:crafting_shaped":
            refs.extend((robj.get("key") or {}).values())  # type: ignore[union-attr]
        elif robj.get("type") == "minecraft:crafting_shapeless":
            refs.extend(robj.get("ingredients") or [])  # type: ignore[arg-type]
        for ref in refs:
            if not isinstance(ref, str):
                bad_refs.append((rname, "non-string-ingredient", str(ref)))
            elif not ref.startswith("#") and ref not in known_items:
                bad_refs.append((rname, "ingredient", ref))
    if bad_refs:
        raise SystemExit(f"[RECIPE ERROR] Invalid item refs: {bad_refs[:10]}")


def main() -> None:
    woods, dyes, core_blocks, core_items, bee_colors = parse_rust_catalogs()
    all_blocks: list[tuple[str, str]] = []
    for w in woods:
        all_blocks.append((f"advanced_{w}_beehive", "minecraft:beehive"))
        all_blocks.append((f"advanced_{w}_canvas_beehive", "minecraft:beehive"))
        all_blocks.append((f"expansion_box_{w}", "minecraft:oak_planks"))
        all_blocks.append((f"expansion_box_{w}_canvas", "minecraft:oak_planks"))
    for d in dyes:
        all_blocks.append((f"{d}_petrified_honey", "minecraft:stone"))
    all_blocks.extend(core_blocks)

    with zipfile.ZipFile(JAR_PATH, "r") as zf:
        jar_names = set(zf.namelist())
        n_bs = generate_blockstate_overrides(woods, core_blocks, jar_names, zf)
        n_it = generate_item_defs(all_blocks, core_items, bee_colors, jar_names)
        n_lt = generate_loot_tables(all_blocks)
        recipes = generate_recipes(woods, dyes)
        n_tags = generate_tags(woods, dyes, core_blocks, core_items)
        verify_all(all_blocks, core_items, recipes, zf, jar_names)

    print(
        f"[ARR_USE_JAR OK] blocks={len(all_blocks)} items={len(core_items)} "
        f"blockstate_overrides={n_bs} item_defs_written={n_it} "
        f"loot_tables={n_lt} recipes={len(recipes)} tags={n_tags} arr_leaks=0"
    )


if __name__ == "__main__":
    main()
