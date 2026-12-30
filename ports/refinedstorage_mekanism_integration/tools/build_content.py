#!/usr/bin/env python3
"""Generate mod/assets, mod/data, and mod/src/compat_recipes.rs for
Refined Storage - Mekanism Integration from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license — upstream attribution preserved in
NOTICE and bundled into mod/NOTICE inside the .hmod package).
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/refinedstorage-mekanism-integration-1.2.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "refinedstorage_mekanism_integration"
NAMESPACES = [NS]

# Exact tiers from com.refinedmods.refinedstorage.mekanism.storage.ChemicalStorageVariant
TIERS = [
    "64b",
    "256b",
    "1024b",
    "8192b",
    "creative",
]

PART_TIERS = ["64b", "256b", "1024b", "8192b"]

BLOCKS = [f"{tier}_chemical_storage_block" for tier in TIERS]
DISKS = [f"{tier}_chemical_storage_disk" for tier in TIERS]
PARTS = [f"{tier}_chemical_storage_part" for tier in PART_TIERS]
ALL_ITEMS = PARTS + DISKS + BLOCKS

# Valid lower-tier upgrade sources matching StorageContainerUpgradeRecipe
UPGRADE_SOURCES = {
    "256b": ["64b"],
    "1024b": ["64b", "256b"],
    "8192b": ["64b", "256b", "1024b"],
}

# Exact block properties from com.refinedmods.refinedstorage.common.content.BlockConstants.PROPERTIES:
#   BlockBehaviour.Properties.of().strength(2.0f, 6.0f).sound(SoundType.STONE)
# Exact item properties from ChemicalStorageBlockBlockItem / ChemicalStorageDiskItem:
#   Item.Properties.stacksTo(1).fireResistant()
FIRE_RESISTANT = {"types": "#minecraft:is_fire"}

STORAGE_COMPONENT_ID = f"{NS}:chemical_storage"
# MC 26.4.1 sprite format verified from vanilla data/minecraft/advancement/story/root.json
ADVANCEMENT_ROOT_BG = "minecraft:gui/advancements/backgrounds/stone"


def clean_generated_dirs() -> None:
    for sub in ("assets", "data"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)
        p.mkdir(parents=True, exist_ok=True)


def sync_notice_into_mod() -> list[str]:
    """Ensure upstream MIT attribution NOTICE is bundled inside mod/ (and thus inside .hmod)."""
    copied: list[str] = []
    notice = PORT_DIR / "NOTICE"
    if notice.exists():
        dst = MOD_DIR / "NOTICE"
        shutil.copy2(notice, dst)
        copied.append("NOTICE")
    for name in ("LICENSE", "LICENSE.txt", "LICENSE.md"):
        src = PORT_DIR / name
        if src.exists():
            shutil.copy2(src, MOD_DIR / name)
            copied.append(name)
    return copied


def write_horizon_declarations() -> dict[str, int]:
    counts = {"blocks": 0, "items": 0, "item_defs": 0, "creative_tabs": 0}

    # 5 chemical storage blocks (item: true, stack 1, fire resistant via components)
    for block_id in BLOCKS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json",
            {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": False,
                    "occludes": True,
                },
                "components": {
                    "minecraft:max_stack_size": 1,
                    "minecraft:damage_resistant": FIRE_RESISTANT,
                },
            },
        )
        cc.write_item_definition(MOD_DIR, NS, block_id, f"{NS}:item/{block_id}")
        counts["blocks"] += 1
        counts["item_defs"] += 1

    # 5 chemical storage disks (stack 1, fire resistant)
    for disk_id in DISKS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{disk_id}.json",
            {
                "template": "minecraft:iron_ingot",
                "max_stack_size": 1,
                "components": {
                    "minecraft:damage_resistant": FIRE_RESISTANT,
                },
            },
        )
        cc.write_item_definition(MOD_DIR, NS, disk_id, f"{NS}:item/{disk_id}")
        counts["items"] += 1
        counts["item_defs"] += 1

    # 4 chemical storage parts (stack 64)
    for part_id in PARTS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{part_id}.json",
            {
                "template": "minecraft:iron_ingot",
                "max_stack_size": 64,
            },
        )
        cc.write_item_definition(MOD_DIR, NS, part_id, f"{NS}:item/{part_id}")
        counts["items"] += 1
        counts["item_defs"] += 1

    # Creative tab containing all 14 mod items
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "main.json",
        {
            "title": f"itemGroup.{NS}.main",
            "icon": f"{NS}:64b_chemical_storage_disk",
            "items": [f"{NS}:{item_id}" for item_id in ALL_ITEMS],
        },
    )
    counts["creative_tabs"] += 1
    return counts


def normalize_model_parents() -> int:
    """Prefix bare vanilla model parents (e.g. `block/cube_all`, `item/generated`) with `minecraft:`."""
    models_dir = MOD_DIR / "assets" / NS / "models"
    if not models_dir.exists():
        return 0
    patched = 0
    for path in sorted(models_dir.rglob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        parent = data.get("parent")
        if isinstance(parent, str) and ":" not in parent:
            data["parent"] = f"minecraft:{parent}"
            cc.write_json(path, data)
            patched += 1
    return patched


def write_blocks_atlas() -> int:
    """Register all block and item textures used by models in `assets/minecraft/atlases/blocks.json`."""
    models_dir = MOD_DIR / "assets" / NS / "models"
    refs: set[str] = set()
    for path in sorted(models_dir.rglob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        textures = data.get("textures")
        if isinstance(textures, dict):
            for val in textures.values():
                if isinstance(val, str) and val.startswith(f"{NS}:"):
                    refs.add(val)
    sources = [{"type": "minecraft:single", "resource": ref} for ref in sorted(refs)]
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": sources},
    )
    return len(sources)


def patch_lang_files() -> None:
    en_us_path = MOD_DIR / "assets" / NS / "lang" / "en_us.json"
    if not en_us_path.exists():
        return
    lang = json.loads(en_us_path.read_text(encoding="utf-8"))
    lang[f"itemGroup.{NS}.main"] = "RS - Mekanism Integration"
    lang[f"item.{NS}.64b_chemical_storage_block"] = "64B Chemical Storage Block"
    lang[f"item.{NS}.256b_chemical_storage_block"] = "256B Chemical Storage Block"
    lang[f"item.{NS}.1024b_chemical_storage_block"] = "1024B Chemical Storage Block"
    lang[f"item.{NS}.8192b_chemical_storage_block"] = "8192B Chemical Storage Block"
    lang[f"item.{NS}.creative_chemical_storage_block"] = "Creative Chemical Storage Block"
    cc.write_json(en_us_path, lang)


def convert_loot_tables() -> int:
    """Write MC 26.4.1 block loot tables using `modifier` `copy_components` and `random_sequence`."""
    loot_dir = MOD_DIR / "data" / NS / "loot_table" / "blocks"
    if not loot_dir.exists():
        return 0
    converted = 0
    for path in sorted(loot_dir.glob("*.json")):
        block_id = path.stem
        cc.write_json(
            path,
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "modifier": {
                                    "type": "minecraft:copy_components",
                                    "include": [
                                        "minecraft:custom_name",
                                        "minecraft:custom_data",
                                        STORAGE_COMPONENT_ID,
                                    ],
                                    "source": "block_entity",
                                },
                                "name": f"{NS}:{block_id}",
                            }
                        ],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{block_id}",
            },
        )
        converted += 1
    return converted


def convert_advancements() -> int:
    """Remove absent foreign parent `refinedstorage:drives` and provide MC 26.4.1 root background."""
    adv_dir = MOD_DIR / "data" / NS / "advancement"
    if not adv_dir.exists():
        return 0
    converted = 0
    for path in sorted(adv_dir.glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        parent = data.get("parent", "")
        if isinstance(parent, str) and parent.startswith(("refinedstorage:", "mekanism:")):
            data.pop("parent", None)
        if "parent" not in data and isinstance(data.get("display"), dict):
            data["display"].setdefault("background", ADVANCEMENT_ROOT_BG)
        cc.write_json(path, data)
        converted += 1
    return converted


def convert_upgrade_recipes() -> int:
    """Convert custom RS upgrade recipes into Horizon/vanilla `minecraft:crafting_shapeless` recipes.

    Runtime `prepare_item_craft_result` preserves stored chemical contents when upgrading.
    """
    recipe_dir = MOD_DIR / "data" / NS / "recipe"
    if not recipe_dir.exists():
        return 0
    converted = 0
    for path in sorted(recipe_dir.glob("*_upgrade.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        rtype = data.get("type")
        target = data.get("to")
        if rtype not in (
            f"{NS}:chemical_storage_disk_upgrade",
            f"{NS}:chemical_storage_block_upgrade",
        ):
            continue
        if target not in UPGRADE_SOURCES:
            path.unlink(missing_ok=True)
            continue
        kind = "disk" if rtype.endswith("disk_upgrade") else "block"
        sources = UPGRADE_SOURCES[target]
        path.unlink(missing_ok=True)
        for src in sources:
            out_path = recipe_dir / f"{target}_chemical_storage_{kind}_upgrade_from_{src}.json"
            cc.write_json(
                out_path,
                {
                    "type": "minecraft:crafting_shapeless",
                    "category": "misc",
                    "ingredients": [
                        f"{NS}:{src}_chemical_storage_{kind}",
                        f"{NS}:{target}_chemical_storage_part",
                    ],
                    "result": {
                        "id": f"{NS}:{target}_chemical_storage_{kind}",
                        "count": 1,
                    },
                },
            )
            converted += 1
    return converted


def normalize_minecraft_pickaxe_tag() -> None:
    """Copy `data/minecraft/tags/block/mineable/pickaxe.json` with `replace: false`."""
    rel = "data/minecraft/tags/block/mineable/pickaxe.json"
    with zipfile.ZipFile(JAR_PATH) as z:
        if rel not in z.namelist():
            return
        data = json.loads(z.read(rel).decode("utf-8"))
    data["replace"] = False
    cc.write_json(MOD_DIR / rel, data)


def convert_and_gate_recipes() -> dict[str, int]:
    """Normalize recipes to MC 26.4.1 flat syntax and gate cross-mod recipes via `data_pack_files`.

    Standalone Horizon loads only the 12 self-contained upgrade recipes from `mod/data/`, avoiding
    all `invalid data file` and unresolved `#c:*` tag warnings. The 16 cross-mod recipes requiring
    `refinedstorage`, `mekanism`, or `#c:*` tags are emitted into `mod/src/compat_recipes.rs` and
    contributed dynamically in `Hooks::data_pack_files` only when the required mods are present.
    """
    recipe_dir = MOD_DIR / "data" / NS / "recipe"
    stats = {"standalone": 0, "gated": 0}
    if not recipe_dir.exists():
        return stats

    def norm_ing(ing: object) -> object:
        if isinstance(ing, dict):
            if "item" in ing and len(ing) == 1:
                return ing["item"]
            if "tag" in ing and len(ing) == 1:
                t = ing["tag"]
                return t if t.startswith("#") else f"#{t}"
        return ing

    gated_entries: list[tuple[str, bool, bool, str]] = []
    for path in sorted(recipe_dir.glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        rtype = data.get("type")
        if rtype == "minecraft:crafting_shaped" and "key" in data:
            data["key"] = {k: norm_ing(v) for k, v in data["key"].items()}
        elif rtype == "minecraft:crafting_shapeless" and "ingredients" in data:
            data["ingredients"] = [norm_ing(v) for v in data["ingredients"]]

        compact = json.dumps(data, sort_keys=True, separators=(",", ":"))
        req_rs = ("refinedstorage:" in compact) or ("#c:silicon" in compact)
        req_mek = ("mekanism:" in compact) or ("#c:ingots/osmium" in compact)
        req_c = "#c:" in compact

        if req_rs or req_mek or req_c:
            # Remove from static mod/data/ so standalone loads cleanly with 0 errors/warnings
            path.unlink()
            # Gate `#c:ingots/osmium` on mekanism, `#c:silicon` / `refinedstorage:*` on refinedstorage
            gated_entries.append((f"recipe/{NS}:{path.stem}", req_rs, req_mek or req_c, compact))
            stats["gated"] += 1
        else:
            cc.write_json(path, data)
            stats["standalone"] += 1

    rust_lines = [
        "//! Generated by `tools/build_content.py` — do not edit by hand.",
        "//!",
        "//! Cross-mod recipes referencing `refinedstorage:*`, `mekanism:*`, or `#c:*` tags.",
        "//! Contributed dynamically via `Hooks::data_pack_files` only when the required",
        "//! parent mods are present in `host.mods()`, keeping standalone loads error-free.",
        "",
        "/// A gated cross-mod recipe emitted via `Hooks::data_pack_files`.",
        "pub struct CompatRecipe {",
        "    /// Data pack overlay key (`recipe/<ns>:<path>` without `.json`).",
        "    pub key: &'static str,",
        "    /// True when the recipe requires the `refinedstorage` mod (or `#c:silicon`).",
        "    pub requires_refinedstorage: bool,",
        "    /// True when the recipe requires the `mekanism` mod (or `#c:*` common tags).",
        "    pub requires_mekanism: bool,",
        "    /// Normalized MC 26.4.1 recipe JSON payload.",
        "    pub json: &'static str,",
        "}",
        "",
        "/// All gated upstream recipes (16 total).",
        "pub const COMPAT_RECIPES: &[CompatRecipe] = &[",
    ]
    for key, req_rs, req_mek, payload in gated_entries:
        rs_lit = "true" if req_rs else "false"
        mek_lit = "true" if req_mek else "false"
        rust_lines.append(
            f"    CompatRecipe {{\n"
            f"        key: {json.dumps(key)},\n"
            f"        requires_refinedstorage: {rs_lit},\n"
            f"        requires_mekanism: {mek_lit},\n"
            f"        json: {json.dumps(payload)},\n"
            f"    }},"
        )
    rust_lines.append("];")
    rust_lines.append("")
    compat_path = MOD_DIR / "src" / "compat_recipes.rs"
    compat_path.write_text("\n".join(rust_lines), encoding="utf-8")
    return stats


def main() -> None:
    clean_generated_dirs()
    data_counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    asset_count = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    normalize_minecraft_pickaxe_tag()
    horizon_counts = write_horizon_declarations()
    models_patched = normalize_model_parents()
    atlas_sources = write_blocks_atlas()
    patch_lang_files()
    loot_converted = convert_loot_tables()
    adv_converted = convert_advancements()
    upgrade_recipes = convert_upgrade_recipes()
    recipe_stats = convert_and_gate_recipes()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    bundled_notice = sync_notice_into_mod()
    print(
        f"[PERMISSIVE] data={data_counts} assets={asset_count} "
        f"horizon={horizon_counts} models_patched={models_patched} "
        f"atlas_sources={atlas_sources} loot_converted={loot_converted} "
        f"adv_converted={adv_converted} upgrade_recipes={upgrade_recipes} "
        f"recipes={recipe_stats} licenses={licenses} bundled={bundled_notice}"
    )


if __name__ == "__main__":
    main()
