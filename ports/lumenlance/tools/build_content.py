#!/usr/bin/env python3
"""Build Horizon 26.4.1 content & copy Dawnforger's original MIT assets for Lumen Lance."""
import json
import shutil
from pathlib import Path
from PIL import Image, ImageDraw

UP = Path("/home/dawn/Documents/Claude/Minecraft/lumenlance/src/main/resources")
ROOT = Path(__file__).resolve().parents[1]
MOD = ROOT / "mod"
ASSETS = MOD / "assets" / "lumenlance"
MC_ATLAS = MOD / "assets" / "minecraft" / "atlases"
DATA = MOD / "data" / "lumenlance"
MC_DATA = MOD / "data" / "minecraft"


def wjson(path: Path, obj) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def copy_tree(src: Path, dst: Path) -> None:
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(src, dst)


def item_pointer(model_ref: str) -> dict:
    return {"model": {"type": "minecraft:model", "model": model_ref}}


def main() -> None:
    # Copy Dawnforger's original MIT textures, sounds, lang, and particle defs verbatim.
    for sub in ("textures", "sounds", "particles", "lang", "blockstates", "models"):
        src = UP / "assets" / "lumenlance" / sub
        if src.exists():
            copy_tree(src, ASSETS / sub)
    shutil.copy2(UP / "assets" / "lumenlance" / "sounds.json", ASSETS / "sounds.json")

    # Generate mod icon from Dawnforger's emitter front texture scaled cleanly.
    ef = ASSETS / "textures" / "block" / "emitter_front.png"
    if ef.exists():
        img = Image.open(ef).convert("RGBA").resize((64, 64), Image.Resampling.NEAREST)
        img.save(ASSETS / "icon.png")

    # Build atlas sources for all block, item, and particle sprites.
    atlas_sources = []
    for folder in ("block", "item", "particle"):
        d = ASSETS / "textures" / folder
        if not d.exists():
            continue
        for png in sorted(d.glob("*.png")):
            atlas_sources.append({"type": "single", "resource": f"lumenlance:{folder}/{png.stem}"})
    wjson(MC_ATLAS / "blocks.json", {"sources": atlas_sources})

    # Ensure blockstates match Horizon state properties (add active/tracking variants mapped cleanly).
    wjson(
        ASSETS / "blockstates" / "emitter.json",
        {
            "variants": {
                "facing=north": {"model": "lumenlance:block/emitter"},
                "facing=south": {"model": "lumenlance:block/emitter", "y": 180},
                "facing=west": {"model": "lumenlance:block/emitter", "y": 270},
                "facing=east": {"model": "lumenlance:block/emitter", "y": 90},
                "facing=up": {"model": "lumenlance:block/emitter", "x": -90},
                "facing=down": {"model": "lumenlance:block/emitter", "x": 90},
            }
        },
    )
    wjson(
        ASSETS / "blockstates" / "orbital_uplink.json",
        {"variants": {"": {"model": "lumenlance:block/orbital_uplink"}}},
    )
    wjson(
        ASSETS / "blockstates" / "target_designator.json",
        {
            "variants": {
                "facing=north": {"model": "lumenlance:block/target_designator"},
                "facing=south": {"model": "lumenlance:block/target_designator", "y": 180},
                "facing=west": {"model": "lumenlance:block/target_designator", "y": 270},
                "facing=east": {"model": "lumenlance:block/target_designator", "y": 90},
                "facing=up": {"model": "lumenlance:block/target_designator", "x": -90},
                "facing=down": {"model": "lumenlance:block/target_designator", "x": 90},
            }
        },
    )
    wjson(
        ASSETS / "blockstates" / "creative_power_cell.json",
        {"variants": {"": {"model": "lumenlance:block/creative_power_cell"}}},
    )

    # 4 Blocks in Horizon schema
    blocks = {
        "emitter": {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 4.0,
                "explosion_resistance": 8.0,
                "sounds": "minecraft:netherite_block",
                "requires_tool": True,
            },
            "state_properties": {
                "facing": {"type": "enum", "values": ["north", "south", "east", "west", "up", "down"]},
                "active": {"type": "boolean"},
            },
            "default_state": {"facing": "north", "active": "false"},
            "state_light": {"properties": ["active"], "values": {"false": 0, "true": 12}},
        },
        "orbital_uplink": {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 5.0,
                "explosion_resistance": 12.0,
                "sounds": "minecraft:netherite_block",
                "requires_tool": True,
            },
            "state_properties": {
                "active": {"type": "boolean"},
            },
            "default_state": {"active": "false"},
            "state_light": {"properties": ["active"], "values": {"false": 2, "true": 15}},
        },
        "target_designator": {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 3.5,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:copper_block",
                "requires_tool": True,
            },
            "state_properties": {
                "facing": {"type": "enum", "values": ["north", "south", "east", "west", "up", "down"]},
                "tracking": {"type": "boolean"},
            },
            "default_state": {"facing": "north", "tracking": "false"},
        },
        "creative_power_cell": {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 5.0,
                "explosion_resistance": 3600000.0,
                "sounds": "minecraft:amethyst_block",
                "requires_tool": False,
                "light": 10,
            },
        },
    }
    for bid, spec in blocks.items():
        wjson(DATA / "horizon" / "block" / f"{bid}.json", spec)
        wjson(ASSETS / "items" / f"{bid}.json", item_pointer(f"lumenlance:item/{bid}"))

    # 15 Items
    items = [
        "basic_capacitor",
        "reinforced_capacitor",
        "resonant_capacitor",
        "hyper_capacitor",
        "singularity_capacitor",
        "glass_lens",
        "quartz_lens",
        "emerald_lens",
        "diamond_lens",
        "end_crystal_lens",
        "basic_filter",
        "advanced_filter",
        "arcane_filter",
        "targeting_card",
        "lumen_tuner",
    ]
    for iid in items:
        max_stack = 1 if iid in ("targeting_card", "lumen_tuner") or iid.endswith("_filter") else 16
        wjson(DATA / "horizon" / "item" / f"{iid}.json", {"template": "minecraft:iron_ingot", "max_stack_size": max_stack})
        wjson(ASSETS / "items" / f"{iid}.json", item_pointer(f"lumenlance:item/{iid}"))

    # Creative tab
    wjson(
        DATA / "horizon" / "creative_tab" / "main.json",
        {
            "title": "itemGroup.lumenlance",
            "icon": "lumenlance:emitter",
            "items": [f"lumenlance:{b}" for b in blocks] + [f"lumenlance:{i}" for i in items],
        },
    )

    # Damage types, tags, loot tables
    for sub in ("damage_type", "loot_table", "tags"):
        src = UP / "data" / "lumenlance" / sub
        if src.exists():
            copy_tree(src, DATA / sub)
    for sub in ("tags",):
        src = UP / "data" / "minecraft" / sub
        if src.exists():
            copy_tree(src, MC_DATA / sub)

    # Copy base (non-ATM-conditional) crafting recipes; flatten string/tag ingredients safely.
    rec_src = UP / "data" / "lumenlance" / "recipe"
    rec_dst = DATA / "recipe"
    if rec_dst.exists():
        shutil.rmtree(rec_dst)
    rec_dst.mkdir(parents=True, exist_ok=True)
    copied = 0
    for rp in sorted(rec_src.glob("*.json")):
        if rp.stem.endswith("_atm"):
            continue
        obj = json.loads(rp.read_text(encoding="utf-8"))
        # Skip neoforge conditional recipes referencing optional external mods.
        if "neoforge:conditions" in obj:
            continue
        # Normalize MC 1.21 object ingredients to Horizon 26.4.1 string format.
        if "key" in obj and isinstance(obj["key"], dict):
            new_key = {}
            for k, v in obj["key"].items():
                if isinstance(v, dict) and "item" in v:
                    new_key[k] = v["item"]
                elif isinstance(v, dict) and "tag" in v:
                    new_key[k] = "#" + v["tag"]
                else:
                    new_key[k] = v
            obj["key"] = new_key
        if "ingredients" in obj and isinstance(obj["ingredients"], list):
            new_ing = []
            for v in obj["ingredients"]:
                if isinstance(v, dict) and "item" in v:
                    new_ing.append(v["item"])
                elif isinstance(v, dict) and "tag" in v:
                    new_ing.append("#" + v["tag"])
                else:
                    new_ing.append(v)
            obj["ingredients"] = new_ing
        wjson(rec_dst / rp.name, obj)
        copied += 1

    print(f"OK: built Lumen Lance content ({len(blocks)} blocks, {len(items)} items, {copied} recipes, {len(atlas_sources)} sprites)")


if __name__ == "__main__":
    main()
