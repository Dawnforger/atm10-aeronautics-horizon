#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Create: Numismatics from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (upstream license: LGPL).
Note: Create's own assets are All Rights Reserved, so ZERO files are copied from Create.
Missing cross-mod casing textures & the blaze_burner cage model are satisfied using:
  - numismatics:block/shop/vendor/creative_casing (LGPL, already in upstream numismatics jar)
  - Original procedural 16x16 textures under assets/numismatics/textures/block/compat/
    harmonized to numismatics' own LGPL texture palettes
  - An original 3D brazier-cage block model at assets/numismatics/models/block/blaze_banker.json

Normalizes 1.21.1 assets/data to Horizon 26.4.1 format and emits:
  - mod/data/numismatics/horizon/block/*.json (7 blocks with upstream state properties)
  - mod/data/numismatics/horizon/item/*.json (55 non-block items)
  - mod/data/numismatics/horizon/creative_tab/numismatics.json (all 62 items)
  - mod/assets/numismatics/items/*.json (26.4.1 item model definitions for all 62 items)
  - mod/assets/minecraft/atlases/blocks.json (entity/tophat + all referenced block/item textures)
  - Normalized blockstate rotations (y % 360) for Horizon's loader
  - 26.4.1-formatted loot tables (int rolls, singular condition:{type}), flat-string recipes,
    fixed recipe advancements (crafting/// -> crafting/, recipe -> recipes), tags, and NOTICE
"""
import json
import shutil
import sys
import zipfile
from pathlib import Path

from PIL import Image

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

# Repoint external Create texture references to standalone numismatics textures.
TEXTURE_REMAP = {
    "create:block/andesite_casing": "numismatics:block/compat/andesite_casing",
    "create:block/brass_casing": "numismatics:block/compat/brass_casing",
    # Reuse numismatics' own LGPL creative_casing texture already shipped in its jar.
    "create:block/creative_casing": "numismatics:block/shop/vendor/creative_casing",
}


def _hex(s: str) -> tuple[int, int, int, int]:
    s = s.lstrip("#")
    return (int(s[0:2], 16), int(s[2:4], 16), int(s[4:6], 16), 255)


def generate_compat_textures() -> int:
    """Create original 16x16 pixel-art compat textures using numismatics' own palettes.

    No files are copied from Create (Create assets are All Rights Reserved).
    """
    out_dir = MOD_DIR / "assets" / "numismatics" / "textures" / "block" / "compat"
    out_dir.mkdir(parents=True, exist_ok=True)

    # 1. Andesite casing (harmonized with andesite_depositor_select.png)
    im = Image.new("RGBA", (16, 16))
    dark_frame = _hex("#3b3e3c")
    mid_frame = _hex("#505351")
    light_frame = _hex("#828784")
    edge_hi = _hex("#989d9a")
    wood_d = _hex("#553a1f")
    wood_m = _hex("#664829")
    wood_l = _hex("#7a5934")
    rivet = _hex("#2d302e")
    for y in range(16):
        for x in range(16):
            border = min(x, y, 15 - x, 15 - y)
            if border == 0:
                c = dark_frame
            elif border == 1:
                c = edge_hi if (x + y < 16) else mid_frame
            elif border == 2:
                c = light_frame if ((x in (2, 13) and y in (2, 13)) or x == 2 or y == 2) else mid_frame
            else:
                # Subtle horizontal plank grain with bevel shading
                row = (y - 3) % 4
                if row == 0:
                    c = wood_d
                elif (x + y * 3) % 7 == 0:
                    c = wood_l
                else:
                    c = wood_m
            im.putpixel((x, y), c)
    for rx, ry in ((1, 1), (14, 1), (1, 14), (14, 14)):
        im.putpixel((rx, ry), rivet)
    im.save(out_dir / "andesite_casing.png")

    # 2. Brass casing (harmonized with brass_casing_short.png)
    im = Image.new("RGBA", (16, 16))
    b_dark = _hex("#724731")
    b_mid = _hex("#cea05a")
    b_hi = _hex("#f7cb6c")
    b_spec = _hex("#ffeb8c")
    o_dark = _hex("#301e0e")
    o_mid = _hex("#4d3219")
    o_l = _hex("#6a4524")
    b_rivet = _hex("#53381a")
    for y in range(16):
        for x in range(16):
            border = min(x, y, 15 - x, 15 - y)
            if border == 0:
                c = b_dark
            elif border == 1:
                if x <= 2 and y <= 2:
                    c = b_spec
                elif x == 1 or y == 1:
                    c = b_hi
                else:
                    c = b_mid
            elif border == 2:
                c = b_dark if (x == 13 or y == 13) else _hex("#9e6947")
            else:
                row = (y - 3) % 4
                if row == 0:
                    c = o_dark
                elif (x * 2 + y) % 6 == 0:
                    c = o_l
                else:
                    c = o_mid
            im.putpixel((x, y), c)
    for rx, ry in ((1, 1), (14, 1), (1, 14), (14, 14)):
        im.putpixel((rx, ry), b_rivet)
    im.save(out_dir / "brass_casing.png")

    # 3. Blaze Banker iron cage frame (harmonized with industrial_iron_block.png)
    im = Image.new("RGBA", (16, 16))
    i_dark = _hex("#2d2c30")
    i_mid = _hex("#444444")
    i_hi = _hex("#676161")
    i_spec = _hex("#757171")
    for y in range(16):
        for x in range(16):
            border = min(x, y, 15 - x, 15 - y)
            if border == 0:
                c = i_dark
            elif border == 1:
                c = i_spec if (x + y < 14) else i_mid
            elif (x + y) % 5 == 0:
                c = i_hi
            else:
                c = i_mid
            im.putpixel((x, y), c)
    # Brass corner accents signifying a banker
    for rx, ry in ((2, 2), (13, 2), (2, 13), (13, 13)):
        im.putpixel((rx, ry), b_hi)
    im.save(out_dir / "blaze_banker_cage.png")

    # 4. Blaze Banker glowing core with eyes and golden banker band
    im = Image.new("RGBA", (16, 16))
    f_dark = _hex("#9e3e0c")
    f_mid = _hex("#d96b14")
    f_hi = _hex("#f59e1d")
    f_core = _hex("#ffdb4d")
    eye = _hex("#fff7c2")
    pupil = _hex("#2b1407")
    hat_band = _hex("#cea05a")
    hat_dark = _hex("#282538")
    for y in range(16):
        for x in range(16):
            if y < 3:
                c = hat_dark
            elif y == 3:
                c = hat_band if x % 2 == 0 else b_hi
            elif y < 12:
                dist = abs(x - 7.5) + abs(y - 7.5)
                if dist < 3.5:
                    c = f_core
                elif dist < 5.5:
                    c = f_hi
                elif (x + y) % 3 == 0:
                    c = f_mid
                else:
                    c = f_dark
            else:
                c = f_dark if (x + y) % 2 == 0 else f_mid
            im.putpixel((x, y), c)
    # Stylized eyes
    for ex in (4, 5, 10, 11):
        im.putpixel((ex, 7), eye)
        im.putpixel((ex, 8), eye)
    im.putpixel((5, 8), pupil)
    im.putpixel((10, 8), pupil)
    # Small brass monocle outline on right eye
    for mx, my in ((9, 6), (10, 6), (11, 6), (12, 6), (12, 7), (12, 8), (12, 9), (9, 9), (10, 9), (11, 9)):
        im.putpixel((mx, my), b_spec)
    im.save(out_dir / "blaze_banker_core.png")

    return 4


def write_blaze_banker_assets() -> None:
    """Emit original 3D brazier-cage model + blockstate + item model for blaze_banker."""
    cc.write_json(
        MOD_DIR / "assets" / "numismatics" / "blockstates" / "blaze_banker.json",
        {"variants": {"": {"model": "numismatics:block/blaze_banker"}}},
    )
    cc.write_json(
        MOD_DIR / "assets" / "numismatics" / "models" / "item" / "blaze_banker.json",
        {"parent": "numismatics:block/blaze_banker"},
    )
    all_cage = {f: {"texture": "#cage"} for f in ("north", "south", "east", "west", "up", "down")}
    all_brass = {f: {"texture": "#brass"} for f in ("north", "south", "east", "west", "up", "down")}
    model = {
        "parent": "minecraft:block/block",
        "textures": {
            "cage": "numismatics:block/compat/blaze_banker_cage",
            "brass": "numismatics:block/compat/brass_casing",
            "core": "numismatics:block/compat/blaze_banker_core",
            "particle": "numismatics:block/compat/blaze_banker_cage",
        },
        "elements": [
            # Base plinth
            {"from": [1, 0, 1], "to": [15, 3, 15], "faces": all_cage},
            # Brass collar rim
            {"from": [1.5, 3, 1.5], "to": [14.5, 4.5, 14.5], "faces": all_brass},
            # Glowing Blaze Banker core
            {
                "from": [4, 4.5, 4],
                "to": [12, 12.5, 12],
                "faces": {
                    "north": {"uv": [0, 0, 16, 16], "texture": "#core"},
                    "south": {"uv": [0, 0, 16, 16], "texture": "#core"},
                    "east": {"uv": [0, 0, 16, 16], "texture": "#core"},
                    "west": {"uv": [0, 0, 16, 16], "texture": "#core"},
                    "up": {"uv": [0, 0, 16, 16], "texture": "#brass"},
                    "down": {"uv": [0, 0, 16, 16], "texture": "#core"},
                },
            },
            # 4 iron corner cage pillars
            {"from": [2, 4.5, 2], "to": [3.5, 14, 3.5], "faces": all_cage},
            {"from": [12.5, 4.5, 2], "to": [14, 14, 3.5], "faces": all_cage},
            {"from": [2, 4.5, 12.5], "to": [3.5, 14, 14], "faces": all_cage},
            {"from": [12.5, 4.5, 12.5], "to": [14, 14, 14], "faces": all_cage},
            # Top iron frame ring
            {"from": [2, 13.5, 2], "to": [14, 15, 3.5], "faces": all_cage},
            {"from": [2, 13.5, 12.5], "to": [14, 15, 14], "faces": all_cage},
            {"from": [2, 13.5, 3.5], "to": [3.5, 15, 12.5], "faces": all_cage},
            {"from": [12.5, 13.5, 3.5], "to": [14, 15, 12.5], "faces": all_cage},
        ],
        "display": {
            "gui": {"rotation": [30, 225, 0], "scale": [0.65, 0.65, 0.65]},
            "fixed": {"scale": [0.5, 0.5, 0.5]},
            "ground": {"translation": [0, 2, 0], "scale": [0.35, 0.35, 0.35]},
            "thirdperson_righthand": {"rotation": [75, 45, 0], "scale": [0.375, 0.375, 0.375]},
            "firstperson_righthand": {"rotation": [0, 45, 0], "scale": [0.45, 0.45, 0.45]},
        },
    }
    cc.write_json(MOD_DIR / "assets" / "numismatics" / "models" / "block" / "blaze_banker.json", model)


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
    """Fix implicit parents, repoint create: textures, remove #missing faces, drop dead models."""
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
        changed = False
        parent = obj.get("parent")
        if parent == "block/block":
            obj["parent"] = "minecraft:block/block"
            changed = True
        textures = obj.get("textures")
        if isinstance(textures, dict):
            for k, val in list(textures.items()):
                if val in TEXTURE_REMAP:
                    textures[k] = TEXTURE_REMAP[val]
                    changed = True
        # Clean hidden '#missing' faces (e.g., salepoint.json interior rim faces)
        elements = obj.get("elements")
        if isinstance(elements, list) and isinstance(textures, dict) and "0" in textures:
            for elem in elements:
                faces = elem.get("faces")
                if isinstance(faces, dict):
                    for face in faces.values():
                        if isinstance(face, dict) and face.get("texture") == "#missing":
                            face["texture"] = "#0"
                            changed = True
        if changed:
            cc.write_json(path, obj)
            fixed += 1
    return fixed


def normalize_loot_tables() -> int:
    """Convert all 1.21.1 loot tables to exact Horizon 26.4.1 schema."""
    fixed = 0
    lt_dir = MOD_DIR / "data" / "numismatics" / "loot_table" / "blocks"
    if not lt_dir.exists():
        return 0
    for path in sorted(lt_dir.glob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        new_pools = []
        for pool in obj.get("pools", []):
            p = {}
            conds = pool.get("conditions")
            if isinstance(conds, list) and len(conds) == 1 and isinstance(conds[0], dict):
                c = conds[0]
                ctype = c.get("condition")
                if isinstance(ctype, str):
                    p["condition"] = {"type": ctype}
            elif "condition" in pool:
                p["condition"] = pool["condition"]
            entries = pool.get("entries", [])
            # blaze_banker drops create:blaze_burner + numismatics:banking_guide upstream;
            # keep numismatics:banking_guide for guaranteed standalone drop without unknown-item errors.
            if path.stem == "blaze_banker":
                entries = [e for e in entries if e.get("name") != "create:blaze_burner"]
                if not entries:
                    continue
            p["entries"] = entries
            rolls = pool.get("rolls", 1)
            p["rolls"] = int(rolls) if isinstance(rolls, (int, float)) else rolls
            new_pools.append(p)
        out = {
            "type": obj.get("type", "minecraft:block"),
            "pools": new_pools,
        }
        if "random_sequence" in obj:
            out["random_sequence"] = obj["random_sequence"]
        cc.write_json(path, out)
        fixed += 1
    return fixed


def _flatten_ingredient(ing: object) -> object:
    if isinstance(ing, dict):
        if "item" in ing:
            return ing["item"]
        if "tag" in ing:
            return f"#{ing['tag']}"
    if isinstance(ing, list):
        return [_flatten_ingredient(x) for x in ing]
    return ing


def normalize_recipes() -> int:
    """Convert MC 1.21.1 object ingredients to MC 26.4.1 flat string ingredients."""
    fixed = 0
    rec_dir = MOD_DIR / "data" / "numismatics" / "recipe"
    if not rec_dir.exists():
        return 0
    for path in sorted(rec_dir.rglob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        changed = False
        if isinstance(obj.get("key"), dict):
            new_key = {k: _flatten_ingredient(v) for k, v in obj["key"].items()}
            if new_key != obj["key"]:
                obj["key"] = new_key
                changed = True
        if isinstance(obj.get("ingredients"), list):
            new_ings = [_flatten_ingredient(v) for v in obj["ingredients"]]
            if new_ings != obj["ingredients"]:
                obj["ingredients"] = new_ings
                changed = True
        if changed:
            cc.write_json(path, obj)
            fixed += 1
    return fixed


def normalize_advancements() -> int:
    """Fix Create Registrate 'crafting///' typo, MC 26.4.1 'recipes' key, and custom builtin triggers."""
    fixed = 0
    adv_dir = MOD_DIR / "data" / "numismatics" / "advancement"
    if not adv_dir.exists():
        return 0
    for path in sorted(adv_dir.rglob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        changed = False
        criteria = obj.get("criteria")
        if isinstance(criteria, dict):
            for crit in criteria.values():
                if isinstance(crit.get("trigger"), str) and crit["trigger"].startswith("numismatics:"):
                    # Horizon 0342a42 does not register custom NeoForge builtin triggers;
                    # use minecraft:impossible so the advancement tree loads cleanly without errors.
                    crit["trigger"] = "minecraft:impossible"
                    changed = True
                conds = crit.get("conditions")
                if isinstance(conds, dict) and "recipe" in conds:
                    r = conds.pop("recipe")
                    if isinstance(r, str):
                        r = r.replace("///", "/")
                    conds["recipes"] = r
                    changed = True
        rewards = obj.get("rewards")
        if isinstance(rewards, dict) and isinstance(rewards.get("recipes"), list):
            new_recs = [r.replace("///", "/") if isinstance(r, str) else r for r in rewards["recipes"]]
            if new_recs != rewards["recipes"]:
                rewards["recipes"] = new_recs
                changed = True
        if changed:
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


def write_blocks_atlas() -> int:
    """Include entity/tophat + every referenced numismatics block/item texture in blocks.json."""
    textures: set[str] = {"numismatics:entity/tophat"}
    models_root = MOD_DIR / "assets" / "numismatics" / "models"
    if models_root.exists():
        for path in sorted(models_root.rglob("*.json")):
            obj = json.loads(path.read_text(encoding="utf-8"))
            tmap = obj.get("textures")
            if isinstance(tmap, dict):
                for val in tmap.values():
                    if isinstance(val, str) and val.startswith("numismatics:"):
                        textures.add(val)
    sources = [{"type": "single", "resource": res} for res in sorted(textures)]
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": sources},
    )
    return len(sources)


def emit_c_item_tags() -> int:
    """Emit minimal c: item tags so active id_card recipes resolve cleanly standalone."""
    count = 0
    base = MOD_DIR / "data" / "c" / "tags" / "item"
    for color in DYE_COLORS:
        cc.write_json(
            base / "dyes" / f"{color}.json",
            {"replace": False, "values": [f"minecraft:{color}_dye"]},
        )
        count += 1
    for rel in ("nuggets/brass.json", "plates/iron.json"):
        cc.write_json(base / rel, {"replace": False, "values": []})
        count += 1
    return count


def _rust_raw_str(s: str) -> str:
    # Choose the smallest raw-string hash count not present in `s`.
    hashes = "#"
    while f'"{hashes}' in s:
        hashes += "#"
    return f'r{hashes}"{s}"{hashes}'


def gate_create_optional_data() -> tuple[int, int]:
    """Move all create:*-dependent recipes and recipe advancements into mod/src/optional_data.rs."""
    entries: list[tuple[str, str]] = []
    gated_recipes = 0
    gated_advs = 0
    create_recipe_ids: set[str] = set()

    rec_root = MOD_DIR / "data" / "numismatics" / "recipe"
    if rec_root.exists():
        for path in sorted(rec_root.rglob("*.json")):
            txt = path.read_text(encoding="utf-8")
            if "create:" in txt:
                rel = path.relative_to(MOD_DIR).as_posix()
                rid = "numismatics:" + path.relative_to(rec_root).with_suffix("").as_posix()
                create_recipe_ids.add(rid)
                entries.append((rel, txt))
                path.unlink()
                gated_recipes += 1

    adv_root = MOD_DIR / "data" / "numismatics" / "advancement" / "recipes"
    if adv_root.exists():
        for path in sorted(adv_root.rglob("*.json")):
            txt = path.read_text(encoding="utf-8")
            # Gate every recipe advancement that references create:* or a gated create:* recipe id
            # (plus id_card advancements that reference create: tags/items) so zero broken refs load.
            if "create:" in txt or any(rid in txt for rid in create_recipe_ids):
                rel = path.relative_to(MOD_DIR).as_posix()
                entries.append((rel, txt))
                path.unlink()
                gated_advs += 1
        # Prune now-empty directories under advancement/recipes
        for d in sorted(adv_root.rglob("*"), reverse=True):
            if d.is_dir() and not any(d.iterdir()):
                d.rmdir()
        if adv_root.exists() and not any(adv_root.iterdir()):
            adv_root.rmdir()

    lines = [
        "//! Cross-mod `create:*` recipes and recipe advancements gated on `create` being loaded.",
        "//!",
        "//! Auto-generated by `tools/build_content.py` (inlined as string literals; no external files).",
        "",
        "/// Number of gated Create-dependent recipes.",
        "#[allow(dead_code)]",
        f"pub const GATED_RECIPES: usize = {gated_recipes};",
        "/// Number of gated Create-dependent recipe advancements.",
        "#[allow(dead_code)]",
        f"pub const GATED_ADVANCEMENTS: usize = {gated_advs};",
        "",
        "/// `(pack_path, json_utf8)` pairs injected via `Hooks::data_pack_files` when `create` is loaded.",
        "pub const CREATE_DATA: &[(&str, &str)] = &[",
    ]
    for rel, txt in entries:
        lines.append(f"    ({json.dumps(rel)}, {_rust_raw_str(txt)}),")
    lines.append("];")
    lines.append("")
    (MOD_DIR / "src" / "optional_data.rs").write_text("\n".join(lines), encoding="utf-8")
    return gated_recipes, gated_advs


def sync_notice_into_mod() -> None:
    src = PORT_DIR / "NOTICE"
    if src.is_file():
        shutil.copy2(src, MOD_DIR / "NOTICE")


def main() -> None:
    clean_generated()
    # Extract numismatics data + minecraft/c tags (data/create/tags/ omitted because Horizon
    # disallows writing into a foreign mod's namespace without owning it).
    counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        ["numismatics", "minecraft"],
        available_namespaces={"minecraft", "numismatics", "create", "c"},
        convert_loot=False,
    )
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, ["numismatics"])
    compat_tex = generate_compat_textures()
    bs_fixed = normalize_blockstates()
    models_fixed = normalize_models()
    write_blaze_banker_assets()
    loot_fixed = normalize_loot_tables()
    rec_fixed = normalize_recipes()
    adv_fixed = normalize_advancements()
    gated_rec, gated_adv = gate_create_optional_data()
    c_tags = emit_c_item_tags()
    regs = write_horizon_registries()
    atlas_count = write_blocks_atlas()

    # Copy icon.png from jar if present and valid
    with zipfile.ZipFile(JAR_PATH) as z:
        if "icon.png" in z.namelist():
            (MOD_DIR / "icon.png").write_bytes(z.read("icon.png"))

    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    sync_notice_into_mod()
    print(
        f"[PERMISSIVE] data={counts} assets={assets} compat_tex={compat_tex} "
        f"bs_fixed={bs_fixed} models_fixed={models_fixed} loot_fixed={loot_fixed} "
        f"rec_fixed={rec_fixed} adv_fixed={adv_fixed} gated_rec={gated_rec} "
        f"gated_adv={gated_adv} c_tags={c_tags} atlas_entries={atlas_count} "
        f"regs={regs} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
