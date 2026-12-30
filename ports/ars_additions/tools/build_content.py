#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Ars Additions from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPLv3)
Also emits Horizon 26.4.1 declarations:
- data/ars_additions/horizon/block/<id>.json (using real block IDs for `sounds`)
- data/ars_additions/horizon/item/<id>.json
- data/ars_additions/horizon/creative_tab/ars_additions.json
- assets/ars_additions/items/<id>.json (item model definitions for every block & item)

Intentionally skips compat/shared namespaces (`curios`, `carryon`, `neoforge`, `ars_nouveau`)
so this mod never collides with other ports.
"""
import json
import re
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ars_additions-1.21.1-21.3.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "ars_additions"

# Functional + decorative blocks from AddonBlockNames.
# Note: Horizon requires `sounds` to be a real block ID (e.g. "minecraft:stone",
# "minecraft:iron_block", "minecraft:oak_planks", "minecraft:white_wool"),
# NOT sound-group names ("minecraft:iron_block", "minecraft:oak_planks", "minecraft:white_wool").
BLOCKS: dict[str, dict] = {
    # Functional blocks (4)
    "ender_source_jar": {
        "template": "minecraft:glass",
        "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:glass", "requires_tool": False, "occludes": False, "light": 4},
        "state_properties": {"fill": {"type": "enum", "values": [str(i) for i in range(12)]}},
    },
    "warp_nexus": {
        "template": "minecraft:stone",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False},
    },
    "enchanting_wixie_cauldron": {
        "template": "minecraft:cauldron",
        "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True, "occludes": False},
    },
    "source_spawner": {
        "template": "minecraft:spawner",
        "properties": {"hardness": 5.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True, "occludes": False},
    },
    # Cracked decorative sourcestones (6)
    "cracked_sourcestone": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    "cracked_polished_sourcestone": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    "cracked_sourcestone_large_bricks": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    "cracked_polished_sourcestone_large_bricks": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    "cracked_sourcestone_small_bricks": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    "cracked_polished_sourcestone_small_bricks": {"template": "minecraft:stone_bricks", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True}},
    # Chains (4)
    "archwood_chain": {"template": "minecraft:iron_chain", "properties": {"hardness": 2.0, "explosion_resistance": 3.0, "sounds": "minecraft:oak_planks", "occludes": False}},
    "sourcestone_chain": {"template": "minecraft:iron_chain", "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "occludes": False}},
    "polished_sourcestone_chain": {"template": "minecraft:iron_chain", "properties": {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "occludes": False}},
    "golden_chain": {"template": "minecraft:iron_chain", "properties": {"hardness": 5.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "occludes": False}},
    # Magelight lanterns (6)
    "magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:iron_block", "light": 15, "occludes": False}},
    "golden_magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:iron_block", "light": 15, "occludes": False}},
    "sourcestone_magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:stone", "light": 15, "occludes": False}},
    "polished_sourcestone_magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:stone", "light": 15, "occludes": False}},
    "archwood_magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:oak_planks", "light": 15, "occludes": False}},
    "soul_magelight_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:iron_block", "light": 15, "occludes": False}},
    # Standard lanterns (4)
    "golden_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:iron_block", "light": 15, "occludes": False}},
    "sourcestone_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:stone", "light": 15, "occludes": False}},
    "polished_sourcestone_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:stone", "light": 15, "occludes": False}},
    "archwood_lantern": {"template": "minecraft:lantern", "properties": {"hardness": 3.5, "explosion_resistance": 3.5, "sounds": "minecraft:oak_planks", "light": 15, "occludes": False}},
    # Walls (4)
    "sourcestone_wall": {"template": "minecraft:stone_brick_wall", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    "polished_sourcestone_wall": {"template": "minecraft:stone_brick_wall", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    "cracked_sourcestone_wall": {"template": "minecraft:stone_brick_wall", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    "cracked_polished_sourcestone_wall": {"template": "minecraft:stone_brick_wall", "properties": {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    # Buttons (2)
    "sourcestone_button": {"template": "minecraft:stone_button", "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:stone", "occludes": False}},
    "polished_sourcestone_button": {"template": "minecraft:stone_button", "properties": {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:stone", "occludes": False}},
    # Doors (2)
    "sourcestone_door": {"template": "minecraft:iron_door", "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    "polished_sourcestone_door": {"template": "minecraft:iron_door", "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    # Trapdoors (2)
    "sourcestone_trapdoor": {"template": "minecraft:iron_trapdoor", "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    "polished_sourcestone_trapdoor": {"template": "minecraft:iron_trapdoor", "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False}},
    # Carpet (1)
    "magebloom_carpet": {"template": "minecraft:purple_carpet", "properties": {"hardness": 0.1, "explosion_resistance": 0.1, "sounds": "minecraft:white_wool", "occludes": False}},
}

# Standalone items and exact durability (max_damage) from CharmRegistry$CharmType.
ITEMS: dict[str, dict] = {
    "warp_index": {"template": "minecraft:book", "max_stack_size": 1},
    "stabilized_warp_index": {"template": "minecraft:book", "max_stack_size": 1, "rarity": "uncommon"},
    "codex_entry": {"template": "minecraft:paper", "rarity": "uncommon"},
    "lost_codex_entry": {"template": "minecraft:paper", "rarity": "rare"},
    "ancient_codex_entry": {"template": "minecraft:paper", "rarity": "epic"},
    "unstable_reliquary": {"template": "minecraft:paper", "max_stack_size": 1, "components": {"minecraft:max_damage": 1000}},
    "exploration_warp_scroll": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "uncommon"},
    "nexus_warp_scroll": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "xp_jar": {"template": "minecraft:glass_bottle", "max_stack_size": 1},
    "handy_haversack": {"template": "minecraft:bundle", "max_stack_size": 1},
    "advanced_dominion_wand": {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "uncommon"},
    "wayfinder": {"template": "minecraft:compass", "max_stack_size": 1},
    "imbued_spell_parchment": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "uncommon"},
    "memory_crystal": {"template": "minecraft:amethyst_shard", "max_stack_size": 1, "rarity": "uncommon"},
    "thread_reach": {"template": "minecraft:string", "max_stack_size": 1},
    "glyph_mark": {"template": "minecraft:paper"},
    "glyph_recall": {"template": "minecraft:paper"},
    "glyph_retaliate": {"template": "minecraft:paper"},
    "ritual_chunk_loading": {"template": "minecraft:paper"},
    "ritual_locate_structure": {"template": "minecraft:paper"},
    # 12 charms matching exact upstream max_charges
    "fire_resistance_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 1000}},
    "undying_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "rarity": "rare", "components": {"minecraft:max_damage": 1}},
    "dispel_protection_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 3}},
    "fall_prevention_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 20}},
    "water_breathing_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 1000}},
    "ender_mask_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 100}},
    "void_protection_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "rarity": "rare", "components": {"minecraft:max_damage": 1}},
    "sonic_boom_protection_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "rarity": "rare", "components": {"minecraft:max_damage": 3}},
    "wither_protection_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 10}},
    "golden_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 1000}},
    "night_vision_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 20}},
    "powdered_snow_walk_charm": {"template": "minecraft:totem_of_undying", "max_stack_size": 1, "components": {"minecraft:max_damage": 1000}},
}


def clean_generated():
    for sub in ("assets", "data"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)
        p.mkdir(parents=True, exist_ok=True)


def write_horizon_declarations():
    # Blocks
    for bid, spec in BLOCKS.items():
        decl = {"template": spec["template"], "item": True, "properties": spec["properties"]}
        if "state_properties" in spec:
            decl["state_properties"] = spec["state_properties"]
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", decl)
        # Ensure 26.4.1 item model definition exists for the block item
        item_model = f"{NS}:item/{bid}"
        cc.write_item_definition(MOD_DIR, NS, bid, item_model)

    # Items
    for iid, spec in ITEMS.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json", spec)
        cc.write_item_definition(MOD_DIR, NS, iid, f"{NS}:item/{iid}")

    # Creative tab
    tab = {
        "title": "itemGroup.ars_additions.general",
        "icon": f"{NS}:ender_source_jar",
        "items": [f"{NS}:{k}" for k in list(BLOCKS.keys()) + list(ITEMS.keys())],
    }
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json", tab)


def _convert_warp_nexus_geo() -> dict:
    """Convert Bedrock `warp_nexus.geo.json` (64x64) into a static Java block model."""
    geo_path = MOD_DIR / "assets" / NS / "geo" / "warp_nexus.geo.json"
    geom = json.loads(geo_path.read_text(encoding="utf-8"))["minecraft:geometry"][0]
    tw = geom["description"].get("texture_width", 64)
    th = geom["description"].get("texture_height", 64)
    su = 16.0 / tw
    sv = 16.0 / th
    elements = []
    for bone in geom.get("bones", []):
        is_crystal = bone.get("name") == "cube"
        for cube in bone.get("cubes", []):
            ox, oy, oz = cube["origin"]
            sx, sy, sz = cube["size"]
            # Shift Bedrock X/Z [-8..8] into Java [0..16], Y stays [0..32]
            fr = [round(ox + 8.0, 3), round(oy, 3), round(oz + 8.0, 3)]
            to = [round(ox + sx + 8.0, 3), round(oy + sy, 3), round(oz + sz + 8.0, 3)]
            # Clamp to Java block model bounds [-16, 32]
            fr = [max(-16.0, min(32.0, v)) for v in fr]
            to = [max(-16.0, min(32.0, v)) for v in to]
            faces = {}
            for face_name, fdata in cube.get("uv", {}).items():
                u, v = fdata["uv"]
                du, dv = fdata["uv_size"]
                u0, u1 = u * su, (u + du) * su
                v0, v1 = v * sv, (v + dv) * sv
                # Java UV must stay in [0, 16]; preserve flip when uv_size is negative
                faces[face_name] = {
                    "uv": [round(max(0.0, min(16.0, x)), 4) for x in (u0, v0, u1, v1)],
                    "texture": "#0",
                }
            elem = {"from": fr, "to": to, "faces": faces}
            if is_crystal:
                elem["rotation"] = {"origin": [8.0, 16.0, 8.0], "axis": "y", "angle": 45}
            elements.append(elem)
    return {
        "texture_size": [tw, th],
        "render_type": "minecraft:cutout",
        "textures": {
            "0": f"{NS}:block/warp_nexus",
            "particle": f"{NS}:block/warp_nexus",
        },
        "elements": elements,
        "display": {
            "gui": {"rotation": [25, 45, 0], "translation": [0, -3.5, 0], "scale": [0.42, 0.42, 0.42]},
            "ground": {"translation": [0, 1, 0], "scale": [0.25, 0.25, 0.25]},
            "fixed": {"translation": [0, -4, 0], "scale": [0.45, 0.45, 0.45]},
            "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 1.5, 0], "scale": [0.3, 0.3, 0.3]},
            "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, -1, 0], "scale": [0.32, 0.32, 0.32]},
        },
    }


def fix_warp_nexus_assets():
    # `warp_nexus` uses a GeckoLib renderer upstream so convert its geo into a static block model
    # and replace `builtin/entity` on the item model so both block & inventory item render cleanly.
    geo_path = MOD_DIR / "assets" / NS / "geo" / "warp_nexus.geo.json"
    block_model_path = MOD_DIR / "assets" / NS / "models" / "block" / "warp_nexus.json"
    if geo_path.exists():
        cc.write_json(block_model_path, _convert_warp_nexus_geo())
        target_model = f"{NS}:block/warp_nexus"
    else:
        target_model = f"{NS}:block/cracked_polished_sourcestone"
    bs_path = MOD_DIR / "assets" / NS / "blockstates" / "warp_nexus.json"
    cc.write_json(bs_path, {"variants": {"": {"model": target_model}}})
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "warp_nexus.json",
        {"parent": target_model},
    )
    cc.write_item_definition(MOD_DIR, NS, "warp_nexus", f"{NS}:item/warp_nexus")


def fix_chain_models():
    """MC 26.4.1 renamed `minecraft:block/chain` -> `minecraft:block/template_chain` using `#texture`."""
    bdir = MOD_DIR / "assets" / NS / "models" / "block"
    for name in ("archwood_chain", "golden_chain", "polished_sourcestone_chain", "sourcestone_chain"):
        p = bdir / f"{name}.json"
        cc.write_json(
            p,
            {
                "parent": "minecraft:block/template_chain",
                "render_type": "minecraft:cutout",
                "textures": {"texture": f"{NS}:block/{name}"},
            },
        )


def fix_source_jar_models():
    """Remove unused `parent: block/cube_all` from explicit-element source_jar models."""
    jar_dir = MOD_DIR / "assets" / NS / "models" / "block" / "source_jar"
    if not jar_dir.exists():
        return
    for mf in sorted(jar_dir.glob("*.json")):
        d = json.loads(mf.read_text(encoding="utf-8"))
        if d.get("parent") == "block/cube_all" and "elements" in d:
            d.pop("parent", None)
            cc.write_json(mf, d)


def fix_override_item_defs():
    """MC 26.4.1 ignores legacy `overrides` in models/item/*.json; point items/*.json to real models."""
    base = MOD_DIR / "assets" / NS
    overrides = {
        "handy_haversack": f"{NS}:item/handy_haversack_open",
        "wayfinder": f"{NS}:item/wayfinder/wayfinder_blank",
    }
    for iid, target in overrides.items():
        cc.write_json(base / "models" / "item" / f"{iid}.json", {"parent": target})
        cc.write_item_definition(MOD_DIR, NS, iid, target)


def write_block_atlas():
    """List every Ars Additions block and item texture in `assets/minecraft/atlases/blocks.json`."""
    tex_root = MOD_DIR / "assets" / NS / "textures"
    resources = []
    for sub in ("block", "item"):
        d = tex_root / sub
        if not d.exists():
            continue
        for png in sorted(d.rglob("*.png")):
            rel = png.relative_to(tex_root).with_suffix("").as_posix()
            resources.append(f"{NS}:{rel}")
    atlas = {"sources": [{"type": "single", "resource": r} for r in resources]}
    cc.write_json(MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json", atlas)


def _png(path: Path, pixels):
    """Write a 16x16 RGBA PNG from a list of rows of (r,g,b,a)."""
    import struct, zlib
    raw = b"".join(b"\x00" + bytes(c for px in row for c in px) for row in pixels)
    def chunk(t, d):
        c = struct.pack(">I", len(d)) + t + d
        return c + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)
    data = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", len(pixels[0]), len(pixels), 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def _noise(x, y, seed):
    h = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return (h ^ (h >> 16)) & 0xFF


def _stone(base, seed, bricks=None, spread=14):
    rows = []
    for y in range(16):
        row = []
        for x in range(16):
            d = (_noise(x, y, seed) % (spread * 2 + 1)) - spread
            r, g, b = (max(0, min(255, c + d)) for c in base)
            if bricks == "large" and (y % 8 == 0 or x % 8 == (0 if (y // 8) % 2 == 0 else 4)):
                r, g, b = (int(c * 0.72) for c in (r, g, b))
            if bricks == "small" and (y % 4 == 0 or x % 8 == (0 if (y // 4) % 2 == 0 else 4)):
                r, g, b = (int(c * 0.72) for c in (r, g, b))
            row.append((r, g, b, 255))
        rows.append(row)
    return rows


def write_clean_room_textures():
    """Clean-room procedural 16x16 textures for refs upstream took from ars_nouveau.

    Ars Additions models reference ars_nouveau sourcestone / mana textures. We never ship or
    reference a foreign namespace, so synthesize original look-alikes under ars_additions.
    """
    tex = MOD_DIR / "assets" / NS / "textures" / "block"
    _png(tex / "sourcestone.png", _stone((176, 96, 84), 1))
    _png(tex / "sourcestone_large_bricks.png", _stone((170, 92, 80), 2, "large"))
    _png(tex / "smooth_sourcestone.png", _stone((196, 118, 102), 3, None, 6))
    _png(tex / "smooth_sourcestone_large_bricks.png", _stone((190, 112, 98), 4, "large", 6))
    # Source fluid (blue-violet swirl)
    rows = []
    for y in range(16):
        rows.append([(int(90 + (_noise(x, y, 5) % 40)), int(60 + (_noise(x, y, 6) % 30)),
                      int(200 + (_noise(x, y, 7) % 55)), 255) for x in range(16)])
    _png(tex / "mana_still.png", rows)
    # Enchanting wixie cauldron: iron-dark with violet glow top
    _png(tex / "enchanting_wixie_cauldron.png", _stone((64, 58, 78), 8, "small", 10))


def fix_foreign_refs():
    """Rewrite every foreign ars_nouveau model/texture ref to a local ars_additions asset."""
    base = MOD_DIR / "assets" / NS
    for f in list((base / "models").rglob("*.json")) + list((base / "blockstates").rglob("*.json")):
        t = f.read_text()
        if "ars_nouveau:" not in t:
            continue
        t = t.replace("ars_nouveau:block/", f"{NS}:block/").replace("ars_nouveau:item/", f"{NS}:item/")
        f.write_text(t)
    cc.write_json(base / "models" / "block" / "enchanting_wixie_cauldron.json",
                  {"parent": "minecraft:block/cube_all",
                   "textures": {"all": f"{NS}:block/enchanting_wixie_cauldron"}})
    cc.write_json(base / "models" / "item" / "enchanting_wixie_cauldron.json",
                  {"parent": f"{NS}:block/enchanting_wixie_cauldron"})
    cc.write_json(base / "blockstates" / "enchanting_wixie_cauldron.json",
                  {"variants": {"": {"model": f"{NS}:block/enchanting_wixie_cauldron"}}})


def bundle_notice():
    """PERMISSIVE_EXTRACT: ship NOTICE + upstream license inside the .hmod (mod/ root)."""
    shutil.copyfile(PORT_DIR / "NOTICE", MOD_DIR / "NOTICE")
    for up in PORT_DIR.glob("UPSTREAM-*"):
        shutil.copyfile(up, MOD_DIR / up.name)


def patch_lang():
    """Add lang keys the Horizon declarations need (creative tab title, glyph items)."""
    f = MOD_DIR / "assets" / NS / "lang" / "en_us.json"
    lang = json.loads(f.read_text())
    lang.setdefault("itemGroup.ars_additions.general", lang.get("itemGroup.ars_additions", "Ars Additions"))
    for g, n in (("glyph_mark", "Glyph of Mark"), ("glyph_recall", "Glyph of Recall"), ("glyph_retaliate", "Glyph of Retaliate")):
        lang.setdefault(f"item.{NS}.{g}", n)
    for k in ITEMS:
        lang.setdefault(f"item.{NS}.{k}", k.replace("_", " ").title())
    cc.write_json(f, lang)


# ---------------------------------------------------------------------------
# MC 1.21.1 -> 26.4.1 data normalization + cross-mod gating (`optional_data.rs`)
# ---------------------------------------------------------------------------
OWN_NS = {"minecraft", NS}
# Upstream ids that are meaningless without ars_nouveau (we never declare that namespace).
GATE_FOLDERS = ("recipe", "advancement", "loot_table")


def loot_condition_26(condition):
    kind = condition.get("condition") or condition.get("type")
    if kind == "minecraft:match_tool":
        pred = condition.get("predicate", {})
        if pred.get("items") in ("minecraft:shears", ["minecraft:shears"]):
            return "minecraft:tool/can_shear"
        if "minecraft:silk_touch" in json.dumps(pred):
            return "minecraft:tool/can_silk_touch"
    if kind in ("minecraft:block_state_property", "block_state_property", "minecraft:match_block"):
        block = condition.get("blocks") or condition.get("block")
        state = condition.get("state") or condition.get("properties") or {}
        return {"type": "minecraft:match_block", "blocks": block, "state": state}
    out = {"type": kind}
    for k, v in condition.items():
        if k == "term":
            out[k] = loot_condition_26(v)
        elif k == "terms":
            out[k] = [loot_condition_26(c) for c in v]
        elif k not in ("condition", "type"):
            out[k] = loot_26(v)
    return out


UNSUPPORTED_LOOT_MODIFIERS = {"minecraft:copy_name", "minecraft:copy_custom_data"}


def loot_26(node):
    """1.21.1 loot JSON -> 26.4.1 (singular `condition`, int rolls/count, `modifier`, no bonus_rolls)."""
    if isinstance(node, list):
        return [loot_26(n) for n in node]
    if not isinstance(node, dict):
        return node
    out = {}
    for key, value in node.items():
        if key == "conditions":
            if not value:
                continue
            conds = [loot_condition_26(c) for c in value]
            out["condition"] = conds[0] if len(conds) == 1 else {"type": "minecraft:all_of", "terms": conds}
        elif key == "functions":
            if not value:
                continue
            mods = [
                loot_26({("type" if k == "function" else k): v for k, v in f.items()})
                for f in value
                if (f.get("function") or f.get("type")) not in UNSUPPORTED_LOOT_MODIFIERS
            ]
            if mods:
                out["modifier"] = mods
        elif key in ("rolls", "count") and isinstance(value, float) and value.is_integer():
            out[key] = int(value)
        elif key == "bonus_rolls" and not value:
            continue
        elif key in ("neoforge:conditions", "forge:conditions"):
            continue
        else:
            out[key] = loot_26(value)
    return out


def flat_ing(ing):
    if isinstance(ing, list):
        return [flat_ing(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and len(ing) == 1:
            return ing["item"]
        if "tag" in ing and len(ing) == 1:
            return ing["tag"] if ing["tag"].startswith("#") else "#" + ing["tag"]
    return ing


def flatten_recipe_26(obj):
    if not obj.get("type", "").startswith("minecraft:"):
        return obj
    out = dict(obj)
    if isinstance(out.get("key"), dict):
        out["key"] = {k: flat_ing(v) for k, v in out["key"].items()}
    for k in ("ingredients",):
        if isinstance(out.get(k), list):
            out[k] = [flat_ing(x) for x in out[k]]
    if "ingredient" in out:
        out["ingredient"] = flat_ing(out["ingredient"])
    return out


def convert_advancement_26(obj):
    out = dict(obj)
    crit = {}
    for k, v in (out.get("criteria") or {}).items():
        if isinstance(v, dict) and v.get("trigger") == "minecraft:recipe_unlocked":
            nv = dict(v)
            cond = dict(nv.get("conditions") or {})
            if "recipe" in cond:
                cond["recipes"] = cond.pop("recipe")
            nv["conditions"] = cond
            crit[k] = nv
        else:
            crit[k] = v
    out["criteria"] = crit
    return out


def foreign_namespaces(text):
    """Namespaces (other than minecraft / ars_additions) referenced as resource ids in JSON text."""
    found = set()
    for m in re.finditer(r'"#?([a-z0-9_.\-]+):[a-z0-9_./\-]*"', text):
        if m.group(1) not in OWN_NS:
            found.add(m.group(1))
    return found


def tag_required_false(obj):
    """Foreign tag entries must be `required: false` so absent mods never break tag loading."""
    vals = []
    for v in obj.get("values", []):
        entry = v if isinstance(v, dict) else {"id": v}
        ident = entry["id"]
        if ident.lstrip("#").split(":")[0] not in OWN_NS:
            entry = {"id": ident, "required": False}
        vals.append(entry if isinstance(v, dict) or entry.get("required") is False else v)
    out = dict(obj)
    out["values"] = vals
    return out


def rust_raw_str(text):
    hashes = 1
    while '"' + "#" * hashes in text:
        hashes += 1
    fence = "#" * hashes
    return f'r{fence}"{text}"{fence}'


def write_optional_data_rs(entries):
    lines = [
        "//! Cross-mod recipes, advancements and loot tables gated on optional mod dependencies.",
        "//!",
        "//! Generated by `tools/build_content.py`. Inline string literals keep the `.hmod`",
        "//! self-contained with zero external file embeds and zero foreign `ars_nouveau:*` ids",
        "//! in the active `data/`.",
        "",
        "/// One gated datapack file contributed via `Hooks::data_pack_files`.",
        "pub struct OptionalDataEntry {",
        "    /// Horizon overlay key (`<kind>/<namespace>:<path>`, without `.json`).",
        "    pub path: &'static str,",
        "    /// Every mod id in this list must be loaded for the entry to be contributed.",
        "    pub required_mods: &'static [&'static str],",
        "    /// Normalized MC 26.4.1 JSON payload.",
        "    pub json: &'static str,",
        "}",
        "",
        "/// All gated Ars Additions entries.",
        "pub const ENTRIES: &[OptionalDataEntry] = &[",
    ]
    for key, mods, payload in entries:
        lines += ["    OptionalDataEntry {", f'        path: "{key}",',
                  "        required_mods: &[" + ", ".join(f'"{m}"' for m in mods) + "],",
                  f"        json: {rust_raw_str(payload)},", "    },"]
    lines += [
        "];", "",
        "/// `(overlay_key, json_bytes)` for every entry whose `required_mods` are all loaded.",
        "pub fn entries_for_mods(loaded_mod_ids: &[&str]) -> Vec<(String, Vec<u8>)> {",
        "    ENTRIES",
        "        .iter()",
        "        .filter(|e| e.required_mods.iter().all(|m| loaded_mod_ids.contains(m)))",
        "        .map(|e| (e.path.to_string(), e.json.as_bytes().to_vec()))",
        "        .collect()",
        "}", "",
    ]
    (MOD_DIR / "src" / "optional_data.rs").write_text("\n".join(lines), encoding="utf-8")


def normalize_data():
    """Convert to 26.4.1 schemas; move every cross-mod (ars_nouveau/c:) file into optional_data.rs."""
    data = MOD_DIR / "data" / NS
    entries = []
    stats = {"gated": 0, "active_recipes": 0, "dropped_triggers": 0, "loot": 0, "tags": 0}
    gated_recipes = {}
    # 1. recipes
    for f in sorted((data / "recipe").rglob("*.json")):
        rel = f.relative_to(data / "recipe").with_suffix("").as_posix()
        obj = flatten_recipe_26(json.loads(f.read_text()))
        text = json.dumps(obj, separators=(",", ":"), ensure_ascii=False)
        foreign = foreign_namespaces(text)
        f.unlink()
        if foreign:
            mods = sorted(m for m in foreign if m != "c") or ["ars_nouveau"]
            gated_recipes[f"{NS}:{rel}"] = mods
            entries.append((f"recipe/{NS}:{rel}", mods, text))
            stats["gated"] += 1
        else:
            cc.write_json(f, obj)
            stats["active_recipes"] += 1
    # 2. advancements
    for f in sorted((data / "advancement").rglob("*.json")):
        rel = f.relative_to(data / "advancement").with_suffix("").as_posix()
        obj = convert_advancement_26(json.loads(f.read_text()))
        f.unlink()
        if any(str(c.get("trigger", "")).startswith(NS + ":") for c in obj.get("criteria", {}).values()):
            stats["dropped_triggers"] += 1  # custom NeoForge triggers cannot be registered in Horizon
            continue
        text = json.dumps(obj, separators=(",", ":"), ensure_ascii=False)
        foreign = foreign_namespaces(text)
        for rid, rm in gated_recipes.items():
            if f'"{rid}"' in text:
                foreign |= set(rm)
        if foreign:
            entries.append((f"advancement/{NS}:{rel}", sorted(m for m in foreign if m != "c") or ["ars_nouveau"], text))
            stats["gated"] += 1
        else:
            cc.write_json(f, obj)
    # 3. loot tables (26.4.1 schema). Wixie cauldron drops itself (upstream dropped ars_nouveau's apparatus).
    # warp_nexus uses single-block minecraft:stone template, so drop its `half: lower` condition.
    for f in sorted((data / "loot_table").rglob("*.json")):
        rel = f.relative_to(data / "loot_table").with_suffix("").as_posix()
        raw = f.read_text().replace("ars_nouveau:enchanting_apparatus", f"{NS}:enchanting_wixie_cauldron")
        obj = loot_26(json.loads(raw))
        if rel == "blocks/warp_nexus":
            for pool in obj.get("pools", []):
                pool["condition"] = {"type": "minecraft:survives_explosion"}
                for entry in pool.get("entries", []):
                    entry.pop("condition", None)
        text = json.dumps(obj, separators=(",", ":"), ensure_ascii=False)
        foreign = foreign_namespaces(text)
        if foreign:
            f.unlink()
            entries.append((f"loot_table/{NS}:{rel}", sorted(foreign - {"c"}), text))
            stats["gated"] += 1
        else:
            cc.write_json(f, obj)
            stats["loot"] += 1
    # 4. tags: foreign ids become required:false entries (plus omitted worldgen structure ids)
    omitted_structures = {
        f"{NS}:arcane_library",
        f"{NS}:nexus_tower",
        f"{NS}:ruined_portal",
        f"{NS}:ruined_portal_large",
    }
    for f in sorted((data / "tags").rglob("*.json")):
        obj = json.loads(f.read_text())
        if "values" in obj:
            obj = tag_required_false(obj)
            new_vals = []
            for v in obj["values"]:
                ident = v["id"] if isinstance(v, dict) else v
                if ident in omitted_structures:
                    new_vals.append({"id": ident, "required": False})
                else:
                    new_vals.append(v)
            obj["values"] = new_vals
            cc.write_json(f, obj)
            stats["tags"] += 1
    entries.sort(key=lambda e: e[0])
    write_optional_data_rs(entries)
    # 5. drop worldgen/ and structure/ from active data/ (they contain ars_nouveau blocks/mobs
    # and Horizon's data_pack_files overlay does not support worldgen keys).
    for wg_dir in (data / "worldgen", data / "structure"):
        if wg_dir.exists():
            shutil.rmtree(wg_dir)
    # active data must be foreign-free apart from required:false tag entries
    leaks = []
    for f in sorted(data.rglob("*.json")):
        rel = f.relative_to(data).as_posix()
        if rel.startswith(("tags/", "horizon/")):
            continue
        foreign = foreign_namespaces(f.read_text())
        if foreign:
            leaks.append((rel, sorted(foreign)))
    if leaks:
        raise RuntimeError(f"Foreign namespace leaked into active data/: {leaks}")
    return stats, leaks


def write_notice_rs():
    (MOD_DIR / "src" / "notice.rs").write_text(
        "//! Upstream attribution bundled inside `.hmod`.\n\n"
        "/// Full `NOTICE` text for Ars Additions (LGPLv3, Jarva).\n"
        'pub const NOTICE: &str = include_str!("../NOTICE");\n', encoding="utf-8")


def main():
    clean_generated()

    # Extract only ars_additions namespace (no curios, carryon, neoforge, ars_nouveau collisions)
    # Note: skip advancements/worldgen/loot_modifiers that reference absent NeoForge/ars_nouveau APIs if needed,
    # while keeping recipes, loot_table, tags, enchantment, painting_variant, structure, worldgen.
    counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        [NS],
        available_namespaces={NS, "minecraft"},
        convert_loot=True,
        allowed_folders={"recipe", "loot_table", "tags", "enchantment", "painting_variant", "structure", "worldgen", "advancement"},
    )
    # Remove data/c if any was auto-extracted (not declared in horizon-mod.toml namespaces)
    c_dir = MOD_DIR / "data" / "c"
    if c_dir.exists():
        shutil.rmtree(c_dir)

    assets = cc.extract_assets(JAR_PATH, MOD_DIR, [NS])
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    write_horizon_declarations()
    fix_warp_nexus_assets()
    fix_chain_models()
    fix_source_jar_models()
    fix_override_item_defs()
    write_clean_room_textures()
    fix_foreign_refs()
    write_block_atlas()
    bundle_notice()
    patch_lang()
    write_notice_rs()
    stats, leaks = normalize_data()
    print('[normalize]', stats)
    print('[leaks in active data]', leaks)

    # Report summary
    print(f"[PERMISSIVE] data={counts} assets={assets} blocks={len(BLOCKS)} items={len(ITEMS)}")


if __name__ == "__main__":
    main()
