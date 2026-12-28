#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data/item-defs/lang and Rust catalog for Rechiseled: Create.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or the .hmod.
- Client textures/models are supplied passively from the player's local jar via [[jar]] in
  mod/horizon-mod.toml (`take = ["assets/rechiseledcreate", "assets/minecraft/atlases"]`).
- Reads ONLY structural metadata (block IDs, blockstate property shapes, mineable tags, chiseling
  recipe relationships) from the ATM10A jar to emit clean-room Horizon 26.4.1 declarations and
  `mod/src/catalog.rs`.
"""
from __future__ import annotations

import json
import shutil
import zipfile
from pathlib import Path

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/rechiseledcreate-1.1.1-neoforge-mc1.21.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MOD_ID = "rechiseledcreate"

# Exact vanilla templates for stone material families (valid Horizon 26.4.1 block IDs).
STONE_TEMPLATES = {
    "andesite": ("minecraft:andesite", "minecraft:andesite_slab", "minecraft:andesite_stairs", "minecraft:andesite"),
    "diorite": ("minecraft:diorite", "minecraft:diorite_slab", "minecraft:diorite_stairs", "minecraft:diorite"),
    "granite": ("minecraft:granite", "minecraft:granite_slab", "minecraft:granite_stairs", "minecraft:granite"),
    "deepslate": ("minecraft:deepslate", "minecraft:cobbled_deepslate_slab", "minecraft:cobbled_deepslate_stairs", "minecraft:deepslate"),
    "calcite": ("minecraft:calcite", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:calcite"),
    "tuff": ("minecraft:tuff", "minecraft:tuff_slab", "minecraft:tuff_stairs", "minecraft:tuff"),
    "dripstone": ("minecraft:dripstone_block", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:dripstone_block"),
    "asurine": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "crimsite": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "limestone": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "ochrum": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "scorchia": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "scoria": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "veridium": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "rose_quartz": ("minecraft:amethyst_block", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:amethyst_block"),
}


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def clean_generated_dirs() -> None:
    for rel in (
        "data/rechiseledcreate",
        "data/rechiseled",
        "data/minecraft",
        "assets/rechiseledcreate",
    ):
        target = MOD_DIR / rel
        if target.exists():
            shutil.rmtree(target)


def pretty_name(block_id: str) -> str:
    """Clean-room display name derived purely from the block ID string."""
    if block_id == "mechanical_chisel":
        return "Mechanical Chisel"
    connecting = block_id.endswith("_connecting")
    base = block_id[:-11] if connecting else block_id
    words = [w.capitalize() for w in base.split("_") if w]
    label = " ".join(words)
    return f"{label} (Connecting)" if connecting else label


def stone_family_for(block_id: str) -> tuple[str, str, str, str]:
    for prefix, tpl in STONE_TEMPLATES.items():
        if block_id.startswith(prefix + "_"):
            return tpl
    return ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone")


def block_decl_for(block_id: str, props: tuple[str, ...]) -> dict:
    if block_id == "mechanical_chisel":
        return {
            "template": "minecraft:stone",
            "item": True,
            "state_properties": {
                "axis_along_first": {"type": "boolean"},
                "facing": {
                    "type": "enum",
                    "values": ["down", "up", "north", "south", "east", "west"],
                },
                "flipped": {"type": "boolean"},
            },
            "default_state": {
                "axis_along_first": "false",
                "facing": "up",
                "flipped": "false",
            },
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:stone",
                "requires_tool": False,
            },
        }
    if props == ("axis",):
        # Create-style wooden framed windows: inherit translucency/occlusion from minecraft:glass
        # and declare axis=x/y/z to match upstream blockstates.
        return {
            "template": "minecraft:glass",
            "item": True,
            "state_properties": {
                "axis": {"type": "enum", "values": ["x", "y", "z"]},
            },
            "default_state": {"axis": "y"},
            "properties": {
                "hardness": 0.3,
                "explosion_resistance": 0.3,
                "sounds": "minecraft:glass",
                "requires_tool": False,
            },
        }
    full_tpl, slab_tpl, stair_tpl, sound_block = stone_family_for(block_id)
    if props == ("type",):
        return {
            "template": slab_tpl,
            "item": True,
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 6.0,
                "sounds": sound_block,
                "requires_tool": True,
            },
        }
    if props == ("facing", "half", "shape"):
        return {
            "template": stair_tpl,
            "item": True,
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 6.0,
                "sounds": sound_block,
                "requires_tool": True,
            },
        }
    return {
        "template": full_tpl,
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": sound_block,
            "requires_tool": True,
        },
    }


def loot_table_for(block_id: str, is_slab: bool) -> dict:
    full_id = f"{MOD_ID}:{block_id}"
    if is_slab:
        return {
            "type": "minecraft:block",
            "random_sequence": f"{MOD_ID}:blocks/{block_id}",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": full_id,
                            "modifier": [
                                {
                                    "type": "minecraft:set_count",
                                    "count": 2,
                                    "condition": {
                                        "type": "minecraft:match_block",
                                        "blocks": full_id,
                                        "state": {"type": "double"},
                                    },
                                },
                                {"type": "minecraft:explosion_decay"},
                            ],
                        }
                    ],
                }
            ],
        }
    return {
        "type": "minecraft:block",
        "random_sequence": f"{MOD_ID}:blocks/{block_id}",
        "pools": [
            {
                "rolls": 1,
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": full_id,
                    }
                ],
            }
        ],
    }


def rust_opt_str(val: str | None) -> str:
    return f'Some("{val}")' if val else "None"


def worth_to_halves(val: object, default: int) -> int:
    if isinstance(val, (int, float)):
        return max(1, int(round(val * 2)))
    return default


def parse_chiseling_entry(entry: object) -> dict:
    if isinstance(entry, str):
        return {
            "block": entry,
            "connecting_block": None,
            "slab": None,
            "slab_halves": 1,
            "connecting_slab": None,
            "connecting_slab_halves": 1,
            "stairs": None,
            "connecting_stairs": None,
        }
    assert isinstance(entry, dict)
    return {
        "block": entry.get("block"),
        "connecting_block": entry.get("connecting_block"),
        "slab": entry.get("slab"),
        "slab_halves": worth_to_halves(entry.get("slab_worth"), 1),
        "connecting_slab": entry.get("connecting_slab"),
        "connecting_slab_halves": worth_to_halves(entry.get("connecting_slab_worth"), 1),
        "stairs": entry.get("stairs"),
        "connecting_stairs": entry.get("connecting_stairs"),
    }


def write_catalog_rs(
    all_blocks: list[str],
    window_blocks: list[str],
    full_blocks: list[str],
    slab_blocks: list[str],
    stair_blocks: list[str],
    families: list[tuple[str, list[dict]]],
) -> None:
    lines: list[str] = [
        "// @generated by tools/build_content.py from jar metadata — do not edit manually.",
        "//! Clean-room block and chiseling recipe catalog for Rechiseled: Create (zero Horizon types).",
        "",
        "/// One entry inside a chiseling family.",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
        "pub struct ChiselingEntryDef {",
        "    pub block: Option<&'static str>,",
        "    pub connecting_block: Option<&'static str>,",
        "    pub slab: Option<&'static str>,",
        "    pub slab_halves: u32,",
        "    pub connecting_slab: Option<&'static str>,",
        "    pub connecting_slab_halves: u32,",
        "    pub stairs: Option<&'static str>,",
        "    pub connecting_stairs: Option<&'static str>,",
        "}",
        "",
        "/// One named chiseling recipe family.",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
        "pub struct ChiselingFamilyDef {",
        "    pub id: &'static str,",
        "    pub entries: &'static [ChiselingEntryDef],",
        "}",
        "",
    ]

    def emit_slice(name: str, items: list[str]) -> None:
        lines.append(f"pub const {name}: &[&str] = &[")
        for item in items:
            lines.append(f'    "{MOD_ID}:{item}",')
        lines.append("];")
        lines.append("")

    emit_slice("ALL_BLOCKS", all_blocks)
    emit_slice("WINDOW_BLOCKS", window_blocks)
    emit_slice("FULL_BLOCKS", full_blocks)
    emit_slice("SLAB_BLOCKS", slab_blocks)
    emit_slice("STAIR_BLOCKS", stair_blocks)

    lines.append("pub const CHISELING_FAMILIES: &[ChiselingFamilyDef] = &[")
    for fam_id, entries in families:
        lines.append("    ChiselingFamilyDef {")
        lines.append(f'        id: "{fam_id}",')
        lines.append("        entries: &[")
        for e in entries:
            lines.append(
                "            ChiselingEntryDef { "
                f"block: {rust_opt_str(e['block'])}, "
                f"connecting_block: {rust_opt_str(e['connecting_block'])}, "
                f"slab: {rust_opt_str(e['slab'])}, "
                f"slab_halves: {e['slab_halves']}, "
                f"connecting_slab: {rust_opt_str(e['connecting_slab'])}, "
                f"connecting_slab_halves: {e['connecting_slab_halves']}, "
                f"stairs: {rust_opt_str(e['stairs'])}, "
                f"connecting_stairs: {rust_opt_str(e['connecting_stairs'])} "
                "},"
            )
        lines.append("        ],")
        lines.append("    },")
    lines.append("];")
    lines.append("")

    out_path = MOD_DIR / "src" / "catalog.rs"
    out_path.write_text("\n".join(lines), encoding="utf-8")


def main() -> None:
    clean_generated_dirs()

    with zipfile.ZipFile(JAR_PATH) as z:
        names = sorted(z.namelist())
        block_props: dict[str, tuple[str, ...]] = {}
        for n in names:
            if n.startswith("assets/rechiseledcreate/blockstates/") and n.endswith(".json"):
                bid = n.split("/")[-1][:-5]
                data = json.loads(z.read(n).decode("utf-8"))
                keys = sorted(data.get("variants", {}).keys())
                props = tuple(sorted(p.split("=")[0] for p in keys[0].split(",") if "=" in p)) if keys else ()
                block_props[bid] = props

        axe_tag = json.loads(z.read("data/minecraft/tags/block/mineable/axe.json").decode("utf-8"))
        pickaxe_tag = json.loads(z.read("data/minecraft/tags/block/mineable/pickaxe.json").decode("utf-8"))

        families: list[tuple[str, list[dict]]] = []
        for n in names:
            if "/chiseling_recipes/" not in n or not n.endswith(".json"):
                continue
            parts = n.split("/")
            ns, fname = parts[1], parts[-1][:-5]
            fam_id = f"{MOD_ID}:{fname}" if ns == MOD_ID else f"{MOD_ID}:{fname}_create"
            raw = json.loads(z.read(n).decode("utf-8"))
            entries = [parse_chiseling_entry(e) for e in raw.get("entries", [])]
            families.append((fam_id, entries))
            # Store all chiseling recipe metadata cleanly under our own namespace only.
            out_name = fname if ns == MOD_ID else f"{fname}_create"
            write_json(
                MOD_DIR / "data" / MOD_ID / "chiseling_recipe" / f"{out_name}.json",
                {
                    "type": f"{MOD_ID}:chiseling",
                    "source_family": f"{ns}:{fname}",
                    "overwrite": bool(raw.get("overwrite", False)),
                    "entries": entries,
                },
            )

    all_blocks = sorted(block_props.keys())
    window_blocks = [b for b in all_blocks if block_props[b] == ("axis",)]
    full_blocks = [b for b in all_blocks if block_props[b] == ()]
    slab_blocks = [b for b in all_blocks if block_props[b] == ("type",)]
    stair_blocks = [b for b in all_blocks if block_props[b] == ("facing", "half", "shape")]

    lang: dict[str, str] = {
        f"itemGroup.{MOD_ID}.main": "Rechiseled: Create",
    }

    for bid in all_blocks:
        props = block_props[bid]
        write_json(
            MOD_DIR / "data" / MOD_ID / "horizon" / "block" / f"{bid}.json",
            block_decl_for(bid, props),
        )
        write_json(
            MOD_DIR / "data" / MOD_ID / "loot_table" / "blocks" / f"{bid}.json",
            loot_table_for(bid, is_slab=(props == ("type",))),
        )
        # Clean-room Horizon 26.4.1 item model definition pointing at the passive [[jar]] block model.
        write_json(
            MOD_DIR / "assets" / MOD_ID / "items" / f"{bid}.json",
            {"model": {"type": "minecraft:model", "model": f"{MOD_ID}:block/{bid}"}},
        )
        lang[f"block.{MOD_ID}.{bid}"] = pretty_name(bid)

    write_json(
        MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / "main.json",
        {
            "title": f"itemGroup.{MOD_ID}.main",
            "icon": f"{MOD_ID}:rose_quartz_polished_block",
            "items": [f"{MOD_ID}:{b}" for b in all_blocks],
        },
    )

    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json",
        {"replace": False, "values": sorted(axe_tag.get("values", []))},
    )
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": sorted(pickaxe_tag.get("values", []))},
    )

    # Clean-room standalone 26.4.1 crafting recipe for the Mechanical Chisel (Create/Rechiseled
    # are not present standalone; upstream recipe is create:andesite_casing + rechiseled:chisel).
    write_json(
        MOD_DIR / "data" / MOD_ID / "recipe" / "mechanical_chisel.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": [" I ", "ASA", " A "],
            "key": {
                "I": "minecraft:iron_ingot",
                "S": "minecraft:stonecutter",
                "A": "minecraft:andesite",
            },
            "result": {"id": f"{MOD_ID}:mechanical_chisel"},
        },
    )

    write_json(MOD_DIR / "assets" / MOD_ID / "lang" / "en_us.json", lang)
    write_catalog_rs(all_blocks, window_blocks, full_blocks, slab_blocks, stair_blocks, families)

    print(
        f"[ARR_USE_JAR clean-room] blocks={len(all_blocks)} "
        f"(windows={len(window_blocks)}, full={len(full_blocks)}, "
        f"slabs={len(slab_blocks)}, stairs={len(stair_blocks)}, "
        f"machines={len(all_blocks) - len(window_blocks) - len(full_blocks) - len(slab_blocks) - len(stair_blocks)}) "
        f"families={len(families)} item_defs={len(all_blocks)}"
    )


if __name__ == "__main__":
    main()
