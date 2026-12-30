#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Structurize from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (GPL 3.0 - upstream LICENSE/NOTICE preserved).
Converts 1.21.1 data/assets to Horizon 26.4.1 format:
  - Normalizes legacy plural tag folder `tags/blocks/` -> `tags/block/`
  - Marks external `domum_ornamentum:` tag entries as `required: false`
  - Converts crafting_shaped object ingredients (`{"tag": ...}` / `{"item": ...}`)
    to Horizon 26.4.1 flat string ingredients (`"#..."` / `"..."`)
  - Strips NeoForge custom model loader `"loader": "structurize:overlaid"`
  - Removes unreferenced legacy models with missing textures
  - Generates `assets/structurize/items/*.json` item model definitions
  - Generates `data/structurize/horizon/{block,item,creative_tab}/*.json`
  - Decodes bundled `big_well.blueprint` into `assets/structurize/schematics/big_well.sbp`
"""
from __future__ import annotations

import gzip
import shutil
import struct
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/structurize-1.0.832-1.21.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["structurize"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"

# Active blocks registered by ModBlocks in structurize-1.0.832-1.21.1.jar
# All 4 blocks share BlockSubstitution.defaultSubstitutionProperties():
#   mapColor(WOOD), sound(WOOD), instabreak (hardness=0.0),
#   explosionResistance(OAK_PLANKS=3.0), noOcclusion (occludes=false).
BLOCKS = {
    "blocksubstitution": {
        "template": "minecraft:glass",
        "item": True,
        "use_block_description_prefix": True,
        "properties": {
            "hardness": 0.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "blocksolidsubstitution": {
        "template": "minecraft:oak_planks",
        "item": True,
        "use_block_description_prefix": True,
        "properties": {
            "hardness": 0.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "blockfluidsubstitution": {
        "template": "minecraft:glass",
        "item": True,
        "use_block_description_prefix": True,
        "properties": {
            "hardness": 0.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "blocktagsubstitution": {
        "template": "minecraft:glass",
        "item": True,
        "use_block_description_prefix": True,
        "properties": {
            "hardness": 0.0,
            "explosion_resistance": 3.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
            "occludes": False,
        },
    },
}

# Standalone tool items registered by ModItems in structurize-1.0.832-1.21.1.jar
ITEMS = {
    "sceptergold": {"template": "minecraft:stick", "max_stack_size": 1},
    "shapetool": {"template": "minecraft:stick", "max_stack_size": 1},
    "sceptersteel": {"template": "minecraft:stick", "max_stack_size": 1},
    "sceptertag": {"template": "minecraft:stick", "max_stack_size": 1},
    "caliper": {"template": "minecraft:stick", "max_stack_size": 1},
}

# Common NeoForge `#c:` item tags mapped to vanilla equivalents so Horizon 26.4.1
# loads all 6 recipes cleanly without unresolved `#c:` ingredients.
COMMON_TAG_REPLACEMENTS = {
    "#c:rods/wooden": "minecraft:stick",
    "#c:ingots/iron": "minecraft:iron_ingot",
    "#c:nuggets/iron": "minecraft:iron_nugget",
}

# Active non-GUI textures referenced by block/item models for the blocks atlas.
ATLAS_BLOCK_SPRITES = [
    "structurize:block/blocksubstitution",
    "structurize:block/blocksolidsubstitution",
    "structurize:block/blockfluidsubstitution",
    "structurize:block/blocktagsubstitution",
    "structurize:item/caliper",
    "structurize:item/sceptergold",
    "structurize:item/sceptersteel",
    "structurize:item/sceptertag",
    "structurize:item/shapetool",
]

# Legacy 1.16 shingle block IDs present inside bundled big_well.blueprint
LEGACY_BLOCK_FALLBACKS = {
    "structurize:clay_oak_shingle": "minecraft:brick_stairs",
    "structurize:clay_shingle_slab": "minecraft:brick_slab",
}


def convert_ingredient(ing: object) -> object:
    """Convert a 1.21.1 recipe ingredient object to Horizon 26.4.1 flat string format."""
    if isinstance(ing, dict):
        if "tag" in ing and isinstance(ing["tag"], str):
            raw = f"#{ing['tag']}"
            return COMMON_TAG_REPLACEMENTS.get(raw, raw)
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
    if isinstance(ing, str):
        return COMMON_TAG_REPLACEMENTS.get(ing, ing)
    if isinstance(ing, list):
        return [convert_ingredient(x) for x in ing]
    return ing


def convert_recipes() -> int:
    recipe_dir = MOD_DIR / "data" / "structurize" / "recipe"
    if not recipe_dir.exists():
        return 0
    import json

    count = 0
    for path in sorted(recipe_dir.glob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        if obj.get("type") == "minecraft:crafting_shaped":
            obj.setdefault("category", "misc")
            if isinstance(obj.get("key"), dict):
                obj["key"] = {k: convert_ingredient(v) for k, v in obj["key"].items()}
            if isinstance(obj.get("result"), dict):
                obj["result"].setdefault("count", 1)
            cc.write_json(path, obj)
            count += 1
        elif obj.get("type") == "minecraft:crafting_shapeless":
            obj.setdefault("category", "misc")
            if isinstance(obj.get("ingredients"), list):
                obj["ingredients"] = [convert_ingredient(v) for v in obj["ingredients"]]
            if isinstance(obj.get("result"), dict):
                obj["result"].setdefault("count", 1)
            cc.write_json(path, obj)
            count += 1
    return count


def normalize_tags() -> None:
    import json

    tags_dir = MOD_DIR / "data" / "structurize" / "tags"
    # Move legacy plural `tags/blocks/` -> `tags/block/`
    old_blocks = tags_dir / "blocks"
    new_block = tags_dir / "block"
    if old_blocks.exists():
        new_block.mkdir(parents=True, exist_ok=True)
        for src in sorted(old_blocks.glob("*.json")):
            dst = new_block / src.name
            if not dst.exists():
                obj = json.loads(src.read_text(encoding="utf-8"))
                cc.write_json(dst, obj)
            src.unlink()
        shutil.rmtree(old_blocks, ignore_errors=True)

    # Mark optional foreign mod block entity references as required: false
    absorb_path = tags_dir / "block_entity_type" / "substitution_absorb_whitelist.json"
    if absorb_path.exists():
        obj = json.loads(absorb_path.read_text(encoding="utf-8"))
        new_vals = []
        for entry in obj.get("values", []):
            if isinstance(entry, str) and not entry.startswith(("minecraft:", "structurize:")):
                new_vals.append({"id": entry, "required": False})
            else:
                new_vals.append(entry)
        obj["values"] = new_vals
        cc.write_json(absorb_path, obj)


def normalize_models() -> None:
    import json

    assets = MOD_DIR / "assets" / "structurize"
    models_block = assets / "models" / "block"
    models_item = assets / "models" / "item"
    blockstates = assets / "blockstates"

    # Strip NeoForge-only custom model loader so Horizon renders the standard overlay model
    tag_sub = models_block / "blocktagsubstitution.json"
    if tag_sub.exists():
        obj = json.loads(tag_sub.read_text(encoding="utf-8"))
        obj.pop("loader", None)
        cc.write_json(tag_sub, obj)

    # Remove unreferenced legacy 1.16 assets whose models/textures were moved out of structurize 1.21.1
    dead_files = [
        models_block / "blockinfoposter.json",
        models_block / "blockwaypoint.json",
        models_item / "blocktimberframe.json",
        models_item / "multiblock.json",
        models_item / "blockbarreldeco_onside.json",
        models_item / "blockbarreldeco_standing.json",
        models_item / "buildtoolplusplus.json",
        blockstates / "blockbarreldeco_onside.json",
        blockstates / "blockbarreldeco_standing.json",
        blockstates / "multiblock.json",
        blockstates / "caliper.json",
        blockstates / "sceptergold.json",
        blockstates / "sceptersteel.json",
    ]
    for p in dead_files:
        if p.exists():
            p.unlink()


def write_loot_tables() -> int:
    """Write MC 26.4.1 self-drop loot tables for all 4 declared blocks."""
    out_dir = MOD_DIR / "data" / "structurize" / "loot_table" / "blocks"
    out_dir.mkdir(parents=True, exist_ok=True)
    for block_id in sorted(BLOCKS):
        cc.write_json(
            out_dir / f"{block_id}.json",
            {
                "type": "minecraft:block",
                "random_sequence": f"structurize:blocks/{block_id}",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {
                            "type": "minecraft:survives_explosion",
                        },
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"structurize:{block_id}",
                            }
                        ],
                    }
                ],
            },
        )
    return len(BLOCKS)


def write_block_atlas() -> None:
    """Write assets/minecraft/atlases/blocks.json listing all referenced non-GUI sprites."""
    atlas_path = MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json"
    cc.write_json(
        atlas_path,
        {
            "sources": [
                {"type": "minecraft:single", "resource": sprite}
                for sprite in ATLAS_BLOCK_SPRITES
            ]
        },
    )


def bundle_notice() -> None:
    """Copy NOTICE into mod/ so cargo-horizon-mod packs attribution inside the .hmod."""
    src = PORT_DIR / "NOTICE"
    dst = MOD_DIR / "NOTICE"
    if src.exists():
        shutil.copy2(src, dst)


def write_horizon_declarations() -> None:
    ns = "structurize"
    base = MOD_DIR / "data" / ns / "horizon"
    if base.exists():
        shutil.rmtree(base)

    for block_id, spec in BLOCKS.items():
        cc.write_json(base / "block" / f"{block_id}.json", spec)
        cc.write_item_definition(MOD_DIR, ns, block_id, f"{ns}:block/{block_id}")

    for item_id, spec in ITEMS.items():
        cc.write_json(base / "item" / f"{item_id}.json", spec)
        cc.write_item_definition(MOD_DIR, ns, item_id, f"{ns}:item/{item_id}")

    # Creative tab containing all 9 items (5 tools + 4 blocks)
    tab_items = [
        "structurize:sceptergold",
        "structurize:sceptersteel",
        "structurize:shapetool",
        "structurize:sceptertag",
        "structurize:caliper",
        "structurize:blocksubstitution",
        "structurize:blocksolidsubstitution",
        "structurize:blockfluidsubstitution",
        "structurize:blocktagsubstitution",
    ]
    cc.write_json(
        base / "creative_tab" / "structurize.json",
        {
            "title": "Structurize",
            "icon": "structurize:sceptergold",
            "items": tab_items,
        },
    )


def _read_nbt(data: bytes) -> dict:
    pos = 0

    def u8() -> int:
        nonlocal pos
        v = data[pos]
        pos += 1
        return v

    def i16() -> int:
        nonlocal pos
        v = struct.unpack_from(">h", data, pos)[0]
        pos += 2
        return v

    def i32() -> int:
        nonlocal pos
        v = struct.unpack_from(">i", data, pos)[0]
        pos += 4
        return v

    def i64() -> int:
        nonlocal pos
        v = struct.unpack_from(">q", data, pos)[0]
        pos += 8
        return v

    def f32() -> float:
        nonlocal pos
        v = struct.unpack_from(">f", data, pos)[0]
        pos += 4
        return v

    def f64() -> float:
        nonlocal pos
        v = struct.unpack_from(">d", data, pos)[0]
        pos += 8
        return v

    def s() -> str:
        nonlocal pos
        n = struct.unpack_from(">H", data, pos)[0]
        pos += 2
        v = data[pos : pos + n].decode("utf-8", "replace")
        pos += n
        return v

    def rp(t: int):
        nonlocal pos
        if t == 1:
            return u8()
        if t == 2:
            return i16()
        if t == 3:
            return i32()
        if t == 4:
            return i64()
        if t == 5:
            return f32()
        if t == 6:
            return f64()
        if t == 7:
            n = i32()
            v = data[pos : pos + n]
            pos += n
            return v
        if t == 8:
            return s()
        if t == 9:
            et = u8()
            n = i32()
            return [rp(et) for _ in range(n)]
        if t == 10:
            d = {}
            while True:
                et = u8()
                if et == 0:
                    break
                name = s()
                d[name] = rp(et)
            return d
        if t == 11:
            n = i32()
            v = list(struct.unpack_from(f">{n}i", data, pos))
            pos += 4 * n
            return v
        if t == 12:
            n = i32()
            v = list(struct.unpack_from(f">{n}q", data, pos))
            pos += 8 * n
            return v
        raise ValueError(f"Unknown NBT tag {t} at {pos}")

    rt = u8()
    _ = s()
    return rp(rt)


def convert_bundled_blueprints() -> int:
    """Decode Structurize gzipped-NBT `.blueprint` files into simple text `.sbp` files."""
    out_dir = MOD_DIR / "assets" / "structurize" / "schematics"
    out_dir.mkdir(parents=True, exist_ok=True)
    converted = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("assets/structurize/schematics/") or not name.endswith(".blueprint"):
                continue
            nbt = _read_nbt(gzip.decompress(z.read(name)))
            sx, sy, sz = int(nbt["size_x"]), int(nbt["size_y"]), int(nbt["size_z"])
            bp_name = str(nbt.get("name", Path(name).stem))
            palette = nbt.get("palette", [])
            raw_ints = nbt.get("blocks", [])
            raw_bytes = struct.pack(f">{len(raw_ints)}i", *raw_ints)
            indices = [struct.unpack_from(">h", raw_bytes, i * 2)[0] for i in range(sx * sy * sz)]

            lines = [
                f"NAME {bp_name}",
                f"SIZE {sx} {sy} {sz}",
            ]
            # Anchor metadata from first tagsubstitution tile entity
            for te in nbt.get("tile_entities", []):
                if te.get("id") == "structurize:tagsubstitution":
                    lines.append(f"ANCHOR {te.get('x', 0)} {te.get('y', 0)} {te.get('z', 0)}")
                    prov = te.get("blueprintDataProvider", {})
                    for entry in prov.get("posTagMap", []):
                        tp = entry.get("tagPos", {})
                        rx, ry, rz = int(tp.get("x", 0)), int(tp.get("y", 0)), int(tp.get("z", 0))
                        for titem in entry.get("tagNameList", []):
                            tname = str(titem.get("tagName", "")).strip()
                            if tname:
                                lines.append(f"TAG {rx} {ry} {rz} {tname}")
                    break

            for entry in palette:
                bname = str(entry.get("Name", "minecraft:air"))
                bname = LEGACY_BLOCK_FALLBACKS.get(bname, bname)
                lines.append(f"PAL {bname}")

            # Non-air blocks in y, z, x order
            for y in range(sy):
                for z in range(sz):
                    for x in range(sx):
                        idx = indices[(y * sz + z) * sx + x]
                        if idx != 0:
                            lines.append(f"BLK {x} {y} {z} {idx}")

            stem = Path(name).stem
            sbp_text = "\n".join(lines) + "\n"
            (out_dir / f"{stem}.sbp").write_text(sbp_text, encoding="utf-8")
            # Mirror into data/ so ServerData resource lookups work on dedicated servers too
            data_bp = MOD_DIR / "data" / "structurize" / "schematics"
            data_bp.mkdir(parents=True, exist_ok=True)
            (data_bp / f"{stem}.sbp").write_text(sbp_text, encoding="utf-8")
            converted += 1
    return converted


def main() -> None:
    if ASSET_POLICY != "PERMISSIVE_EXTRACT":
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}.")
        return

    # Clean previously generated directories so stale files never linger
    for sub in ("assets", "data"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)

    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    normalize_tags()
    recipes = convert_recipes()
    loot_tables = write_loot_tables()
    normalize_models()
    write_horizon_declarations()
    write_block_atlas()
    bps = convert_bundled_blueprints()
    bundle_notice()

    # Copy bundled lang & add Horizon-specific keys if needed
    import json

    lang_path = MOD_DIR / "assets" / "structurize" / "lang" / "en_us.json"
    if lang_path.exists():
        lang = json.loads(lang_path.read_text(encoding="utf-8"))
        lang.setdefault("item.structurize.blocksubstitution", "Placeholder Block")
        lang.setdefault("item.structurize.blocksolidsubstitution", "Solid Placeholder")
        lang.setdefault("item.structurize.blockfluidsubstitution", "Fluid Placeholder")
        lang.setdefault("item.structurize.blocktagsubstitution", "Tag Anchor Block")
        cc.write_json(lang_path, lang)

    # Assert zero unresolved #c: tags remain in active recipes
    for rpath in sorted((MOD_DIR / "data" / "structurize" / "recipe").glob("*.json")):
        txt = rpath.read_text(encoding="utf-8")
        if "#c:" in txt:
            raise RuntimeError(f"Unresolved #c: tag in {rpath}")

    print(
        f"[PERMISSIVE] data={counts} assets={assets} recipes_converted={recipes} "
        f"loot_tables={loot_tables} blueprints={bps}"
    )


if __name__ == "__main__":
    main()
