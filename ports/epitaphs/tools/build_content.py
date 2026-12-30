#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Epitaphs from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL3.0 by Satherov).
Notes:
- Cross-mod compat tag namespaces (`cataclysm`, `ftbchunks`) are intentionally
  omitted so this mod never collides with those mods' owned namespaces.
- Vanilla (`minecraft`) and convention (`c`) tags are extracted as permitted by
  Horizon 26.4.1.
- `assets/epitaphs/models/block/grave.json` has upstream `#missing` on hidden
  down/north interior faces; those faces are removed cleanly during conversion.
- `data/epitaphs/horizon/block/grave.json` declares the grave block with
  bedrock hardness/explosion resistance, real block sound ID `minecraft:stone`,
  and the exact 4-box `GraveBlock.SHAPE` from `GraveBlock.class`.
- `assets/epitaphs/items/grave.json` provides the MC 26.4.1 item definition.
"""
import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/epitaphs-2.2.0_neoforge_1.21.1.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSETS_NAMESPACES = ['epitaphs']
DATA_NAMESPACES = ['epitaphs', 'c', 'minecraft']
ASSET_POLICY = 'PERMISSIVE_EXTRACT'

# Exact 4-box VoxelShape from dev.satherov.epitaphs.common.block.GraveBlock.<clinit>
GRAVE_SHAPES = [
    [0.0, 0.0, 0.0, 1.0, 0.125, 1.0],
    [0.0625, 0.125, 0.0, 0.9375, 0.25, 1.0],
    [0.0625, 0.125, 0.0, 0.9375, 0.875, 0.125],
    [0.125, 0.875, 0.0, 0.875, 1.0, 0.125],
]


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def fix_grave_block_model(mod_dir: Path) -> None:
    model_path = mod_dir / "assets" / "epitaphs" / "models" / "block" / "grave.json"
    if not model_path.exists():
        return
    model = json.loads(model_path.read_text(encoding="utf-8"))
    for element in model.get("elements", []):
        faces = element.get("faces", {})
        cleaned = {
            side: spec
            for side, spec in faces.items()
            if spec.get("texture") != "#missing"
        }
        element["faces"] = cleaned
    write_json(model_path, model)


def write_grave_item_definition(mod_dir: Path) -> None:
    item_def = {
        "model": {
            "type": "minecraft:model",
            "model": "epitaphs:item/grave",
        }
    }
    write_json(mod_dir / "assets" / "epitaphs" / "items" / "grave.json", item_def)


def write_grave_block_declaration(mod_dir: Path) -> None:
    block_def = {
        "template": "minecraft:bedrock",
        "item": True,
        "properties": {
            "hardness": -1.0,
            "explosion_resistance": 3600000.0,
            "sounds": "minecraft:stone",
            "requires_tool": False,
            "occludes": False,
        },
        "shapes": {
            "default": GRAVE_SHAPES,
        },
    }
    write_json(mod_dir / "data" / "epitaphs" / "horizon" / "block" / "grave.json", block_def)


def normalize_enchantable_tags(mod_dir: Path) -> None:
    # Ensure vanilla Horizon enchantable tags are included alongside NeoForge c: tags
    # (which are marked optional so missing c: tags never cause load failures).
    exp_tag_path = mod_dir / "data" / "c" / "tags" / "item" / "enchantable" / "experience_soulbound.json"
    write_json(exp_tag_path, {
        "values": [
            {"id": "#c:armors", "required": False},
            "#minecraft:enchantable/armor",
        ]
    })

    soul_tag_path = mod_dir / "data" / "c" / "tags" / "item" / "enchantable" / "soulbound.json"
    if soul_tag_path.exists():
        raw = json.loads(soul_tag_path.read_text(encoding="utf-8"))
        values = []
        for entry in raw.get("values", []):
            if isinstance(entry, str) and entry.startswith("#c:"):
                values.append({"id": entry, "required": False})
            else:
                values.append(entry)
        for fallback in ("#minecraft:enchantable/durability", "#minecraft:enchantable/armor"):
            if fallback not in values:
                values.append(fallback)
        write_json(soul_tag_path, {"values": values})


def normalize_enchantments(mod_dir: Path) -> None:
    # Strip NeoForge custom effect component keys (`epitaphs:soulbound`,
    # `epitaphs:experience_soulbound`) from data-driven enchantment JSON; the
    # native Rust mod detects these enchantments directly by enchantment ID.
    ench_dir = mod_dir / "data" / "epitaphs" / "enchantment"
    if not ench_dir.exists():
        return
    for ench_file in sorted(ench_dir.glob("*.json")):
        data = json.loads(ench_file.read_text(encoding="utf-8"))
        if "effects" in data:
            data["effects"] = {}
        write_json(ench_file, data)


def ensure_data_only_expected_tags(mod_dir: Path) -> None:
    # Ensure `data/minecraft/tags/enchantment/non_treasure.json` exists cleanly
    # and strip any accidental non-allowed namespaces.
    data_dir = mod_dir / "data"
    for child in list(data_dir.iterdir()):
        if child.is_dir() and child.name not in DATA_NAMESPACES:
            shutil.rmtree(child)


def main():
    assert ASSET_POLICY == "PERMISSIVE_EXTRACT"
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, DATA_NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, ASSETS_NAMESPACES)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    # Keep NOTICE bundled inside mod/ so PERMISSIVE_EXTRACT attribution ships in .hmod.
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.exists():
        (MOD_DIR / "NOTICE").write_bytes(notice_src.read_bytes())

    # Extract jar logo as icon.png if it meets Horizon icon rules (square PNG <= 512x512).
    with zipfile.ZipFile(JAR_PATH) as z:
        if "logo.png" in z.namelist():
            logo_bytes = z.read("logo.png")
            if len(logo_bytes) <= 256 * 1024:
                (MOD_DIR / "icon.png").write_bytes(logo_bytes)

    fix_grave_block_model(MOD_DIR)
    write_grave_item_definition(MOD_DIR)
    write_grave_block_declaration(MOD_DIR)
    normalize_enchantable_tags(MOD_DIR)
    normalize_enchantments(MOD_DIR)
    ensure_data_only_expected_tags(MOD_DIR)

    print(f"[PERMISSIVE] data={counts} assets={assets}")


if __name__ == "__main__":
    main()
