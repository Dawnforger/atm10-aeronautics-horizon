#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data for Everything is Copper.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/.
- Wires the player's local jar via `[[jar]]` with `--take assets/everythingcopper`
  (client-only passive asset layer; servers and headless runs never require the jar).
- Generates clean-room Horizon 26.4.1 data (damage types, tags, loot tables, recipes).
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/everythingcopper-1.21.1-2.4.5.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "everythingcopper"

STANDALONE_ITEMS = [
    "copper_sword",
    "copper_shovel",
    "copper_pickaxe",
    "copper_axe",
    "copper_hoe",
    "copper_helmet",
    "copper_chestplate",
    "copper_leggings",
    "copper_boots",
    "copper_nugget",
    "copper_shears",
    "copper_horse_armor",
]

STATES = ["", "exposed_", "weathered_", "oxidized_"]
FAMILIES = [
    "copper_bars",
    "copper_pressure_plate",
    "copper_hopper",
    "copper_lantern",
    "copper_soul_lantern",
    "copper_anvil",
    "chipped_copper_anvil",
    "damaged_copper_anvil",
    "copper_chain",
    "copper_rail",
    "copper_ladder",
    "copper_button",
]


def block_path(family: str, state: str, waxed: bool) -> str:
    wax = "waxed_" if waxed else ""
    if family.startswith("chipped_"):
        return f"{wax}chipped_{state}{family[len('chipped_'):]}"
    if family.startswith("damaged_"):
        return f"{wax}damaged_{state}{family[len('damaged_'):]}"
    return f"{wax}{state}{family}"


def all_block_paths() -> list[str]:
    out = ["weathering_station"]
    for fam in FAMILIES:
        for waxed in (False, True):
            for st in STATES:
                out.append(block_path(fam, st, waxed))
    return out


def family_ids(families: list[str]) -> list[str]:
    out = []
    for fam in families:
        for waxed in (False, True):
            for st in STATES:
                out.append(f"{NS}:{block_path(fam, st, waxed)}")
    return out


def ensure_use_jar() -> None:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        print("[ARR] [[jar]] already wired in horizon-mod.toml")
        return
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar missing at {JAR_PATH}; skipping use-jar")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/everythingcopper"])
    print("[ARR] Wired [[jar]] with --take assets/everythingcopper")


def write_damage_types() -> int:
    count = 0
    for suffix in ("", "1", "2", "3"):
        name = f"copper_poisoning{suffix}"
        cc.write_json(
            MOD_DIR / "data" / NS / "damage_type" / f"{name}.json",
            {
                "exhaustion": 0.0,
                "message_id": f"{NS}.{name}",
                "scaling": "when_caused_by_living_non_player",
            },
        )
        count += 1
    return count


def write_tags() -> int:
    tags: dict[Path, dict] = {
        MOD_DIR / "data" / NS / "tags" / "item" / "waxing_items.json": {
            "replace": False,
            "values": [
                "minecraft:honeycomb",
                {"id": "productivebees:wax", "required": False},
            ],
        },
        MOD_DIR / "data" / "c" / "tags" / "item" / "nuggets.json": {
            "replace": False,
            "values": ["#c:nuggets/copper"],
        },
        MOD_DIR / "data" / "c" / "tags" / "item" / "nuggets" / "copper.json": {
            "replace": False,
            "values": [f"{NS}:copper_nugget"],
        },
        MOD_DIR / "data" / "c" / "tags" / "item" / "tools" / "melee_weapon.json": {
            "replace": False,
            "values": [f"{NS}:copper_sword"],
        },
        MOD_DIR / "data" / "c" / "tags" / "item" / "tools" / "mining_tool.json": {
            "replace": False,
            "values": [f"{NS}:copper_pickaxe"],
        },
        MOD_DIR / "data" / "c" / "tags" / "item" / "tools" / "shear.json": {
            "replace": False,
            "values": [f"{NS}:copper_shears"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "anvil.json": {
            "replace": False,
            "values": family_ids(["copper_anvil", "chipped_copper_anvil", "damaged_copper_anvil"]),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "climbable.json": {
            "replace": False,
            "values": family_ids(["copper_ladder"]),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "pressure_plates.json": {
            "replace": False,
            "values": family_ids(["copper_pressure_plate"]),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "rails.json": {
            "replace": False,
            "values": family_ids(["copper_rail"]),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json": {
            "replace": False,
            "values": [f"{NS}:weathering_station"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json": {
            "replace": False,
            "values": family_ids(FAMILIES),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "anvil.json": {
            "replace": False,
            "values": family_ids(["copper_anvil", "chipped_copper_anvil", "damaged_copper_anvil"]),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "swords.json": {
            "replace": False,
            "values": [f"{NS}:copper_sword"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "pickaxes.json": {
            "replace": False,
            "values": [f"{NS}:copper_pickaxe"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "axes.json": {
            "replace": False,
            "values": [f"{NS}:copper_axe"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "shovels.json": {
            "replace": False,
            "values": [f"{NS}:copper_shovel"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "hoes.json": {
            "replace": False,
            "values": [f"{NS}:copper_hoe"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "head_armor.json": {
            "replace": False,
            "values": [f"{NS}:copper_helmet"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "chest_armor.json": {
            "replace": False,
            "values": [f"{NS}:copper_chestplate"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "leg_armor.json": {
            "replace": False,
            "values": [f"{NS}:copper_leggings"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "foot_armor.json": {
            "replace": False,
            "values": [f"{NS}:copper_boots"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "trimmable_armor.json": {
            "replace": False,
            "values": [
                f"{NS}:copper_helmet",
                f"{NS}:copper_chestplate",
                f"{NS}:copper_leggings",
                f"{NS}:copper_boots",
            ],
        },
    }
    for path, data in tags.items():
        cc.write_json(path, data)
    return len(tags)


def write_mob_effects() -> int:
    # Exact color from ModEffects.COPPER_POISONING in everythingcopper-1.21.1-2.4.5.jar.
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "mob_effect" / "copper_poisoning.json",
        {
            "category": "harmful",
            "color": 12741452,
        },
    )
    return 1


def write_loot_tables() -> int:
    loot_dir = MOD_DIR / "data" / NS / "loot_table" / "blocks"
    count = 0
    for bp in all_block_paths():
        cc.write_json(
            loot_dir / f"{bp}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{bp}"}],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{bp}",
            },
        )
        count += 1
    return count


def shaped(pattern: list[str], key: dict[str, str], result_id: str, count: int = 1, category: str = "misc") -> dict:
    return {
        "type": "minecraft:crafting_shaped",
        "category": category,
        "key": key,
        "pattern": pattern,
        "result": {"id": result_id, "count": count},
    }


def shapeless(ingredients: list[str], result_id: str, count: int = 1, category: str = "misc") -> dict:
    return {
        "type": "minecraft:crafting_shapeless",
        "category": category,
        "ingredients": ingredients,
        "result": {"id": result_id, "count": count},
    }


def write_recipes() -> int:
    rdir = MOD_DIR / "data" / NS / "recipe"
    c = "minecraft:copper_ingot"
    n = f"{NS}:copper_nugget"
    s = "minecraft:stick"
    b = "minecraft:copper_block"
    recipes: dict[str, dict] = {
        "copper_nugget": shapeless([c], n, 9),
        "copper_ingot_from_nugget": shaped(["###", "###", "###"], {"#": n}, c, 1),
        "copper_sword": shaped(["#", "#", "S"], {"#": c, "S": s}, f"{NS}:copper_sword", 1, "equipment"),
        "copper_shovel": shaped(["#", "S", "S"], {"#": c, "S": s}, f"{NS}:copper_shovel", 1, "equipment"),
        "copper_pickaxe": shaped(["###", " S ", " S "], {"#": c, "S": s}, f"{NS}:copper_pickaxe", 1, "equipment"),
        "copper_axe": shaped(["##", "#S", " S"], {"#": c, "S": s}, f"{NS}:copper_axe", 1, "equipment"),
        "copper_hoe": shaped(["##", " S", " S"], {"#": c, "S": s}, f"{NS}:copper_hoe", 1, "equipment"),
        "copper_helmet": shaped(["###", "# #"], {"#": c}, f"{NS}:copper_helmet", 1, "equipment"),
        "copper_chestplate": shaped(["# #", "###", "###"], {"#": c}, f"{NS}:copper_chestplate", 1, "equipment"),
        "copper_leggings": shaped(["###", "# #", "# #"], {"#": c}, f"{NS}:copper_leggings", 1, "equipment"),
        "copper_boots": shaped(["# #", "# #"], {"#": c}, f"{NS}:copper_boots", 1, "equipment"),
        "copper_shears": shaped(["# ", " #"], {"#": c}, f"{NS}:copper_shears", 1, "equipment"),
        "copper_bars": shaped(["###", "###"], {"#": c}, f"{NS}:copper_bars", 16),
        "copper_pressure_plate": shaped(["##"], {"#": c}, f"{NS}:copper_pressure_plate", 1, "redstone"),
        "copper_button": shaped(["nnn", "nnn"], {"n": n}, f"{NS}:copper_button", 1, "redstone"),
        "copper_chain": shaped(["N", "#", "N"], {"N": n, "#": c}, f"{NS}:copper_chain", 1),
        "copper_lantern": shaped(["NNN", "NTN", "NNN"], {"N": n, "T": "minecraft:torch"}, f"{NS}:copper_lantern", 1),
        "copper_soul_lantern": shaped(["NNN", "NTN", "NNN"], {"N": n, "T": "minecraft:soul_torch"}, f"{NS}:copper_soul_lantern", 1),
        "copper_hopper": shaped(["# #", "#C#", " # "], {"#": c, "C": "minecraft:chest"}, f"{NS}:copper_hopper", 1, "redstone"),
        "copper_anvil": shaped(["BBB", " # ", "###"], {"B": b, "#": c}, f"{NS}:copper_anvil", 1),
        "copper_rail": shaped(["# #", "#S#", "# #"], {"#": c, "S": s}, f"{NS}:copper_rail", 16),
        "copper_ladder": shaped(["# #", "###", "# #"], {"#": c}, f"{NS}:copper_ladder", 16),
        "weathering_station": shaped(
            ["WCW", "WWW"],
            {"W": "minecraft:honeycomb", "C": "minecraft:composter"},
            f"{NS}:weathering_station",
            1,
        ),
    }

    # Smelting & blasting copper gear into copper nuggets.
    gear = [
        f"{NS}:copper_pickaxe",
        f"{NS}:copper_shovel",
        f"{NS}:copper_axe",
        f"{NS}:copper_hoe",
        f"{NS}:copper_sword",
        f"{NS}:copper_shears",
        f"{NS}:copper_helmet",
        f"{NS}:copper_chestplate",
        f"{NS}:copper_leggings",
        f"{NS}:copper_boots",
        f"{NS}:copper_horse_armor",
    ]
    recipes["copper_nugget_from_smelting"] = {
        "type": "minecraft:smelting",
        "category": "misc",
        "ingredient": gear,
        "result": {"id": n, "count": 1},
        "experience": 0.1,
        "cookingtime": 200,
    }
    recipes["copper_nugget_from_blasting"] = {
        "type": "minecraft:blasting",
        "category": "misc",
        "ingredient": gear,
        "result": {"id": n, "count": 1},
        "experience": 0.1,
        "cookingtime": 100,
    }

    # Waxing recipes for all 48 unwaxed weatherable blocks.
    for fam in FAMILIES:
        for st in STATES:
            unwaxed = block_path(fam, st, False)
            waxed = block_path(fam, st, True)
            recipes[f"{waxed}_from_honeycomb"] = shapeless(
                [f"{NS}:{unwaxed}", "minecraft:honeycomb"],
                f"{NS}:{waxed}",
                1,
            )

    for name, obj in recipes.items():
        cc.write_json(rdir / f"{name}.json", obj)
    return len(recipes)


def write_cleanroom_assets() -> tuple[int, int, int]:
    """Generate clean-room MC 26.4.1 item defs, weathering_station blockstate, and blocks atlas.

    Zero upstream bytes are copied: every file is generated purely from declared IDs
    and model/texture reference paths checked against the local jar.
    """
    blocks = all_block_paths()
    all_items = blocks + STANDALONE_ITEMS

    # 1. Clean-room MC 26.4.1 assets/everythingcopper/items/<id>.json for all 109 declared items.
    items_dir = MOD_DIR / "assets" / NS / "items"
    for item_path in all_items:
        cc.write_json(
            items_dir / f"{item_path}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"{NS}:item/{item_path}",
                }
            },
        )

    # 2. Clean-room blockstate override for weathering_station matching its `minecraft:cauldron`
    # template (which has no `wet` property).
    cc.write_json(
        MOD_DIR / "assets" / NS / "blockstates" / "weathering_station.json",
        {
            "variants": {
                "": {
                    "model": f"{NS}:block/weathering_station_dry",
                }
            }
        },
    )

    # 2b. Clean-room model override for weathering_station_dry (upstream jar model triggers
    # `block models incomplete` in Horizon 0342a42; vanilla `composter` is identical geometry).
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "weathering_station_dry.json",
        {
            "parent": "minecraft:block/composter",
        },
    )

    # 3. Clean-room assets/minecraft/atlases/blocks.json listing all referenced jar sprites.
    texs: set[str] = set()
    if JAR_PATH.exists():
        with zipfile.ZipFile(JAR_PATH) as z:
            names = set(z.namelist())
            queue = [f"assets/{NS}/models/item/{x}.json" for x in all_items]
            for b in blocks:
                bs_path = f"assets/{NS}/blockstates/{b}.json"
                if bs_path not in names:
                    continue
                bs = json.loads(z.read(bs_path).decode("utf-8"))

                def add_model_ref(ref: str) -> None:
                    ns, path = ref.split(":", 1) if ":" in ref else ("minecraft", ref)
                    if ns == NS:
                        queue.append(f"assets/{NS}/models/{path}.json")

                for v in bs.get("variants", {}).values():
                    for it in (v if isinstance(v, list) else [v]):
                        add_model_ref(it["model"])
                for part in bs.get("multipart", []):
                    ap = part["apply"]
                    for it in (ap if isinstance(ap, list) else [ap]):
                        add_model_ref(it["model"])

            seen: set[str] = set()
            while queue:
                mp = queue.pop()
                if mp in seen or mp not in names:
                    continue
                seen.add(mp)
                data = json.loads(z.read(mp).decode("utf-8"))
                par = data.get("parent", "")
                if par.startswith(f"{NS}:"):
                    queue.append(f"assets/{NS}/models/{par.split(':', 1)[1]}.json")
                for ov in data.get("overrides", []):
                    om = ov.get("model", "")
                    if om.startswith(f"{NS}:"):
                        queue.append(f"assets/{NS}/models/{om.split(':', 1)[1]}.json")
                for tv in data.get("textures", {}).values():
                    if isinstance(tv, str) and tv.startswith(f"{NS}:"):
                        tp = f"assets/{NS}/textures/{tv.split(':', 1)[1]}.png"
                        if tp in names:
                            texs.add(tv)

    if texs:
        cc.write_json(
            MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
            {
                "sources": [
                    {"type": "minecraft:single", "resource": res}
                    for res in sorted(texs)
                ]
            },
        )
    return len(all_items), 2, len(texs)


def main() -> None:
    # Clean & regenerate ONLY clean-room metadata assets (never copy upstream assets).
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        for child in list(assets_dir.iterdir()):
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    assets_dir.mkdir(parents=True, exist_ok=True)

    # Clean & regenerate clean-room mod/data/.
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    data_dir.mkdir(parents=True, exist_ok=True)

    ensure_use_jar()
    n_dmg = write_damage_types()
    n_eff = write_mob_effects()
    n_tags = write_tags()
    n_loot = write_loot_tables()
    n_recipes = write_recipes()
    n_items, n_bs, n_sprites = write_cleanroom_assets()
    print(
        f"[ARR clean-room] damage_types={n_dmg} mob_effects={n_eff} tags={n_tags} "
        f"loot_tables={n_loot} recipes={n_recipes} item_defs={n_items} "
        f"blockstate_overrides={n_bs} atlas_sprites={n_sprites}"
    )


if __name__ == "__main__":
    main()
