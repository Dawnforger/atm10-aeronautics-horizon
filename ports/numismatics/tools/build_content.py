#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Create: Numismatics from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (upstream license: LGPL).
Normalizes 1.21.1 assets/data to Horizon 26.4.1 format and emits:
  - mod/data/numismatics/horizon/block/*.json (7 blocks with upstream state properties)
  - mod/data/numismatics/horizon/item/*.json (55 non-block items)
  - mod/data/numismatics/horizon/creative_tab/numismatics.json (all 62 items)
  - mod/assets/numismatics/items/*.json (26.4.1 item model definitions for all 62 items)
  - Normalized blockstate rotations (y % 360) for Horizon's loader
  - Filtered recipes, loot tables (26.4.1 format), tags, and advancements
"""
import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/CreateNumismatics-1.1.0+neoforge-mc1.21.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

DYE_COLORS = [
    "white", "orange", "magenta", "light_blue",
    "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue",
    "brown", "green", "red", "black",
]

COINS = [
    ("spur", "common"),
    ("bevel", "common"),
    ("sprocket", "common"),
    ("cog", "uncommon"),
    ("crown", "rare"),
    ("sun", "epic"),
]

BLOCKS = {
    "andesite_depositor": {
        "template": "minecraft:stone",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
        },
        "state_properties": {
            "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
            "locked": {"type": "boolean"},
        },
        "default_state": {
            "facing": "north",
            "locked": "false",
        },
    },
    "brass_depositor": {
        "template": "minecraft:stone",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
        },
        "state_properties": {
            "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
            "locked": {"type": "boolean"},
        },
        "default_state": {
            "facing": "north",
            "locked": "false",
        },
    },
    "bank_terminal": {
        "template": "minecraft:stone",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
        },
        "default_state": {
            "facing": "north",
        },
    },
    "blaze_banker": {
        "template": "minecraft:stone",
        "item": True,
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "vendor": {
        "template": "minecraft:stone",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
        },
        "default_state": {
            "facing": "north",
        },
    },
    "creative_vendor": {
        "template": "minecraft:stone",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 3600000.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
        },
        "default_state": {
            "facing": "north",
        },
    },
    "salepoint": {
        "template": "minecraft:stone",
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
            "occludes": False,
        },
        "state_properties": {
            "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
        },
        "default_state": {
            "facing": "north",
        },
    },
}


def clean_generated() -> None:
    for d in (MOD_DIR / "assets", MOD_DIR / "data"):
        if d.exists():
            shutil.rmtree(d)
    (MOD_DIR / "assets").mkdir(parents=True, exist_ok=True)
    (MOD_DIR / "data").mkdir(parents=True, exist_ok=True)


def normalize_blockstates() -> int:
    """Normalize Create Registrate y=360/y=450 blockstate rotations to 0/90."""
    fixed = 0
    bs_dir = MOD_DIR / "assets" / "numismatics" / "blockstates"
    if not bs_dir.exists():
        return 0
    for path in sorted(bs_dir.glob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        changed = False
        variants = obj.get("variants")
        if isinstance(variants, dict):
            for v in variants.values():
                if isinstance(v, dict) and isinstance(v.get("y"), int):
                    ny = v["y"] % 360
                    if ny != v["y"]:
                        if ny == 0:
                            del v["y"]
                        else:
                            v["y"] = ny
                        changed = True
        if changed:
            cc.write_json(path, obj)
            fixed += 1
    return fixed


def normalize_models() -> int:
    """Fix implicit 'block/block' parents and drop unused upstream models with missing textures."""
    fixed = 0
    models_dir = MOD_DIR / "assets" / "numismatics" / "models" / "block"
    if not models_dir.exists():
        return 0
    # Unreferenced legacy models in upstream 1.1.0 whose own textures are absent from the jar.
    for dead in ("creative_register.json", "shop_vault.json"):
        p = models_dir / dead
        if p.exists():
            p.unlink()
    for path in sorted(models_dir.glob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        parent = obj.get("parent")
        if parent == "block/block":
            obj["parent"] = "minecraft:block/block"
            cc.write_json(path, obj)
            fixed += 1
    return fixed


def write_horizon_registries() -> dict[str, int]:
    horizon_dir = MOD_DIR / "data" / "numismatics" / "horizon"
    all_tab_items: list[str] = []

    # 1. Blocks (7)
    for block_id, spec in BLOCKS.items():
        cc.write_json(horizon_dir / "block" / f"{block_id}.json", spec)
        cc.write_item_definition(MOD_DIR, "numismatics", block_id)
        all_tab_items.append(f"numismatics:{block_id}")

    # 2. Coins (6)
    coin_ids = []
    for coin_id, rarity in COINS:
        spec = {
            "template": "minecraft:gold_nugget",
            "max_stack_size": 64,
        }
        if rarity != "common":
            spec["rarity"] = rarity
        cc.write_json(horizon_dir / "item" / f"{coin_id}.json", spec)
        cc.write_item_definition(MOD_DIR, "numismatics", coin_id)
        coin_ids.append(f"numismatics:{coin_id}")

    # 3. Banking Guide (1)
    cc.write_json(
        horizon_dir / "item" / "banking_guide.json",
        {"template": "minecraft:paper", "max_stack_size": 16},
    )
    cc.write_item_definition(MOD_DIR, "numismatics", "banking_guide")

    # 4. Dyed Cards (16 x 3 = 48)
    card_ids = []
    id_card_ids = []
    auth_card_ids = []
    for color in DYE_COLORS:
        for suffix, dest in [
            ("card", card_ids),
            ("id_card", id_card_ids),
            ("authorized_card", auth_card_ids),
        ]:
            item_id = f"{color}_{suffix}"
            cc.write_json(
                horizon_dir / "item" / f"{item_id}.json",
                {"template": "minecraft:paper", "max_stack_size": 16},
            )
            cc.write_item_definition(MOD_DIR, "numismatics", item_id)
            dest.append(f"numismatics:{item_id}")

    # 5. Creative tab (62 items total)
    tab_items = (
        coin_ids
        + [
            "numismatics:andesite_depositor",
            "numismatics:brass_depositor",
            "numismatics:bank_terminal",
            "numismatics:banking_guide",
            "numismatics:blaze_banker",
            "numismatics:vendor",
            "numismatics:creative_vendor",
            "numismatics:salepoint",
        ]
        + card_ids
        + id_card_ids
        + auth_card_ids
    )
    cc.write_json(
        horizon_dir / "creative_tab" / "numismatics.json",
        {
            "title": "itemGroup.numismatics",
            "icon": "numismatics:cog",
            "items": tab_items,
        },
    )

    return {
        "blocks": len(BLOCKS),
        "items": len(COINS) + 1 + len(DYE_COLORS) * 3,
        "tab_items": len(tab_items),
        "item_defs": len(BLOCKS) + len(COINS) + 1 + len(DYE_COLORS) * 3,
    }


def extract_minecraft_atlas() -> int:
    """Extract only vanilla atlas overrides allowed by Horizon (font/default.json is disallowed)."""
    copied = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in z.namelist():
            if name.startswith("assets/minecraft/atlases/") and not name.endswith("/"):
                dest = MOD_DIR / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(z.read(name))
                copied += 1
    return copied


def main() -> None:
    clean_generated()
    # Extract numismatics data + minecraft/c tags (data/create/tags/ omitted because Horizon
    # disallows writing into a foreign mod's namespace without owning it).
    counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        ["numismatics", "minecraft"],
        available_namespaces={"minecraft", "numismatics", "create", "c"},
        convert_loot=True,
    )
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, ["numismatics"])
    mc_assets = extract_minecraft_atlas()
    bs_fixed = normalize_blockstates()
    models_fixed = normalize_models()
    regs = write_horizon_registries()

    # Copy icon.png from jar if present and valid
    with zipfile.ZipFile(JAR_PATH) as z:
        if "icon.png" in z.namelist():
            (MOD_DIR / "icon.png").write_bytes(z.read("icon.png"))

    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    print(
        f"[PERMISSIVE] data={counts} assets={assets} mc_assets={mc_assets} "
        f"bs_fixed={bs_fixed} models_fixed={models_fixed} regs={regs} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
