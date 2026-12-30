#!/usr/bin/env python3
"""Generate clean-room mod/assets and mod/data for Sophisticated Backpacks.

Asset policy: ARR_USE_JAR
ZERO upstream textures, models, sounds, or lang files are read or copied from the jar.
All pixel-art textures, block/item models, 26.4.1 item definitions, block declarations,
loot tables, tags, recipes, and en_us strings are generated 100% clean-room from code.
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

NS = "sophisticatedbackpacks"
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# ---------------------------------------------------------------------------
# Pure-stdlib PNG writer (16x16 RGBA)
# ---------------------------------------------------------------------------

def _chunk(ctype: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(ctype + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + ctype + data + struct.pack(">I", crc)


def write_png(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r & 255, g & 255, b & 255, a & 255))
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + _chunk(b"IHDR", ihdr) + _chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + _chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def _shade(rgb: tuple[int, int, int], factor: float) -> tuple[int, int, int, int]:
    return (
        max(0, min(255, int(rgb[0] * factor))),
        max(0, min(255, int(rgb[1] * factor))),
        max(0, min(255, int(rgb[2] * factor))),
        255,
    )


def make_backpack_front_png(path: Path, body: tuple[int, int, int], strap: tuple[int, int, int], trim: tuple[int, int, int]) -> None:
    px: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px.append(_shade(body, 0.55))
            elif y == 1 or y == 14 or x == 1 or x == 14:
                px.append(_shade(body, 0.80))
            elif 2 <= x <= 4 or 11 <= x <= 13:
                # Vertical straps
                if y in (6, 7) and x in (3, 12):
                    px.append(_shade(trim, 1.15))  # metal buckle
                elif y == 5 and x in (3, 12):
                    px.append(_shade(trim, 0.85))
                else:
                    px.append(_shade(strap, 0.95 if (x in (2, 13)) else 1.05))
            elif y in (4, 5):
                # Top flap shadow / lip
                px.append(_shade(trim if y == 4 else body, 0.95 if y == 4 else 0.72))
            elif 9 <= y <= 13 and 5 <= x <= 10:
                # Front pouch
                if y == 9 or y == 13 or x == 5 or x == 10:
                    px.append(_shade(body, 0.68))
                elif y == 10 and x in (7, 8):
                    px.append(_shade(trim, 1.1))  # pouch clasp
                else:
                    px.append(_shade(body, 1.08))
            else:
                px.append(_shade(body, 1.02 if y < 6 else 0.96))
    write_png(path, 16, 16, px)


def make_backpack_side_png(path: Path, body: tuple[int, int, int], strap: tuple[int, int, int], trim: tuple[int, int, int]) -> None:
    px: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px.append(_shade(body, 0.55))
            elif y in (4, 5):
                px.append(_shade(trim if y == 4 else strap, 0.95))
            elif 6 <= x <= 9 and 8 <= y <= 13:
                px.append(_shade(body, 0.72 if (x in (6, 9) or y in (8, 13)) else 1.08))
            elif 1 <= y <= 3:
                px.append(_shade(body, 1.05))
            else:
                px.append(_shade(body, 0.92 if (x + y) % 4 == 0 else 0.98))
    write_png(path, 16, 16, px)


def make_backpack_top_png(path: Path, body: tuple[int, int, int], strap: tuple[int, int, int], trim: tuple[int, int, int]) -> None:
    px: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px.append(_shade(body, 0.55))
            elif 2 <= x <= 4 or 11 <= x <= 13:
                px.append(_shade(strap, 1.0))
            elif 6 <= x <= 9 and 6 <= y <= 8:
                px.append(_shade(trim, 1.12))  # top handle / trim
            else:
                px.append(_shade(body, 1.06 if 2 <= y <= 13 else 0.85))
    write_png(path, 16, 16, px)


def make_upgrade_png(path: Path, border: tuple[int, int, int], glyph: tuple[int, int, int], advanced: bool) -> None:
    bg = (52, 46, 44) if not advanced else (38, 32, 48)
    px: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px.append((0, 0, 0, 0))
            elif (x == 1 and y == 1) or (x == 14 and y == 1) or (x == 1 and y == 14) or (x == 14 and y == 14):
                px.append((0, 0, 0, 0))
            elif x in (1, 14) or y in (1, 14):
                px.append(_shade(border, 0.60))
            elif x in (2, 13) or y in (2, 13):
                px.append(_shade(border, 1.10 if (x == 2 or y == 2) else 0.82))
            elif advanced and (x in (3, 12) and y in (3, 12)):
                px.append(_shade((255, 215, 64), 1.0))  # gold corner pins for advanced
            elif 5 <= x <= 10 and 5 <= y <= 10:
                # Crisp diamond/cross emblem in center
                dx = abs(x - 7.5)
                dy = abs(y - 7.5)
                if dx + dy <= 2.6:
                    px.append(_shade(glyph, 1.15 if (y < 8) else 0.90))
                elif dx + dy <= 3.6:
                    px.append(_shade(glyph, 0.55))
                else:
                    px.append(_shade(bg, 1.05))
            else:
                px.append(_shade(bg, 0.98 if (x + y) % 2 == 0 else 1.08))
    write_png(path, 16, 16, px)


# ---------------------------------------------------------------------------
# Catalogs (exact parity with Sophisticated Backpacks 3.26.17 ModBlocks/ModItems)
# ---------------------------------------------------------------------------

BACKPACKS = [
    ("backpack", "Backpack", 0.8, (186, 108, 62), (104, 52, 26), (176, 140, 82)),
    ("copper_backpack", "Copper Backpack", 0.8, (184, 102, 68), (112, 54, 34), (218, 132, 86)),
    ("iron_backpack", "Iron Backpack", 0.8, (176, 178, 184), (92, 64, 48), (226, 230, 236)),
    ("gold_backpack", "Gold Backpack", 0.8, (220, 174, 54), (112, 64, 32), (255, 224, 96)),
    ("diamond_backpack", "Diamond Backpack", 0.8, (64, 198, 190), (48, 72, 86), (126, 244, 236)),
    ("netherite_backpack", "Netherite Backpack", 1200.0, (74, 62, 68), (42, 34, 38), (156, 98, 134)),
]

# (path, display_name, category_color, advanced)
UPGRADES = [
    ("upgrade_base", "Upgrade Base", (170, 128, 84), False),
    ("pickup_upgrade", "Pickup Upgrade", (86, 200, 120), False),
    ("advanced_pickup_upgrade", "Advanced Pickup Upgrade", (86, 200, 120), True),
    ("filter_upgrade", "Filter Upgrade", (196, 196, 104), False),
    ("advanced_filter_upgrade", "Advanced Filter Upgrade", (196, 196, 104), True),
    ("magnet_upgrade", "Magnet Upgrade", (220, 74, 74), False),
    ("advanced_magnet_upgrade", "Advanced Magnet Upgrade", (220, 74, 74), True),
    ("feeding_upgrade", "Feeding Upgrade", (228, 132, 68), False),
    ("advanced_feeding_upgrade", "Advanced Feeding Upgrade", (228, 132, 68), True),
    ("compacting_upgrade", "Compacting Upgrade", (142, 166, 186), False),
    ("advanced_compacting_upgrade", "Advanced Compacting Upgrade", (142, 166, 186), True),
    ("void_upgrade", "Void Upgrade", (128, 66, 180), False),
    ("advanced_void_upgrade", "Advanced Void Upgrade", (128, 66, 180), True),
    ("restock_upgrade", "Restock Upgrade", (72, 168, 224), False),
    ("advanced_restock_upgrade", "Advanced Restock Upgrade", (72, 168, 224), True),
    ("deposit_upgrade", "Deposit Upgrade", (64, 192, 198), False),
    ("advanced_deposit_upgrade", "Advanced Deposit Upgrade", (64, 192, 198), True),
    ("refill_upgrade", "Refill Upgrade", (124, 198, 232), False),
    ("advanced_refill_upgrade", "Advanced Refill Upgrade", (124, 198, 232), True),
    ("inception_upgrade", "Inception Upgrade", (214, 112, 234), True),
    ("everlasting_upgrade", "Everlasting Upgrade", (244, 196, 62), True),
    ("smelting_upgrade", "Smelting Upgrade", (236, 118, 48), False),
    ("auto_smelting_upgrade", "Auto-Smelting Upgrade", (236, 118, 48), True),
    ("smoking_upgrade", "Smoking Upgrade", (184, 128, 72), False),
    ("auto_smoking_upgrade", "Auto-Smoking Upgrade", (184, 128, 72), True),
    ("blasting_upgrade", "Blasting Upgrade", (152, 158, 166), False),
    ("auto_blasting_upgrade", "Auto-Blasting Upgrade", (152, 158, 166), True),
    ("crafting_upgrade", "Crafting Upgrade", (176, 126, 74), False),
    ("stonecutter_upgrade", "Stonecutter Upgrade", (166, 168, 174), False),
    ("anvil_upgrade", "Anvil Upgrade", (96, 98, 108), False),
    ("smithing_upgrade", "Smithing Upgrade", (118, 78, 68), False),
    ("stack_upgrade_starter_tier", "Stack Upgrade Starter Tier", (188, 108, 68), False),
    ("stack_upgrade_tier_1", "Stack Upgrade Tier 1", (200, 204, 212), False),
    ("stack_upgrade_tier_2", "Stack Upgrade Tier 2", (238, 192, 58), False),
    ("stack_upgrade_tier_3", "Stack Upgrade Tier 3", (78, 218, 212), False),
    ("stack_upgrade_tier_4", "Stack Upgrade Tier 4", (118, 86, 112), True),
    ("stack_upgrade_omega_tier", "Stack Upgrade Omega Tier", (248, 86, 184), True),
    ("stack_downgrade_tier_1", "Stack Downgrade Tier 1", (134, 124, 114), False),
    ("stack_downgrade_tier_2", "Stack Downgrade Tier 2", (102, 94, 86), False),
    ("stack_downgrade_tier_3", "Stack Downgrade Tier 3", (74, 68, 62), False),
    ("stack_upgrade_starter_tier_to_tier_1_conversion", "Stack Upgrade Starter to T1 Conversion", (196, 160, 124), False),
    ("stack_upgrade_starter_tier_to_tier_2_conversion", "Stack Upgrade Starter to T2 Conversion", (214, 160, 80), False),
    ("stack_upgrade_starter_tier_to_tier_3_conversion", "Stack Upgrade Starter to T3 Conversion", (110, 186, 178), False),
    ("stack_upgrade_starter_tier_to_tier_4_conversion", "Stack Upgrade Starter to T4 Conversion", (124, 96, 118), False),
    ("stack_upgrade_tier_1_to_tier_2_conversion", "Stack Upgrade T1 to T2 Conversion", (222, 194, 104), False),
    ("stack_upgrade_tier_1_to_tier_3_conversion", "Stack Upgrade T1 to T3 Conversion", (124, 212, 208), False),
    ("stack_upgrade_tier_1_to_tier_4_conversion", "Stack Upgrade T1 to T4 Conversion", (132, 108, 128), False),
    ("stack_upgrade_tier_2_to_tier_3_conversion", "Stack Upgrade T2 to T3 Conversion", (144, 218, 152), False),
    ("stack_upgrade_tier_2_to_tier_4_conversion", "Stack Upgrade T2 to T4 Conversion", (152, 124, 118), False),
    ("stack_upgrade_tier_3_to_tier_4_conversion", "Stack Upgrade T3 to T4 Conversion", (114, 152, 176), False),
    ("jukebox_upgrade", "Jukebox Upgrade", (198, 86, 138), False),
    ("advanced_jukebox_upgrade", "Advanced Jukebox Upgrade", (198, 86, 138), True),
    ("tool_swapper_upgrade", "Tool Swapper Upgrade", (96, 148, 212), False),
    ("advanced_tool_swapper_upgrade", "Advanced Tool Swapper Upgrade", (96, 148, 212), True),
    ("tank_upgrade", "Tank Upgrade", (64, 152, 240), False),
    ("battery_upgrade", "Battery Upgrade", (242, 212, 64), False),
    ("pump_upgrade", "Pump Upgrade", (68, 184, 214), False),
    ("advanced_pump_upgrade", "Advanced Pump Upgrade", (68, 184, 214), True),
    ("xp_pump_upgrade", "XP Pump Upgrade", (138, 232, 74), False),
    ("alchemy_upgrade", "Alchemy Upgrade", (184, 96, 224), False),
    ("advanced_alchemy_upgrade", "Advanced Alchemy Upgrade", (184, 96, 224), True),
    ("infinity_upgrade", "Infinity Upgrade", (246, 246, 255), True),
    ("survival_infinity_upgrade", "Survival Infinity Upgrade", (214, 246, 255), True),
    ("mob_catcher_upgrade", "Mob Catcher Upgrade", (224, 114, 154), False),
    ("advanced_mob_catcher_upgrade", "Advanced Mob Catcher Upgrade", (224, 114, 154), True),
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def clean_generated() -> None:
    for sub in ("assets", "data"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)


def write_block_model(path: str) -> None:
    # Clean-room centered backpack block geometry
    model = {
        "textures": {
            "particle": f"{NS}:block/{path}_front",
            "front": f"{NS}:block/{path}_front",
            "side": f"{NS}:block/{path}_side",
            "top": f"{NS}:block/{path}_top",
        },
        "elements": [
            {
                "from": [2, 0, 3],
                "to": [14, 12, 13],
                "faces": {
                    "north": {"texture": "#front"},
                    "south": {"texture": "#front"},
                    "west": {"texture": "#side"},
                    "east": {"texture": "#side"},
                    "up": {"texture": "#top"},
                    "down": {"texture": "#top"},
                },
            }
        ],
    }
    write_json(MOD_DIR / "assets" / NS / "models" / "block" / f"{path}.json", model)
    write_json(
        MOD_DIR / "assets" / NS / "blockstates" / f"{path}.json",
        {"variants": {"": {"model": f"{NS}:block/{path}"}}},
    )
    write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / f"{path}.json",
        {"parent": f"{NS}:block/{path}"},
    )
    write_json(
        MOD_DIR / "assets" / NS / "items" / f"{path}.json",
        {"model": {"type": "minecraft:model", "model": f"{NS}:item/{path}"}},
    )


def shaped(name: str, pattern: list[str], key: dict[str, str], result_id: str, count: int = 1) -> None:
    write_json(
        MOD_DIR / "data" / NS / "recipe" / f"{name}.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": pattern,
            "key": key,
            "result": {"id": result_id, "count": count},
        },
    )


def smithing(name: str, template: str, base: str, addition: str, result_id: str) -> None:
    write_json(
        MOD_DIR / "data" / NS / "recipe" / f"{name}.json",
        {
            "type": "minecraft:smithing_transform",
            "template": template,
            "base": base,
            "addition": addition,
            "result": {"id": result_id, "count": 1},
        },
    )


def build_recipes() -> None:
    # Backpacks
    shaped(
        "backpack",
        ["SLS", "SCS", "LLL"],
        {"S": "minecraft:string", "L": "minecraft:leather", "C": "minecraft:chest"},
        f"{NS}:backpack",
    )
    shaped(
        "copper_backpack",
        ["CCC", "CBC", "CCC"],
        {"C": "minecraft:copper_ingot", "B": f"{NS}:backpack"},
        f"{NS}:copper_backpack",
    )
    shaped(
        "iron_backpack",
        ["III", "IBI", "III"],
        {"I": "minecraft:iron_ingot", "B": f"{NS}:backpack"},
        f"{NS}:iron_backpack",
    )
    shaped(
        "iron_backpack_from_copper",
        [" I ", "IBI", " I "],
        {"I": "minecraft:iron_ingot", "B": f"{NS}:copper_backpack"},
        f"{NS}:iron_backpack",
    )
    shaped(
        "gold_backpack",
        ["GGG", "GBG", "GGG"],
        {"G": "minecraft:gold_ingot", "B": f"{NS}:iron_backpack"},
        f"{NS}:gold_backpack",
    )
    shaped(
        "diamond_backpack",
        ["DDD", "DBD", "DDD"],
        {"D": "minecraft:diamond", "B": f"{NS}:gold_backpack"},
        f"{NS}:diamond_backpack",
    )
    smithing(
        "netherite_backpack",
        "minecraft:netherite_upgrade_smithing_template",
        f"{NS}:diamond_backpack",
        "minecraft:netherite_ingot",
        f"{NS}:netherite_backpack",
    )

    # Upgrade base
    shaped(
        "upgrade_base",
        ["SIS", "ILI", "SIS"],
        {"S": "minecraft:string", "I": "minecraft:iron_ingot", "L": "minecraft:leather"},
        f"{NS}:upgrade_base",
    )

    # Core upgrades
    base = f"{NS}:upgrade_base"
    shaped("pickup_upgrade", [" P ", "RBR", "LLL"], {"P": "minecraft:sticky_piston", "R": "minecraft:redstone", "B": base, "L": "minecraft:string"}, f"{NS}:pickup_upgrade")
    shaped("filter_upgrade", ["RSR", "SBS", "RSR"], {"R": "minecraft:redstone", "S": "minecraft:string", "B": base}, f"{NS}:filter_upgrade")
    shaped("magnet_upgrade", ["EIE", "IBI", "R L"], {"E": "minecraft:ender_pearl", "I": "minecraft:iron_ingot", "B": f"{NS}:pickup_upgrade", "R": "minecraft:redstone", "L": "minecraft:lapis_lazuli"}, f"{NS}:magnet_upgrade")
    shaped("feeding_upgrade", [" C ", "ABM", " E "], {"C": "minecraft:golden_carrot", "A": "minecraft:golden_apple", "B": base, "M": "minecraft:glistering_melon_slice", "E": "minecraft:ender_pearl"}, f"{NS}:feeding_upgrade")
    shaped("compacting_upgrade", ["IPI", "PBP", "RIR"], {"I": "minecraft:iron_ingot", "P": "minecraft:piston", "B": base, "R": "minecraft:redstone"}, f"{NS}:compacting_upgrade")
    shaped("void_upgrade", [" E ", "OBO", "ROR"], {"E": "minecraft:ender_pearl", "O": "minecraft:obsidian", "B": base, "R": "minecraft:redstone"}, f"{NS}:void_upgrade")
    shaped("restock_upgrade", [" P ", "IBI", "RCR"], {"P": "minecraft:sticky_piston", "I": "minecraft:iron_ingot", "B": base, "R": "minecraft:redstone", "C": "minecraft:chest"}, f"{NS}:restock_upgrade")
    shaped("deposit_upgrade", [" P ", "IBI", "RCR"], {"P": "minecraft:piston", "I": "minecraft:iron_ingot", "B": base, "R": "minecraft:redstone", "C": "minecraft:chest"}, f"{NS}:deposit_upgrade")
    shaped("refill_upgrade", [" E ", "IBI", "RCR"], {"E": "minecraft:ender_pearl", "I": "minecraft:iron_ingot", "B": base, "R": "minecraft:redstone", "C": "minecraft:chest"}, f"{NS}:refill_upgrade")
    shaped("smelting_upgrade", ["RIR", "IBI", "RFR"], {"R": "minecraft:redstone", "I": "minecraft:iron_ingot", "B": base, "F": "minecraft:furnace"}, f"{NS}:smelting_upgrade")
    shaped("smoking_upgrade", ["RIR", "IBI", "RFR"], {"R": "minecraft:redstone", "I": "minecraft:iron_ingot", "B": base, "F": "minecraft:smoker"}, f"{NS}:smoking_upgrade")
    shaped("blasting_upgrade", ["RIR", "IBI", "RFR"], {"R": "minecraft:redstone", "I": "minecraft:iron_ingot", "B": base, "F": "minecraft:blast_furnace"}, f"{NS}:blasting_upgrade")
    shaped("crafting_upgrade", [" T ", "IBI", " C "], {"T": "minecraft:crafting_table", "I": "minecraft:iron_ingot", "B": base, "C": "minecraft:chest"}, f"{NS}:crafting_upgrade")
    shaped("stonecutter_upgrade", [" S ", "IBI", "   "], {"S": "minecraft:stonecutter", "I": "minecraft:iron_ingot", "B": base}, f"{NS}:stonecutter_upgrade")
    shaped("anvil_upgrade", [" A ", "IBI", "   "], {"A": "minecraft:anvil", "I": "minecraft:iron_ingot", "B": base}, f"{NS}:anvil_upgrade")
    shaped("smithing_upgrade", [" S ", "IBI", "   "], {"S": "minecraft:smithing_table", "I": "minecraft:iron_ingot", "B": base}, f"{NS}:smithing_upgrade")
    shaped("jukebox_upgrade", [" J ", "IBI", " R "], {"J": "minecraft:jukebox", "I": "minecraft:iron_ingot", "B": base, "R": "minecraft:redstone"}, f"{NS}:jukebox_upgrade")
    shaped("tool_swapper_upgrade", [" R ", "PBA", " S "], {"R": "minecraft:redstone", "P": "minecraft:iron_pickaxe", "A": "minecraft:iron_axe", "S": "minecraft:iron_shovel", "B": base}, f"{NS}:tool_swapper_upgrade")
    shaped("tank_upgrade", ["GGG", "GBG", "GGG"], {"G": "minecraft:glass", "B": base}, f"{NS}:tank_upgrade")
    shaped("battery_upgrade", ["GRG", "RBR", "GRG"], {"R": "minecraft:redstone_block", "G": "minecraft:gold_ingot", "B": base}, f"{NS}:battery_upgrade")
    shaped("pump_upgrade", ["GUG", "PBS", "GUG"], {"U": "minecraft:bucket", "G": "minecraft:glass", "B": base, "S": "minecraft:sticky_piston", "P": "minecraft:piston"}, f"{NS}:pump_upgrade")
    shaped("xp_pump_upgrade", ["RER", "CPC", "RER"], {"R": "minecraft:redstone", "C": "minecraft:experience_bottle", "E": "minecraft:ender_eye", "P": f"{NS}:advanced_pump_upgrade"}, f"{NS}:xp_pump_upgrade")
    shaped("inception_upgrade", ["ESE", "DBD", "EDE"], {"E": "minecraft:ender_eye", "S": "minecraft:nether_star", "D": "minecraft:diamond", "B": base}, f"{NS}:inception_upgrade")
    shaped("everlasting_upgrade", ["CSC", "SBS", "CSC"], {"C": "minecraft:end_crystal", "S": "minecraft:nether_star", "B": base}, f"{NS}:everlasting_upgrade")
    shaped("alchemy_upgrade", ["TGF", "IBI", "RPR"], {"T": "minecraft:ghast_tear", "G": "minecraft:glass_bottle", "F": "minecraft:fermented_spider_eye", "I": "minecraft:iron_ingot", "B": base, "R": "minecraft:blaze_rod", "P": "minecraft:ender_pearl"}, f"{NS}:alchemy_upgrade")
    shaped("mob_catcher_upgrade", [" E ", "IBI", "L L"], {"E": "minecraft:ender_pearl", "I": "minecraft:iron_ingot", "B": base, "L": "minecraft:lead"}, f"{NS}:mob_catcher_upgrade")

    # Advanced upgrades (standard gold/redstone upgrade ring)
    for adv_base in ("pickup", "filter", "magnet", "feeding", "compacting", "void", "restock", "deposit", "refill", "jukebox", "tool_swapper", "pump", "alchemy", "mob_catcher"):
        shaped(
            f"advanced_{adv_base}_upgrade",
            [" G ", "RBR", "G G"],
            {"G": "minecraft:gold_ingot", "R": "minecraft:redstone", "B": f"{NS}:{adv_base}_upgrade"},
            f"{NS}:advanced_{adv_base}_upgrade",
        )
    shaped(
        "advanced_magnet_upgrade_from_basic",
        [" D ", "GMG", "RRR"],
        {"D": "minecraft:diamond", "G": "minecraft:gold_ingot", "M": f"{NS}:magnet_upgrade", "R": "minecraft:redstone"},
        f"{NS}:advanced_magnet_upgrade",
    )
    for cook in ("smelting", "smoking", "blasting"):
        shaped(
            f"auto_{cook}_upgrade",
            ["RDR", "HBG", "RHR"],
            {"R": "minecraft:redstone", "D": "minecraft:diamond_block", "H": "minecraft:hopper", "G": "minecraft:gold_ingot", "B": f"{NS}:{cook}_upgrade"},
            f"{NS}:auto_{cook}_upgrade",
        )
    shaped("blasting_upgrade_from_smelting_upgrade", ["III", "ISI", "TTT"], {"I": "minecraft:iron_ingot", "S": f"{NS}:smelting_upgrade", "T": "minecraft:smooth_stone"}, f"{NS}:blasting_upgrade")
    shaped("smoking_upgrade_from_smelting_upgrade", [" L ", "LSL", " L "], {"L": "#minecraft:logs", "S": f"{NS}:smelting_upgrade"}, f"{NS}:smoking_upgrade")
    shaped("auto_blasting_upgrade_from_auto_smelting_upgrade", ["III", "ISI", "TTT"], {"I": "minecraft:iron_ingot", "S": f"{NS}:auto_smelting_upgrade", "T": "minecraft:smooth_stone"}, f"{NS}:auto_blasting_upgrade")
    shaped("auto_smoking_upgrade_from_auto_smelting_upgrade", [" L ", "LSL", " L "], {"L": "#minecraft:logs", "S": f"{NS}:auto_smelting_upgrade"}, f"{NS}:auto_smoking_upgrade")

    # Stack upgrades, downgrades & conversions
    shaped("stack_upgrade_starter_tier", ["CCC", "CBC", "CCC"], {"C": "minecraft:copper_block", "B": base}, f"{NS}:stack_upgrade_starter_tier")
    shaped("stack_upgrade_tier_1", ["III", "IBI", "III"], {"I": "minecraft:iron_block", "B": base}, f"{NS}:stack_upgrade_tier_1")
    shaped("stack_upgrade_tier_1_from_starter", [" I ", "ISI", " I "], {"I": "minecraft:iron_block", "S": f"{NS}:stack_upgrade_starter_tier"}, f"{NS}:stack_upgrade_tier_1")
    shaped("stack_upgrade_tier_2", ["GGG", "GBG", "GGG"], {"G": "minecraft:gold_block", "B": f"{NS}:stack_upgrade_tier_1"}, f"{NS}:stack_upgrade_tier_2")
    shaped("stack_upgrade_tier_3", ["DDD", "DBD", "DDD"], {"D": "minecraft:diamond_block", "B": f"{NS}:stack_upgrade_tier_2"}, f"{NS}:stack_upgrade_tier_3")
    shaped("stack_upgrade_tier_4", ["NNN", "NBN", "NNN"], {"N": "minecraft:netherite_block", "B": f"{NS}:stack_upgrade_tier_3"}, f"{NS}:stack_upgrade_tier_4")
    shaped("stack_upgrade_omega_tier", ["SSS", "SSS", "SSS"], {"S": f"{NS}:stack_upgrade_tier_4"}, f"{NS}:stack_upgrade_omega_tier")
    shaped("stack_downgrade_tier_1", ["FFF", "FBF", "FFF"], {"F": "minecraft:flint", "B": base}, f"{NS}:stack_downgrade_tier_1")
    shaped("stack_downgrade_tier_2", ["FFF", "FBF", "FFF"], {"F": "minecraft:flint", "B": f"{NS}:stack_downgrade_tier_1"}, f"{NS}:stack_downgrade_tier_2")
    shaped("stack_downgrade_tier_3", ["FFF", "FBF", "FFF"], {"F": "minecraft:flint", "B": f"{NS}:stack_downgrade_tier_2"}, f"{NS}:stack_downgrade_tier_3")

    # 10 stack upgrade conversion recipes (matching upstream jar)
    shaped("stack_upgrade_starter_tier_to_tier_1_conversion", [" I ", "ILI", " I "], {"I": "minecraft:iron_block", "L": "minecraft:leather"}, f"{NS}:stack_upgrade_starter_tier_to_tier_1_conversion")
    shaped("stack_upgrade_starter_tier_to_tier_2_conversion", ["GGG", "GSG", "GGG"], {"G": "minecraft:gold_block", "S": f"{NS}:stack_upgrade_starter_tier_to_tier_1_conversion"}, f"{NS}:stack_upgrade_starter_tier_to_tier_2_conversion")
    shaped("stack_upgrade_starter_tier_to_tier_3_conversion", ["DDD", "DSD", "DDD"], {"D": "minecraft:diamond_block", "S": f"{NS}:stack_upgrade_starter_tier_to_tier_2_conversion"}, f"{NS}:stack_upgrade_starter_tier_to_tier_3_conversion")
    shaped("stack_upgrade_starter_tier_to_tier_4_conversion", ["NNN", "NSN", "NNN"], {"N": "minecraft:netherite_block", "S": f"{NS}:stack_upgrade_starter_tier_to_tier_3_conversion"}, f"{NS}:stack_upgrade_starter_tier_to_tier_4_conversion")
    shaped("stack_upgrade_tier_1_to_tier_2_conversion", ["GGG", "GLG", "GGG"], {"G": "minecraft:gold_block", "L": "minecraft:leather"}, f"{NS}:stack_upgrade_tier_1_to_tier_2_conversion")
    shaped("stack_upgrade_tier_1_to_tier_3_conversion", ["DDD", "DSD", "DDD"], {"D": "minecraft:diamond_block", "S": f"{NS}:stack_upgrade_tier_1_to_tier_2_conversion"}, f"{NS}:stack_upgrade_tier_1_to_tier_3_conversion")
    shaped("stack_upgrade_tier_1_to_tier_4_conversion", ["NNN", "NSN", "NNN"], {"N": "minecraft:netherite_block", "S": f"{NS}:stack_upgrade_tier_1_to_tier_3_conversion"}, f"{NS}:stack_upgrade_tier_1_to_tier_4_conversion")
    shaped("stack_upgrade_tier_2_to_tier_3_conversion", ["DDD", "DLD", "DDD"], {"D": "minecraft:diamond_block", "L": "minecraft:leather"}, f"{NS}:stack_upgrade_tier_2_to_tier_3_conversion")
    shaped("stack_upgrade_tier_2_to_tier_4_conversion", ["NNN", "NSN", "NNN"], {"N": "minecraft:netherite_block", "S": f"{NS}:stack_upgrade_tier_2_to_tier_3_conversion"}, f"{NS}:stack_upgrade_tier_2_to_tier_4_conversion")
    shaped("stack_upgrade_tier_3_to_tier_4_conversion", ["NNN", "NLN", "NNN"], {"N": "minecraft:netherite_block", "L": "minecraft:leather"}, f"{NS}:stack_upgrade_tier_3_to_tier_4_conversion")


def main() -> None:
    clean_generated()
    lang: dict[str, str] = {
        f"itemGroup.{NS}.{NS}": "Sophisticated Backpacks",
    }

    # 1. Backpacks: block declarations, loot tables, textures, blockstates, models, 26.4.1 items
    backpack_ids = []
    for path, name, resist, body, strap, trim in BACKPACKS:
        full_id = f"{NS}:{path}"
        backpack_ids.append(full_id)
        lang[f"block.{NS}.{path}"] = name
        lang[f"item.{NS}.{path}"] = name

        write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{path}.json",
            {
                "template": "minecraft:oak_planks",
                "item": True,
                "properties": {
                    "hardness": 0.8,
                    "explosion_resistance": resist,
                    "sounds": "minecraft:white_wool",
                    "requires_tool": False,
                    "occludes": False,
                },
            },
        )
        write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{path}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "entries": [{"type": "minecraft:item", "name": full_id}],
                        "condition": {"type": "minecraft:survives_explosion"},
                    }
                ],
            },
        )
        tex_dir = MOD_DIR / "assets" / NS / "textures" / "block"
        make_backpack_front_png(tex_dir / f"{path}_front.png", body, strap, trim)
        make_backpack_side_png(tex_dir / f"{path}_side.png", body, strap, trim)
        make_backpack_top_png(tex_dir / f"{path}_top.png", body, strap, trim)
        write_block_model(path)

    # 2. Upgrades: item declarations, procedural textures, models, 26.4.1 items
    upgrade_ids = []
    for path, name, color, advanced in UPGRADES:
        full_id = f"{NS}:{path}"
        upgrade_ids.append(full_id)
        lang[f"item.{NS}.{path}"] = name

        write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{path}.json",
            {"template": "minecraft:paper"},
        )
        border = (214, 174, 62) if advanced else (136, 118, 102)
        make_upgrade_png(
            MOD_DIR / "assets" / NS / "textures" / "item" / f"{path}.png",
            border,
            color,
            advanced,
        )
        write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{path}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{path}"},
            },
        )
        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{path}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{path}"}},
        )

    # 3. Tags (own namespace only)
    write_json(MOD_DIR / "data" / NS / "tags" / "item" / "backpack.json", {"values": backpack_ids})
    write_json(MOD_DIR / "data" / NS / "tags" / "item" / "upgrade.json", {"values": upgrade_ids})

    # 4. Creative Tab
    write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": f"itemGroup.{NS}.{NS}",
            "icon": f"{NS}:backpack",
            "items": backpack_ids + upgrade_ids,
        },
    )

    # 5. Block/item texture atlas declarations (MC 26.4.1)
    atlas_sources = []
    for path, *_ in BACKPACKS:
        for face in ("front", "side", "top"):
            atlas_sources.append({"type": "minecraft:single", "resource": f"{NS}:block/{path}_{face}"})
    for path, *_ in UPGRADES:
        atlas_sources.append({"type": "minecraft:single", "resource": f"{NS}:item/{path}"})
    write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": atlas_sources},
    )

    # 6. Clean-room lang & recipes
    write_json(MOD_DIR / "assets" / NS / "lang" / "en_us.json", lang)
    build_recipes()

    print(
        f"[CLEAN-ROOM] Generated {len(BACKPACKS)} backpacks, {len(UPGRADES)} upgrade/base items, "
        f"textures, models, 26.4.1 item defs, loot tables, tags, creative tab, and recipes."
    )


if __name__ == "__main__":
    main()
