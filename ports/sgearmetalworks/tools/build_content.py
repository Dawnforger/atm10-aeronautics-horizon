#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and layer assets for Silent Gear Metalworks.

Asset policy: ARR_USE_JAR
- NEVER copies textures, models, sounds, lang files, or data files from the upstream jar.
- Lets `[[jar]]` (`take = ["assets/sgearmetalworks"]`) serve the authentic upstream textures
  (including the 139-frame animated `uru_metal_block.png` and all 34 `textures/item/silentgear/*_cast.png`).
- Emits ONLY clean-room Horizon 26.4.1 `items/*.json` definitions, fallback animated molten sprites
  (replacing missing `productivemetalworks:block/fluid/molten_metal`), `models/block/molten_*.json`
  overrides, clean-room `en_us.json` (adding `itemGroup.sgearmetalworks.sgearmetalworks`), and
  clean-room `data/` under `sgearmetalworks`, `c`, and `minecraft`.
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "sgearmetalworks"

# Exact ARGB colors matching SGearMetalworksRegistrator bytecode (7 core metals)
# and Silent Gems material definitions (21 gems).
MOLTEN_FLUIDS: list[tuple[str, str, int, str]] = [
    # (path, display_name, argb_u32, kind)
    ("molten_crimson_iron", "Molten Crimson Iron", 0xFFF0466E, "metal"),
    ("molten_crimson_steel", "Molten Crimson Steel", 0xFFD9143B, "metal"),
    ("molten_blaze_gold", "Molten Blaze Gold", 0xFFD94708, "metal"),
    ("molten_azure_silver", "Molten Azure Silver", 0xFFCFA0F3, "metal"),
    ("molten_azure_electrum", "Molten Azure Electrum", 0xFF0C21DD, "metal"),
    ("molten_tyrian_steel", "Molten Tyrian Steel", 0xFFAE107E, "metal"),
    ("molten_uru_metal", "Molten Uru Metal", 0xFF0B2037, "metal"),
    ("molten_alexandrite", "Molten Alexandrite", 0xFFAB37E5, "gem"),
    ("molten_ammolite", "Molten Ammolite", 0xFFDB2BFF, "gem"),
    ("molten_aquamarine", "Molten Aquamarine", 0xFF6EE9F4, "gem"),
    ("molten_black_diamond", "Molten Black Diamond", 0xFF5F524C, "gem"),
    ("molten_carnelian", "Molten Carnelian", 0xFFE04D1D, "gem"),
    ("molten_citrine", "Molten Citrine", 0xFFC78B03, "gem"),
    ("molten_garnet", "Molten Garnet", 0xFF970000, "gem"),
    ("molten_heliodor", "Molten Heliodor", 0xFFE6C51D, "gem"),
    ("molten_iolite", "Molten Iolite", 0xFF7543F5, "gem"),
    ("molten_kyanite", "Molten Kyanite", 0xFF41C4F3, "gem"),
    ("molten_moldavite", "Molten Moldavite", 0xFFA6D923, "gem"),
    ("molten_opal", "Molten Opal", 0xFFDDFFE4, "gem"),
    ("molten_pearl", "Molten Pearl", 0xFFD3CBBF, "gem"),
    ("molten_peridot", "Molten Peridot", 0xFF29DB18, "gem"),
    ("molten_rose_quartz", "Molten Rose Quartz", 0xFFFF4EAB, "gem"),
    ("molten_ruby", "Molten Ruby", 0xFFE61D1D, "gem"),
    ("molten_sapphire", "Molten Sapphire", 0xFF1D60E5, "gem"),
    ("molten_tanzanite", "Molten Tanzanite", 0xFF3D00B9, "gem"),
    ("molten_topaz", "Molten Topaz", 0xFFE6711D, "gem"),
    ("molten_turquoise", "Molten Turquoise", 0xFF3DF4BD, "gem"),
    ("molten_white_diamond", "Molten White Diamond", 0xFFD5C1D2, "gem"),
]

CASTS: list[tuple[str, str]] = [
    ("sword_cast", "Sword Cast"),
    ("katana_cast", "Katana Cast"),
    ("machete_cast", "Machete Cast"),
    ("spear_cast", "Spear Cast"),
    ("trident_cast", "Trident Cast"),
    ("knife_cast", "Knife Cast"),
    ("dagger_cast", "Dagger Cast"),
    ("pickaxe_cast", "Pickaxe Cast"),
    ("shovel_cast", "Shovel Cast"),
    ("axe_cast", "Axe Cast"),
    ("paxel_cast", "Paxel Cast"),
    ("hammer_cast", "Hammer Cast"),
    ("excavator_cast", "Excavator Cast"),
    ("hoe_cast", "Hoe Cast"),
    ("mattock_cast", "Mattock Cast"),
    ("prospector_hammer_cast", "Prospector Hammer Cast"),
    ("saw_cast", "Saw Cast"),
    ("sickle_cast", "Sickle Cast"),
    ("shears_cast", "Shears Cast"),
    ("fishing_rod_cast", "Fishing Rod Cast"),
    ("bow_cast", "Bow Cast"),
    ("crossbow_cast", "Crossbow Cast"),
    ("slingshot_cast", "Slingshot Cast"),
    ("arrow_cast", "Arrow Cast"),
    ("ring_cast", "Ring Cast"),
    ("bracelet_cast", "Bracelet Cast"),
    ("necklace_cast", "Necklace Cast"),
    ("helmet_cast", "Helmet Cast"),
    ("chestplate_cast", "Chestplate Cast"),
    ("leggings_cast", "Leggings Cast"),
    ("boots_cast", "Boots Cast"),
    ("shield_cast", "Shield Cast"),
    ("tool_rod_cast", "Tool Rod Cast"),
    ("tip_cast", "Tip Cast"),
]

BLUEPRINT_OVERRIDES = [
    "silentgear:rod_blueprint",
    "silentgear:pickaxe_blueprint",
    "silentgear:axe_blueprint",
    "silentgear:shovel_blueprint",
    "silentgear:sword_blueprint",
    "silentgear:sickle_blueprint",
    "silentgear:saw_blueprint",
    "silentgear:knife_blueprint",
    "silentgear:katana_blueprint",
    "silentgear:hoe_blueprint",
    "silentgear:bow_blueprint",
    "silentgear:crossbow_blueprint",
    "silentgear:shield_blueprint",
    "silentgear:helmet_blueprint",
    "silentgear:chestplate_blueprint",
    "silentgear:leggings_blueprint",
    "silentgear:boots_blueprint",
    "silentgear:bracelet_blueprint",
    "silentgear:necklace_blueprint",
    "silentgear:ring_blueprint",
    "silentgear:shears_blueprint",
    "silentgear:tip_blueprint",
    "silentgear:arrow_blueprint",
    "silentgear:machete_blueprint",
    "silentgear:trident_blueprint",
    "silentgear:spear_blueprint",
    "silentgear:dagger_blueprint",
    "silentgear:fishing_rod_blueprint",
    "silentgear:mattock_blueprint",
    "silentgear:slingshot_blueprint",
    "silentgear:mace_blueprint",
    "silentgear:hammer_blueprint",
    "silentgear:paxel_blueprint",
    "silentgear:excavator_blueprint",
    "silentgear:prospector_hammer_blueprint",
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png(path: Path, width: int, height: int, rgba_rows: list[bytes]) -> None:
    """Write a minimal RGBA PNG using Python stdlib only."""
    def chunk(tag: bytes, payload: bytes) -> bytes:
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", zlib.crc32(tag + payload) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    raw = b"".join(b"\x00" + row for row in rgba_rows)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def gen_molten_sprites(still_path: Path, flow_path: Path) -> None:
    """Clean-room grayscale molten fluid sprites (tinted by each fluid's exact ARGB color)."""
    # 4-frame vertical strip (16x64) for subtle molten shimmer.
    frames = 4
    still_rows: list[bytes] = []
    flow_rows: list[bytes] = []
    for f in range(frames):
        for y in range(16):
            s_row = bytearray()
            fl_row = bytearray()
            for x in range(16):
                # Smooth rippled value in 175..255 so dark/bright tints stay vibrant.
                wave = ((x * 7 + y * 5 + f * 4) % 16)
                swirl = ((x * 3 - y * 4 + f * 3) % 16)
                v = 195 + int(45 * (0.5 + 0.5 * ((wave - 8) / 8.0) * ((swirl - 8) / 8.0)))
                v = max(175, min(255, v))
                s_row.extend((v, v, v, 255))

                fv = 185 + ((x * 5 + (y + f * 4) * 9) % 70)
                fv = max(175, min(255, fv))
                fl_row.extend((fv, fv, fv, 255))
            still_rows.append(bytes(s_row))
            flow_rows.append(bytes(fl_row))

    write_png(still_path, 16, 16 * frames, still_rows)
    write_png(flow_path, 16, 16 * frames, flow_rows)
    write_json(still_path.with_suffix(".png.mcmeta"), {"animation": {"frametime": 6, "interpolate": True}})
    write_json(flow_path.with_suffix(".png.mcmeta"), {"animation": {"frametime": 4, "interpolate": True}})


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    # Clean previously generated content so reruns are strictly idempotent.
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    # 1. Horizon registry declarations (only under sgearmetalworks namespace!)
    write_json(
        MOD_DIR / "data" / NS / "horizon" / "block" / "uru_metal_block.json",
        {
            "template": "minecraft:netherite_block",
            "item": True,
            "properties": {
                "hardness": 50.0,
                "explosion_resistance": 1200.0,
                "sounds": "minecraft:netherite_block",
                "requires_tool": True,
                "occludes": True,
            },
        },
    )

    for item_id in ["uru_metal_ingot", "uru_metal_nugget"] + [c[0] for c in CASTS]:
        write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json",
            {"template": "minecraft:iron_ingot"},
        )

    for f_path, _f_name, f_color, _f_kind in MOLTEN_FLUIDS:
        write_json(
            MOD_DIR / "data" / NS / "horizon" / "fluid" / f"{f_path}.json",
            {
                "sprite": f"{NS}:block/molten_metal_still",
                "tint": f_color,
                "light_level": 15,
                "world": {
                    "tick_delay": 30,
                    "drop_off": 2,
                    "slope_find_distance": 4,
                    "source_conversion": False,
                    "bucket": True,
                },
            },
        )

    tab_items = [
        f"{NS}:uru_metal_block",
        f"{NS}:uru_metal_ingot",
        f"{NS}:uru_metal_nugget",
    ] + [f"{NS}:{c[0]}" for c in CASTS] + [f"{NS}:{f[0]}_bucket" for f in MOLTEN_FLUIDS]

    write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "sgearmetalworks.json",
        {
            "title": "itemGroup.sgearmetalworks.sgearmetalworks",
            "icon": f"{NS}:uru_metal_ingot",
            "items": tab_items,
        },
    )

    # 2. Loot table for uru_metal_block (MC 26.4.1 schema)
    write_json(
        MOD_DIR / "data" / NS / "loot_table" / "blocks" / "uru_metal_block.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:uru_metal_block"}],
                    "rolls": 1,
                }
            ],
            "random_sequence": f"{NS}:blocks/uru_metal_block",
        },
    )

    # 3. Clean-room Horizon 26.4.1 crafting recipes for Uru Metal conversions
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "uru_metal_block_from_ingot.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:uru_metal_ingot"] * 9,
            "result": {"count": 1, "id": f"{NS}:uru_metal_block"},
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "uru_metal_ingot_from_block.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:uru_metal_block"],
            "result": {"count": 9, "id": f"{NS}:uru_metal_ingot"},
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "uru_metal_ingot_from_nugget.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:uru_metal_nugget"] * 9,
            "result": {"count": 1, "id": f"{NS}:uru_metal_ingot"},
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "uru_metal_nugget_from_ingot.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [f"{NS}:uru_metal_ingot"],
            "result": {"count": 9, "id": f"{NS}:uru_metal_nugget"},
        },
    )

    # 4. Tags (sgearmetalworks, c, minecraft ONLY — zero foreign mod namespaces!)
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "casts.json",
        {"values": [f"{NS}:{c[0]}" for c in CASTS]},
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "damage_type" / "uru_metal_negate_damage.json",
        {"values": ["minecraft:sting"]},
    )
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"values": [f"{NS}:uru_metal_block"]},
    )
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "needs_diamond_tool.json",
        {"values": [f"{NS}:uru_metal_block"]},
    )
    write_json(MOD_DIR / "data" / "c" / "tags" / "item" / "casts.json", {"values": [f"#{NS}:casts"]})
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "blueprint_override.json",
        {"values": [{"id": bid, "required": False} for bid in BLUEPRINT_OVERRIDES]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "block" / "storage_blocks.json",
        {"values": ["#c:storage_blocks/uru_metal"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "block" / "storage_blocks" / "uru_metal.json",
        {"values": [f"{NS}:uru_metal_block"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "storage_blocks.json",
        {"values": ["#c:storage_blocks/uru_metal"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "storage_blocks" / "uru_metal.json",
        {"values": [f"{NS}:uru_metal_block"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "ingots.json",
        {"values": ["#c:ingots/uru_metal"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "ingots" / "uru_metal.json",
        {"values": [f"{NS}:uru_metal_ingot"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "nuggets.json",
        {"values": ["#c:nuggets/uru_metal"]},
    )
    write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "nuggets" / "uru_metal.json",
        {"values": [f"{NS}:uru_metal_nugget"]},
    )
    for f_path, _f_name, _f_color, _f_kind in MOLTEN_FLUIDS:
        write_json(
            MOD_DIR / "data" / "c" / "tags" / "fluid" / f"{f_path}.json",
            {"values": [f"{NS}:{f_path}"]},
        )

    # 5. Minimal clean-room layer assets under mod/assets/sgearmetalworks/.
    #    Do NOT shadow authentic upstream blockstates/models/textures for uru_metal_block,
    #    uru_metal_ingot, uru_metal_nugget, or the 34 casts — [[jar]] serves those directly
    #    (including the 139-frame animated uru_metal_block.png and silentgear/*_cast.png).
    gen_molten_sprites(
        MOD_DIR / "assets" / NS / "textures" / "block" / "molten_metal_still.png",
        MOD_DIR / "assets" / NS / "textures" / "block" / "molten_metal_flow.png",
    )

    # Override the 28 molten block models so none reference missing productivemetalworks textures.
    for f_path, _f_name, _f_color, _f_kind in MOLTEN_FLUIDS:
        write_json(
            MOD_DIR / "assets" / NS / "models" / "block" / f"{f_path}.json",
            {
                "parent": "minecraft:block/cube_all",
                "textures": {"all": f"{NS}:block/molten_metal_still"},
            },
        )

    # MC 26.4.1 item definitions for uru_metal_block, ingot, nugget, and 34 casts
    # (pointing at the upstream jar's models/item/*.json).
    for item_id in ["uru_metal_block", "uru_metal_ingot", "uru_metal_nugget"] + [c[0] for c in CASTS]:
        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{item_id}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{item_id}"}},
        )

    # Horizon 26.4.1 fluid container definitions for all 28 molten buckets
    for f_path, _f_name, _f_color, _f_kind in MOLTEN_FLUIDS:
        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{f_path}_bucket.json",
            {
                "model": {
                    "type": "neoforge:fluid_container",
                    "fluid": f"{NS}:{f_path}",
                    "textures": {
                        "base": "minecraft:item/bucket",
                        "fluid": "neoforge:item/mask/bucket_fluid",
                        "cover": "neoforge:item/mask/bucket_fluid_cover",
                    },
                }
            },
        )

    # Clean-room English localization (supplements jar en_us.json with creative tab title & groups).
    lang: dict[str, str] = {
        f"itemGroup.{NS}.{NS}": "Silent Gear Metalworks",
        f"block.{NS}.uru_metal_block": "Uru Metal Block",
        f"item.{NS}.uru_metal_ingot": "Uru Metal Ingot",
        f"item.{NS}.uru_metal_nugget": "Uru Metal Nugget",
        f"tooltip.{NS}.blueprint": "Metal and gem Silent Gear parts must be cast in a Productive Metalworks foundry",
        f"jei.{NS}.sg_casting": "Silent Gear Casting",
        f"material.{NS}.meat": "Meat",
        f"material.{NS}.uru_metal": "Uru Metal",
        "material.group.silentgear.casting": "Casting",
        "material.group.silentgear.crude": "Crude",
        "material.group.silentgear.infusing": "Infusing",
        "trait.silentgear.sting_resist": "Sting Resist",
        "trait.silentgear.sting_resist.desc": "Reduces bee sting damage and grants fire immunity on armor",
    }
    for cast_id, cast_name in CASTS:
        lang[f"item.{NS}.{cast_id}"] = cast_name
    for f_path, f_name, _f_color, _f_kind in MOLTEN_FLUIDS:
        lang[f"block.{NS}.{f_path}"] = f_name
        lang[f"fluid_type.{NS}.{f_path}"] = f_name
        lang[f"item.{NS}.{f_path}_bucket"] = f"Bucket of {f_name}"
    write_json(MOD_DIR / "assets" / NS / "lang" / "en_us.json", lang)

    print(
        f"[CLEAN-ROOM] Generated 1 block, {len(MOLTEN_FLUIDS)} fluids/buckets, "
        f"{len(CASTS)} casts, 2 uru items, 4 crafting recipes, 1 MC 26.4.1 loot table, "
        f"tags ({NS}/c/minecraft incl. needs_diamond_tool), 65 items/*.json, 28 molten block models, "
        f"and animated molten sprites (authentic ARR textures served via [[jar]])."
    )


if __name__ == "__main__":
    main()
