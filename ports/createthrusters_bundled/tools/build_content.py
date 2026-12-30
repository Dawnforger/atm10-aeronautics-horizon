#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content data and procedural assets for
Create Gadgets & Gizmos Bundled (`createthrusters_bundled`).

Asset policy: ARR_USE_JAR
IMPORTANT:
  - ZERO upstream assets (textures, models, sounds, shaders, ponder, lang) are copied.
  - ZERO upstream data files are copied verbatim.
  - All block/item declarations, loot tables (MC 26.4.1 schema), tags, recipes,
    creative tab, blockstates, models, MC 26.4.1 item defs, atlas entries,
    lang strings, and 16x16 procedural PNG textures are 100% clean-room authored
    strictly under `createthrusters_bundled` (plus vanilla `minecraft:tags/...`
    and `minecraft:atlases/blocks.json`).
  - Note: the upstream outer jar `gadgets-and-gizmos-bundled-2.0-pre-release-4.jar`
    is a JarJar wrapper containing nested jars under `META-INF/jarjar/`, so
    Horizon's `[[jar]]` / `use-jar --take` cannot expose nested
    `assets/createthrusters/*` directly. Procedural clean-room PNG textures +
    exact template-matched JSON blockstates/models ensure zero ARR leaks, zero
    missing textures, zero furnace templates, and zero fallback cubes.
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "createthrusters_bundled"

# Clean-room block declarations:
# (id, template, hardness, resistance, sounds_block_id, requires_tool, occludes, needs_iron, mass, shape)
# Zero furnace templates (minecraft:furnace / blast_furnace / smoker / barrel).
# Zero GUI-stealing machine templates on interactive blocks.
# Every non-full-cube or transparent block sets occludes=False to prevent X-ray floor holes.
BLOCKS: list[tuple[str, str, float, float, str, bool, bool, bool, float, str]] = [
    # Propulsion
    ("thruster", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", True, True, True, 1.0, "cube_bt"),
    ("rcs_thruster", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, False, True, 0.5, "nozzle"),
    ("creative_rcs_thruster", "minecraft:iron_block", 50.0, 1200.0, "minecraft:netherite_block", True, False, True, 0.5, "nozzle"),
    ("fuel_oxidizer", "minecraft:copper_block", 3.5, 6.0, "minecraft:iron_block", True, True, True, 1.0, "cube_bt"),
    # Bearings & Kinetics
    ("thruster_bearing", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.5, "cube_bt"),
    ("aileron_bearing", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.5, "cube_bt"),
    ("vector_bearing", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.5, "cube_bt"),
    ("bidirectional_gearbox", "minecraft:iron_block", 2.5, 4.0, "minecraft:oak_planks", True, True, False, 0.5, "cube_all"),
    ("variable_transmission", "minecraft:iron_block", 2.5, 4.0, "minecraft:oak_planks", True, True, False, 0.5, "cube_all"),
    ("bi_directional_gearshift", "minecraft:iron_block", 2.5, 4.0, "minecraft:oak_planks", True, True, False, 0.5, "cube_all"),
    ("ratchet_cogwheel", "minecraft:iron_block", 2.0, 3.0, "minecraft:oak_planks", True, False, False, 0.25, "cog_small"),
    ("large_ratchet_cogwheel", "minecraft:iron_block", 2.0, 3.0, "minecraft:oak_planks", True, False, False, 0.5, "cog_large"),
    ("scissor_piston", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.75, "cube_bt"),
    ("scissor_piston_arm", "minecraft:iron_bars", 2.5, 4.0, "minecraft:iron_block", True, False, False, 0.25, "bars"),
    ("scissor_piston_link", "minecraft:iron_block", 2.5, 4.0, "minecraft:iron_block", True, True, False, 0.25, "cube_all"),
    # Power & Storage
    ("alternator", "minecraft:copper_block", 3.5, 6.0, "minecraft:copper_block", True, True, True, 1.0, "cube_bt"),
    ("industrial_motor", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", True, True, True, 1.0, "cube_bt"),
    ("smart_battery", "minecraft:copper_block", 4.0, 7.0, "minecraft:copper_block", True, True, True, 1.5, "cube_bt"),
    ("smart_tank", "minecraft:glass", 2.5, 4.0, "minecraft:copper_block", True, False, False, 0.75, "cube_all"),
    ("smart_vault", "minecraft:iron_block", 4.0, 8.0, "minecraft:iron_block", True, True, True, 1.25, "cube_bt"),
    ("andesite_cable", "minecraft:iron_chain", 1.5, 3.0, "minecraft:copper_block", True, False, False, 0.1, "chain"),
    # Control & Navigation
    ("gyroscope_link", "minecraft:daylight_detector", 2.5, 4.0, "minecraft:copper_block", True, False, False, 0.25, "detector"),
    ("analogue_joystick", "minecraft:lever", 2.0, 3.0, "minecraft:iron_block", False, False, False, 0.25, "lever"),
    ("analogue_contraption_controller", "minecraft:oak_planks", 3.0, 5.0, "minecraft:oak_planks", False, False, False, 0.5, "console"),
    ("advanced_contraption_controller", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", True, True, True, 0.001, "cube_bt"),
    ("advanced_navigation_table", "minecraft:oak_planks", 2.5, 4.0, "minecraft:oak_planks", False, True, False, 0.25, "cube_bt"),
    ("ship_control_module", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.5, "cube_bt"),
    ("ship_coupler", "minecraft:lodestone", 3.5, 6.0, "minecraft:iron_block", True, True, True, 0.75, "cube_bt"),
    ("ship_dock", "minecraft:lodestone", 3.5, 6.0, "minecraft:iron_block", True, True, True, 1.0, "cube_bt"),
    ("shipping_manifest", "minecraft:oak_planks", 2.0, 3.0, "minecraft:oak_planks", False, False, False, 0.25, "console"),
    # Displays & Utility
    ("acc_display", "minecraft:black_concrete", 2.0, 4.0, "minecraft:glass", False, False, False, 0.05, "board"),
    ("acc_display_block", "minecraft:black_concrete", 2.5, 5.0, "minecraft:glass", False, True, False, 0.25, "cube_bt"),
    ("acc_display_half_panel", "minecraft:black_concrete", 2.0, 4.0, "minecraft:glass", False, False, False, 0.025, "half_panel"),
    ("acc_display_panel", "minecraft:black_concrete", 2.0, 4.0, "minecraft:glass", False, False, False, 0.05, "panel"),
    ("acc_display_slab", "minecraft:black_concrete", 2.0, 4.0, "minecraft:glass", False, False, False, 0.125, "slab"),
    ("universal_display_adapter", "minecraft:iron_block", 2.5, 4.0, "minecraft:iron_block", True, False, False, 0.25, "adapter"),
    ("camera", "minecraft:iron_block", 2.0, 3.0, "minecraft:iron_block", False, False, False, 0.25, "camera"),
    ("claw", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, False, True, 0.5, "claw"),
    ("copycat_double_button", "minecraft:stone_button", 1.0, 2.0, "minecraft:stone", False, False, False, 0.005, "button"),
    ("double_button", "minecraft:stone_button", 1.0, 2.0, "minecraft:stone", False, False, False, 0.1, "button"),
    ("entity_launcher_anchor", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, False, True, 0.5, "anchor"),
    ("powered_zipline", "minecraft:iron_chain", 2.0, 4.0, "minecraft:iron_block", True, False, False, 0.25, "chain"),
    ("rope_knot", "minecraft:white_wool", 0.8, 1.0, "minecraft:white_wool", False, False, False, 0.1, "knot"),
    # Physics Gantry
    ("physics_gantry_belt_wheel", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, False, True, 0.75, "cog_large"),
    ("physics_gantry_carriage", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.75, "cube_bt"),
    ("physics_gantry_shaft", "minecraft:iron_bars", 2.5, 4.0, "minecraft:iron_block", True, False, False, 0.25, "bars"),
    # Blackstone Structural
    ("blackstone_alloy_block", "minecraft:polished_blackstone", 4.5, 10.0, "minecraft:blackstone", True, True, True, 1.5, "cube_all"),
    ("blackstone_casing", "minecraft:polished_blackstone", 3.0, 6.0, "minecraft:blackstone", True, True, False, 0.75, "cube_all"),
    ("blackstone_encased_shaft", "minecraft:polished_blackstone", 3.0, 6.0, "minecraft:blackstone", True, True, False, 0.5, "cube_all"),
    ("blackstone_encased_cogwheel", "minecraft:polished_blackstone", 3.0, 6.0, "minecraft:blackstone", True, True, False, 0.5, "cube_all"),
    ("blackstone_encased_large_cogwheel", "minecraft:polished_blackstone", 3.0, 6.0, "minecraft:blackstone", True, True, False, 0.75, "cube_all"),
]

# Clean-room standalone item declarations: (id, template)
ITEMS: list[tuple[str, str]] = [
    ("small_thruster", "minecraft:fire_charge"),
    ("ion_thruster", "minecraft:end_crystal"),
    ("thruster_lense", "minecraft:spyglass"),
    # Propulsion upgrades
    ("propulsion_upgrade_t1", "minecraft:copper_ingot"),
    ("propulsion_upgrade_t2", "minecraft:iron_ingot"),
    ("propulsion_upgrade_t3", "minecraft:gold_ingot"),
    ("propulsion_upgrade_t4", "minecraft:netherite_ingot"),
    # Processing upgrades
    ("processing_upgrade_smelting_t1", "minecraft:blaze_powder"),
    ("processing_upgrade_smelting_t2", "minecraft:blaze_powder"),
    ("processing_upgrade_smelting_t3", "minecraft:blaze_rod"),
    ("processing_upgrade_smelting_t4", "minecraft:nether_star"),
    ("processing_upgrade_smoking_t1", "minecraft:coal"),
    ("processing_upgrade_smoking_t2", "minecraft:charcoal"),
    ("processing_upgrade_smoking_t3", "minecraft:dried_kelp"),
    ("processing_upgrade_smoking_t4", "minecraft:magma_cream"),
    ("processing_upgrade_haunting_t1", "minecraft:soul_sand"),
    ("processing_upgrade_haunting_t2", "minecraft:soul_soil"),
    ("processing_upgrade_haunting_t3", "minecraft:ghast_tear"),
    ("processing_upgrade_haunting_t4", "minecraft:echo_shard"),
    # Fuels
    ("oxidized_solid_fuel", "minecraft:coal"),
    ("scorching_oxidized_solid_fuel", "minecraft:blaze_powder"),
    ("oxidized_creative_blaze_cake", "minecraft:magma_cream"),
    # Materials & tools
    ("blackstone_alloy", "minecraft:iron_ingot"),
    ("blackstone_sheet", "minecraft:iron_nugget"),
    ("computation_mechanism", "minecraft:clock"),
    ("incomplete_computation_mechanism", "minecraft:compass"),
    ("configuration_clipboard", "minecraft:paper"),
    ("contraption_network_linker", "minecraft:compass"),
    ("diagnostic_tablet", "minecraft:filled_map"),
    ("entity_launcher", "minecraft:crossbow"),
    ("physics_goggles", "minecraft:spyglass"),
    ("physics_staff", "minecraft:breeze_rod"),
    ("pilot_cap", "minecraft:leather_helmet"),
    ("scissor_arms", "minecraft:shears"),
    ("shipping_schedule", "minecraft:paper"),
    # Vertical variants
    ("vertical_bidirectional_gearbox", "minecraft:redstone"),
    ("vertical_variable_transmission", "minecraft:redstone"),
]

AXE_MINEABLE = {
    "blackstone_casing",
    "blackstone_encased_shaft",
    "blackstone_encased_cogwheel",
    "blackstone_encased_large_cogwheel",
}

DISPLAY_OVERRIDES = {
    "acc_display": "ACC Display Board",
    "acc_display_block": "ACC Display Block",
    "acc_display_half_panel": "ACC Display Half Panel",
    "acc_display_panel": "ACC Display Panel",
    "acc_display_slab": "ACC Display Slab",
    "rcs_thruster": "RCS Thruster",
    "creative_rcs_thruster": "Creative RCS Thruster",
    "bi_directional_gearshift": "Bi-Directional Gearshift",
    "thruster_lense": "Thruster Lens",
}


def pretty_name(raw_id: str) -> str:
    if raw_id in DISPLAY_OVERRIDES:
        return DISPLAY_OVERRIDES[raw_id]
    parts = raw_id.split("_")
    out = []
    for p in parts:
        if p in ("t1", "t2", "t3", "t4"):
            out.append(p.upper())
        elif p == "rcs":
            out.append("RCS")
        elif p == "acc":
            out.append("ACC")
        else:
            out.append(p.capitalize())
    return " ".join(out)


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


# --- Minimal pure-Python 16x16 RGBA PNG encoder (zero dependencies) ---

RGBA = tuple[int, int, int, int]


def write_png(path: Path, width: int, height: int, pixels: list[list[RGBA]]) -> None:
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
        for x in range(width):
            r, g, b, a = pixels[y][x]
            raw.extend((r & 255, g & 255, b & 255, a & 255))

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    sig = b"\x89PNG\r\n\x1a\n"
    ihdr = chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
    idat = chunk(b"IDAT", zlib.compress(bytes(raw), 9))
    iend = chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(sig + ihdr + idat + iend)


def shade(c: RGBA, delta: int) -> RGBA:
    return (
        max(0, min(255, c[0] + delta)),
        max(0, min(255, c[1] + delta)),
        max(0, min(255, c[2] + delta)),
        c[3],
    )


def hash_noise(x: int, y: int, seed: int) -> int:
    n = (x * 374761393 + y * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) % 15) - 7


def block_palette(bid: str) -> tuple[RGBA, RGBA, RGBA]:
    """Return (primary, trim, accent) clean-room palette for a block id."""
    if "creative" in bid:
        return ((92, 54, 128, 255), (154, 102, 212, 255), (242, 198, 255, 255))
    if "blackstone" in bid:
        return ((48, 46, 56, 255), (78, 74, 88, 255), (186, 134, 82, 255))
    if "thruster" in bid or "oxidizer" in bid:
        return ((76, 80, 90, 255), (182, 114, 72, 255), (255, 138, 44, 255))
    if "alternator" in bid or "smart_battery" in bid or "smart_tank" in bid:
        return ((176, 106, 68, 255), (112, 118, 128, 255), (66, 216, 194, 255))
    if "smart_vault" in bid or "industrial_motor" in bid or "gantry" in bid:
        return ((82, 90, 104, 255), (138, 146, 160, 255), (234, 182, 74, 255))
    if "acc_display" in bid or "universal_display" in bid or "camera" in bid:
        return ((30, 36, 44, 255), (78, 86, 98, 255), (64, 214, 152, 255))
    if "ship_" in bid or "shipping" in bid or "navigation" in bid:
        return ((104, 86, 68, 255), (168, 136, 88, 255), (84, 194, 232, 255))
    if "gyroscope" in bid:
        return ((152, 102, 66, 255), (68, 78, 92, 255), (78, 230, 240, 255))
    if "bearing" in bid or "gear" in bid or "transmission" in bid or "cogwheel" in bid:
        return ((126, 100, 74, 255), (174, 148, 96, 255), (96, 104, 116, 255))
    if "rope" in bid:
        return ((186, 158, 116, 255), (144, 118, 82, 255), (218, 192, 146, 255))
    if "zipline" in bid or "cable" in bid:
        return ((92, 98, 108, 255), (172, 116, 72, 255), (192, 198, 208, 255))
    if "button" in bid or "joystick" in bid:
        return ((118, 122, 128, 255), (72, 76, 82, 255), (222, 74, 62, 255))
    return ((96, 102, 112, 255), (144, 150, 160, 255), (216, 168, 78, 255))


def gen_block_texture(bid: str, role: str, shape: str) -> list[list[RGBA]]:
    base, trim, accent = block_palette(bid)
    seed = sum(ord(c) * (i + 1) for i, c in enumerate(bid + ":" + role))
    px: list[list[RGBA]] = [[(0, 0, 0, 0) for _ in range(16)] for _ in range(16)]

    # Transparent tank glass
    if bid == "smart_tank":
        for y in range(16):
            for x in range(16):
                border = x < 2 or x >= 14 or y < 2 or y >= 14
                rivet = (x in (1, 14) and y in (1, 14))
                glint = (x + y in (6, 7)) and 3 <= x <= 10 and 3 <= y <= 10
                if rivet:
                    px[y][x] = shade(trim, 24)
                elif border:
                    px[y][x] = shade(base, hash_noise(x, y, seed))
                elif glint:
                    px[y][x] = (210, 246, 255, 160)
                else:
                    px[y][x] = (140, 210, 232, 62)
        return px

    # Chain links (hollow center/corners)
    if shape == "chain":
        for y in range(16):
            for x in range(16):
                if 6 <= x <= 9:
                    if y in (0, 3, 4, 7, 8, 11, 12, 15):
                        px[y][x] = shade(trim, hash_noise(x, y, seed))
                    elif x in (6, 9):
                        px[y][x] = shade(base, hash_noise(x, y, seed))
        return px

    # Bars / shafts
    if shape == "bars":
        for y in range(16):
            for x in range(16):
                if x in (6, 7, 8, 9) or y in (1, 2, 7, 8, 13, 14):
                    if x in (6, 9) or y in (1, 14):
                        px[y][x] = shade(trim, hash_noise(x, y, seed))
                    elif 5 <= x <= 10:
                        px[y][x] = shade(base, hash_noise(x, y, seed))
        return px

    # Daylight detector style gyroscope link
    if shape == "detector":
        for y in range(16):
            for x in range(16):
                if x in (0, 15) or y in (0, 15):
                    px[y][x] = shade(base, -10)
                elif role == "top":
                    cx, cy = abs(x - 7.5), abs(y - 7.5)
                    d = (cx * cx + cy * cy) ** 0.5
                    if d < 2.2:
                        px[y][x] = shade(accent, -40 if bid == "gyroscope_link" else 0)
                    elif 4.0 <= d <= 5.5:
                        px[y][x] = accent if role == "top" else trim
                    elif d <= 6.2:
                        px[y][x] = trim
                    else:
                        px[y][x] = shade(base, hash_noise(x, y, seed))
                else:
                    px[y][x] = shade(base, -12 + hash_noise(x, y, seed))
        if role == "top_inverted":
            for y in range(4, 12):
                for x in range(4, 12):
                    if abs(x - 7.5) < 2.0 and abs(y - 7.5) < 2.0:
                        px[y][x] = (240, 120, 64, 255)
        return px

    # Cogwheel texture (with hollow corners)
    if shape in ("cog_small", "cog_large"):
        for y in range(16):
            for x in range(16):
                dx, dy = abs(x - 7.5), abs(y - 7.5)
                d = (dx * dx + dy * dy) ** 0.5
                tooth = (x in (6, 7, 8, 9) or y in (6, 7, 8, 9)) and d <= 7.8
                if d <= 2.2:
                    px[y][x] = shade(accent, 0)
                elif d <= 5.8 or tooth:
                    if 4.6 <= d <= 5.8:
                        px[y][x] = shade(trim, hash_noise(x, y, seed))
                    else:
                        px[y][x] = shade(base, hash_noise(x, y, seed))
        return px

    # Solid framed machine / display / structural block
    for y in range(16):
        for x in range(16):
            noise = hash_noise(x, y, seed)
            border = x in (0, 15) or y in (0, 15)
            inner_border = x in (1, 14) or y in (1, 14)
            rivet = x in (2, 13) and y in (2, 13)
            if border:
                px[y][x] = shade(trim, -18 + noise // 2)
            elif inner_border:
                px[y][x] = shade(trim, 12 + noise // 2)
            elif rivet:
                px[y][x] = shade(accent, -16)
            else:
                px[y][x] = shade(base, noise)

    # Motif overlays by role / block type
    if "acc_display" in bid and role in ("side", "front", "top"):
        for y in range(3, 13):
            for x in range(3, 13):
                px[y][x] = (14, 24, 28, 255)
        for x in range(4, 12):
            bar_h = ((x * 5 + seed) % 6) + 1
            for y in range(12 - bar_h, 12):
                px[y][x] = accent if y % 2 == 0 else shade(accent, -36)
    elif role == "bottom" and ("thruster" in bid or "oxidizer" in bid):
        for y in range(4, 12):
            for x in range(4, 12):
                dx, dy = abs(x - 7.5), abs(y - 7.5)
                if dx + dy <= 5.0:
                    px[y][x] = accent if dx + dy <= 2.5 else shade(accent, -60)
    elif role == "top" and ("thruster" in bid or "bearing" in bid or "motor" in bid or "alternator" in bid):
        for y in range(5, 11):
            for x in range(5, 11):
                if x in (5, 10) or y in (5, 10):
                    px[y][x] = trim
                else:
                    px[y][x] = accent
    elif "battery" in bid and role == "side":
        for y in range(4, 12):
            for x in range(5, 11):
                px[y][x] = (20, 32, 34, 255)
        for y in (5, 6, 8, 9, 10):
            for x in range(6, 10):
                px[y][x] = accent
    elif "gearbox" in bid or "gearshift" in bid or "transmission" in bid or "encased_cog" in bid:
        for i in range(3, 13):
            px[i][i] = shade(trim, 20)
            px[i][15 - i] = shade(trim, 20)
        for y in range(6, 10):
            for x in range(6, 10):
                px[y][x] = accent
    elif "encased_shaft" in bid:
        for y in range(5, 11):
            for x in range(5, 11):
                px[y][x] = shade(trim, 28 if (x in (6, 9) or y in (6, 9)) else -10)
    elif bid == "smart_vault" and role == "side":
        for x in range(3, 13):
            px[7][x] = trim
            px[8][x] = shade(trim, -24)
        px[6][7] = accent
        px[6][8] = accent
    elif bid == "camera":
        for y in range(5, 11):
            for x in range(5, 11):
                dx, dy = abs(x - 7.5), abs(y - 7.5)
                if dx * dx + dy * dy <= 7.0:
                    px[y][x] = (46, 184, 224, 255) if dx + dy <= 2.5 else (18, 28, 36, 255)
    elif bid in ("double_button", "copycat_double_button"):
        for y in range(4, 12):
            px[y][7] = (28, 30, 34, 255)
            px[y][8] = (28, 30, 34, 255)
        for x in (4, 5, 10, 11):
            px[7][x] = accent
            px[8][x] = accent
    elif bid == "analogue_joystick" and role == "lever":
        px = [[(0, 0, 0, 0) for _ in range(16)] for _ in range(16)]
        for y in range(5, 15):
            px[y][7] = shade(base, 10)
            px[y][8] = shade(base, -10)
        for y in range(3, 7):
            for x in range(6, 10):
                px[y][x] = accent
    elif role == "side" and bid in ("thruster", "fuel_oxidizer", "alternator", "industrial_motor"):
        for y in (5, 7, 9, 11):
            for x in range(3, 13):
                px[y][x] = shade(accent, -30) if y in (7, 9) else shade(base, -26)
    elif role == "top" and ("ship_" in bid or "navigation" in bid or "advanced_contraption" in bid):
        for y in range(4, 12):
            for x in range(4, 12):
                px[y][x] = (22, 34, 46, 255)
        for i in range(5, 11):
            px[i][7] = accent
            px[7][i] = accent

    return px


def item_palette(iid: str) -> tuple[RGBA, RGBA, RGBA]:
    if "smelting" in iid:
        return ((186, 86, 46, 255), (242, 166, 62, 255), (255, 224, 120, 255))
    if "smoking" in iid:
        return ((96, 84, 72, 255), (156, 146, 136, 255), (218, 214, 206, 255))
    if "haunting" in iid:
        return ((62, 92, 108, 255), (84, 208, 214, 255), (186, 248, 252, 255))
    if "propulsion_upgrade" in iid:
        if iid.endswith("t1"):
            return ((184, 106, 68, 255), (232, 164, 112, 255), (255, 218, 162, 255))
        if iid.endswith("t2"):
            return ((136, 144, 156, 255), (204, 212, 224, 255), (120, 220, 255, 255))
        if iid.endswith("t3"):
            return ((198, 156, 48, 255), (248, 216, 86, 255), (255, 246, 178, 255))
        return ((68, 56, 82, 255), (144, 112, 186, 255), (242, 176, 255, 255))
    if "oxidized_creative" in iid:
        return ((126, 64, 182, 255), (212, 124, 248, 255), (255, 224, 255, 255))
    if "scorching" in iid:
        return ((166, 46, 24, 255), (246, 118, 38, 255), (255, 222, 94, 255))
    if "oxidized_solid_fuel" in iid:
        return ((48, 54, 62, 255), (78, 176, 198, 255), (146, 232, 246, 255))
    if "blackstone" in iid:
        return ((46, 44, 54, 255), (86, 82, 98, 255), (186, 134, 82, 255))
    if "ion_thruster" in iid:
        return ((54, 96, 136, 255), (96, 212, 252, 255), (222, 250, 255, 255))
    if "thruster" in iid:
        return ((82, 86, 98, 255), (192, 116, 68, 255), (255, 146, 52, 255))
    if "tablet" in iid or "clipboard" in iid or "schedule" in iid:
        return ((62, 72, 84, 255), (178, 184, 194, 255), (76, 222, 168, 255))
    if "goggles" in iid or "cap" in iid:
        return ((124, 84, 52, 255), (178, 134, 82, 255), (112, 214, 236, 255))
    if "staff" in iid or "launcher" in iid or "scissor_arms" in iid:
        return ((88, 96, 110, 255), (168, 122, 74, 255), (242, 188, 86, 255))
    return ((92, 102, 118, 255), (178, 136, 78, 255), (82, 218, 196, 255))


def gen_item_texture(iid: str) -> list[list[RGBA]]:
    base, trim, accent = item_palette(iid)
    seed = sum(ord(c) * (i + 1) for i, c in enumerate(iid))
    px: list[list[RGBA]] = [[(0, 0, 0, 0) for _ in range(16)] for _ in range(16)]

    # Upgrade chip shape
    if "upgrade" in iid:
        for y in range(2, 14):
            for x in range(3, 13):
                if (x in (3, 12) and y in (2, 13)):
                    continue
                if x in (3, 12) or y in (2, 13):
                    px[y][x] = shade(trim, -20)
                elif 5 <= x <= 10 and 4 <= y <= 11:
                    px[y][x] = shade(base, hash_noise(x, y, seed) // 2)
                else:
                    px[y][x] = shade(trim, hash_noise(x, y, seed) // 2)
        for y in range(6, 10):
            for x in range(6, 10):
                px[y][x] = accent
        # Gold pins at bottom
        for x in (5, 7, 9, 11):
            if x < 13:
                px[14][x] = (232, 194, 78, 255)
        return px

    # Ingot / sheet / alloy bar
    if iid in ("blackstone_alloy", "blackstone_sheet"):
        y0, y1 = (5, 11) if iid == "blackstone_alloy" else (4, 12)
        for y in range(y0, y1):
            for x in range(2, 14):
                if (x == 2 and y == y0) or (x == 13 and y == y0) or (x == 2 and y == y1 - 1) or (x == 13 and y == y1 - 1):
                    continue
                edge = y in (y0, y1 - 1) or x in (2, 13)
                px[y][x] = shade(trim if edge else base, hash_noise(x, y, seed))
        for x in range(4, 12):
            px[y0 + 1][x] = accent
        return px

    # Lens / circular mechanism / fuel core
    if iid in ("thruster_lense", "computation_mechanism", "incomplete_computation_mechanism", "oxidized_solid_fuel", "scorching_oxidized_solid_fuel", "oxidized_creative_blaze_cake"):
        for y in range(2, 14):
            for x in range(2, 14):
                dx, dy = abs(x - 7.5), abs(y - 7.5)
                d = (dx * dx + dy * dy) ** 0.5
                if 4.5 <= d <= 5.6:
                    px[y][x] = shade(trim, hash_noise(x, y, seed))
                elif d < 4.5:
                    px[y][x] = accent if d < 2.2 else shade(base, hash_noise(x, y, seed))
        return px

    # Tablet / clipboard / schedule
    if "tablet" in iid or "clipboard" in iid or "schedule" in iid:
        for y in range(2, 14):
            for x in range(3, 13):
                if x in (3, 12) or y in (2, 13):
                    px[y][x] = shade(base, -18)
                elif 5 <= x <= 10 and 4 <= y <= 11:
                    px[y][x] = shade(accent, -50) if (y % 2 == 0 and x < 10) else (22, 34, 40, 255)
                else:
                    px[y][x] = shade(trim, hash_noise(x, y, seed))
        return px

    # Default clean-room gadget icon (compact diagonal tool/module)
    for y in range(2, 14):
        for x in range(2, 14):
            if abs((x - 7.5) + (y - 7.5)) <= 3.0 and abs((x - 7.5) - (y - 7.5)) <= 6.2:
                edge = abs((x - 7.5) + (y - 7.5)) >= 2.0
                px[y][x] = shade(trim if edge else base, hash_noise(x, y, seed))
    for y in range(6, 10):
        for x in range(6, 10):
            px[y][x] = accent
    return px


# --- Blockstate / model builders matching MC 26.4.1 templates exactly ---

def box_model(textures: dict[str, str], frm: list[float], to: list[float], tex_ref: str = "#all") -> dict[str, object]:
    return {
        "textures": textures,
        "elements": [
            {
                "from": frm,
                "to": to,
                "faces": {
                    face: {"texture": tex_ref}
                    for face in ("down", "up", "north", "south", "west", "east")
                },
            }
        ],
    }


def lever_blockstate(base_model: str, on_model: str) -> dict[str, object]:
    rot = {
        ("ceiling", "east"): {"x": 180, "y": 270},
        ("ceiling", "north"): {"x": 180, "y": 180},
        ("ceiling", "south"): {"x": 180},
        ("ceiling", "west"): {"x": 180, "y": 90},
        ("floor", "east"): {"y": 90},
        ("floor", "north"): {},
        ("floor", "south"): {"y": 180},
        ("floor", "west"): {"y": 270},
        ("wall", "east"): {"x": 90, "y": 90},
        ("wall", "north"): {"x": 90},
        ("wall", "south"): {"x": 90, "y": 180},
        ("wall", "west"): {"x": 90, "y": 270},
    }
    variants: dict[str, object] = {}
    for (face, facing), r in sorted(rot.items()):
        v_off: dict[str, object] = {"model": on_model, **r}
        v_on: dict[str, object] = {"model": base_model, **r}
        variants[f"face={face},facing={facing},powered=false"] = v_off
        variants[f"face={face},facing={facing},powered=true"] = v_on
    return {"variants": variants}


def button_blockstate(btn_model: str, pressed_model: str) -> dict[str, object]:
    rot = {
        ("ceiling", "east"): {"x": 180, "y": 270},
        ("ceiling", "north"): {"x": 180, "y": 180},
        ("ceiling", "south"): {"x": 180},
        ("ceiling", "west"): {"x": 180, "y": 90},
        ("floor", "east"): {"y": 90},
        ("floor", "north"): {},
        ("floor", "south"): {"y": 180},
        ("floor", "west"): {"y": 270},
        ("wall", "east"): {"uvlock": True, "x": 90, "y": 90},
        ("wall", "north"): {"uvlock": True, "x": 90},
        ("wall", "south"): {"uvlock": True, "x": 90, "y": 180},
        ("wall", "west"): {"uvlock": True, "x": 90, "y": 270},
    }
    variants: dict[str, object] = {}
    for (face, facing), r in sorted(rot.items()):
        variants[f"face={face},facing={facing},powered=false"] = {"model": btn_model, **r}
        variants[f"face={face},facing={facing},powered=true"] = {"model": pressed_model, **r}
    return {"variants": variants}


def bars_blockstate(bid: str) -> dict[str, object]:
    m = lambda suf: f"{NS}:block/{bid}_{suf}"
    return {
        "multipart": [
            {"apply": {"model": m("post_ends")}},
            {"apply": {"model": m("post")}, "when": {"east": "false", "north": "false", "south": "false", "west": "false"}},
            {"apply": {"model": m("cap")}, "when": {"east": "false", "north": "true", "south": "false", "west": "false"}},
            {"apply": {"model": m("cap"), "y": 90}, "when": {"east": "true", "north": "false", "south": "false", "west": "false"}},
            {"apply": {"model": m("cap_alt")}, "when": {"east": "false", "north": "false", "south": "true", "west": "false"}},
            {"apply": {"model": m("cap_alt"), "y": 90}, "when": {"east": "false", "north": "false", "south": "false", "west": "true"}},
            {"apply": {"model": m("side")}, "when": {"north": "true"}},
            {"apply": {"model": m("side"), "y": 90}, "when": {"east": "true"}},
            {"apply": {"model": m("side_alt")}, "when": {"south": "true"}},
            {"apply": {"model": m("side_alt"), "y": 90}, "when": {"west": "true"}},
        ]
    }


def chain_blockstate(bid: str) -> dict[str, object]:
    m = f"{NS}:block/{bid}"
    return {
        "variants": {
            "axis=x": {"model": m, "x": 90, "y": 90},
            "axis=y": {"model": m},
            "axis=z": {"model": m, "x": 90},
        }
    }


def detector_blockstate(bid: str) -> dict[str, object]:
    return {
        "variants": {
            "inverted=false": {"model": f"{NS}:block/{bid}"},
            "inverted=true": {"model": f"{NS}:block/{bid}_inverted"},
        }
    }


def build_recipes() -> dict[str, dict[str, object]]:
    def shaped(pattern: list[str], key: dict[str, str], result: str, count: int = 1) -> dict[str, object]:
        return {
            "type": "minecraft:crafting_shaped",
            "pattern": pattern,
            "key": key,
            "result": {"id": result, "count": count},
        }

    def shapeless(ingredients: list[str], result: str, count: int = 1) -> dict[str, object]:
        return {
            "type": "minecraft:crafting_shapeless",
            "ingredients": ingredients,
            "result": {"id": result, "count": count},
        }

    s = lambda name: f"{NS}:{name}"
    return {
        # Materials & Core Components
        "blackstone_alloy": shapeless(["minecraft:blackstone", "minecraft:iron_ingot"], s("blackstone_alloy"), 2),
        "blackstone_alloy_block": shaped(["AAA", "AAA", "AAA"], {"A": s("blackstone_alloy")}, s("blackstone_alloy_block")),
        "blackstone_sheet": shapeless([s("blackstone_alloy"), s("blackstone_alloy")], s("blackstone_sheet"), 2),
        "blackstone_casing": shaped(["BSB", "SPS", "BSB"], {"B": s("blackstone_alloy"), "S": s("blackstone_sheet"), "P": "minecraft:polished_blackstone"}, s("blackstone_casing"), 2),
        "blackstone_encased_shaft": shapeless([s("blackstone_casing"), "minecraft:iron_bars"], s("blackstone_encased_shaft")),
        "blackstone_encased_cogwheel": shapeless([s("blackstone_casing"), s("ratchet_cogwheel")], s("blackstone_encased_cogwheel")),
        "blackstone_encased_large_cogwheel": shapeless([s("blackstone_casing"), s("large_ratchet_cogwheel")], s("blackstone_encased_large_cogwheel")),
        "computation_mechanism": shaped([" R ", "GCG", " R "], {"R": "minecraft:redstone", "G": "minecraft:gold_ingot", "C": "minecraft:copper_ingot"}, s("computation_mechanism")),
        "incomplete_computation_mechanism": shaped([" R ", " C ", " R "], {"R": "minecraft:redstone", "C": "minecraft:copper_ingot"}, s("incomplete_computation_mechanism")),
        # Propulsion
        "thruster": shaped(["BBB", "CFC", "I I"], {"B": s("blackstone_alloy"), "C": "minecraft:copper_ingot", "F": "minecraft:furnace", "I": "minecraft:iron_ingot"}, s("thruster")),
        "small_thruster": shaped([" C ", "BTB", " I "], {"C": "minecraft:copper_ingot", "B": s("blackstone_sheet"), "T": s("thruster"), "I": "minecraft:iron_nugget"}, s("small_thruster")),
        "ion_thruster": shaped([" G ", "CTC", " E "], {"G": "minecraft:glass", "C": "minecraft:copper_block", "T": s("thruster"), "E": "minecraft:ender_pearl"}, s("ion_thruster")),
        "rcs_thruster": shaped([" C ", "IFI", " B "], {"C": "minecraft:copper_ingot", "I": "minecraft:iron_ingot", "F": "minecraft:dispenser", "B": s("blackstone_alloy")}, s("rcs_thruster"), 2),
        "fuel_oxidizer": shaped(["CIC", "BFB", "CCC"], {"C": "minecraft:copper_ingot", "I": "minecraft:iron_block", "B": s("blackstone_alloy"), "F": "minecraft:blast_furnace"}, s("fuel_oxidizer")),
        "thruster_lense": shaped([" C ", "GAG", " C "], {"C": "minecraft:copper_ingot", "G": "minecraft:glass_pane", "A": "minecraft:amethyst_shard"}, s("thruster_lense")),
        # Fuels
        "oxidized_solid_fuel": shapeless(["minecraft:coal", "minecraft:blaze_powder"], s("oxidized_solid_fuel"), 2),
        "scorching_oxidized_solid_fuel": shapeless([s("oxidized_solid_fuel"), "minecraft:blaze_powder"], s("scorching_oxidized_solid_fuel")),
        # Propulsion upgrades
        "propulsion_upgrade_t1": shaped([" C ", "CMC", " C "], {"C": "minecraft:copper_ingot", "M": s("computation_mechanism")}, s("propulsion_upgrade_t1")),
        "propulsion_upgrade_t2": shaped([" I ", "IUI", " I "], {"I": "minecraft:iron_ingot", "U": s("propulsion_upgrade_t1")}, s("propulsion_upgrade_t2")),
        "propulsion_upgrade_t3": shaped([" G ", "GUG", " G "], {"G": "minecraft:gold_ingot", "U": s("propulsion_upgrade_t2")}, s("propulsion_upgrade_t3")),
        "propulsion_upgrade_t4": shaped([" N ", "NUN", " N "], {"N": "minecraft:netherite_ingot", "U": s("propulsion_upgrade_t3")}, s("propulsion_upgrade_t4")),
        # Processing upgrades
        "processing_upgrade_smelting_t1": shaped([" F ", "FMF", " F "], {"F": "minecraft:blaze_powder", "M": s("computation_mechanism")}, s("processing_upgrade_smelting_t1")),
        "processing_upgrade_smelting_t2": shaped([" F ", "FUF", " F "], {"F": "minecraft:blaze_powder", "U": s("processing_upgrade_smelting_t1")}, s("processing_upgrade_smelting_t2")),
        "processing_upgrade_smelting_t3": shaped([" F ", "FUF", " F "], {"F": "minecraft:blaze_rod", "U": s("processing_upgrade_smelting_t2")}, s("processing_upgrade_smelting_t3")),
        "processing_upgrade_smelting_t4": shaped([" F ", "FUF", " F "], {"F": "minecraft:nether_star", "U": s("processing_upgrade_smelting_t3")}, s("processing_upgrade_smelting_t4")),
        "processing_upgrade_smoking_t1": shaped([" F ", "FMF", " F "], {"F": "minecraft:charcoal", "M": s("computation_mechanism")}, s("processing_upgrade_smoking_t1")),
        "processing_upgrade_smoking_t2": shaped([" F ", "FUF", " F "], {"F": "minecraft:coal", "U": s("processing_upgrade_smoking_t1")}, s("processing_upgrade_smoking_t2")),
        "processing_upgrade_smoking_t3": shaped([" F ", "FUF", " F "], {"F": "minecraft:dried_kelp", "U": s("processing_upgrade_smoking_t2")}, s("processing_upgrade_smoking_t3")),
        "processing_upgrade_smoking_t4": shaped([" F ", "FUF", " F "], {"F": "minecraft:magma_cream", "U": s("processing_upgrade_smoking_t3")}, s("processing_upgrade_smoking_t4")),
        "processing_upgrade_haunting_t1": shaped([" F ", "FMF", " F "], {"F": "minecraft:soul_sand", "M": s("computation_mechanism")}, s("processing_upgrade_haunting_t1")),
        "processing_upgrade_haunting_t2": shaped([" F ", "FUF", " F "], {"F": "minecraft:soul_soil", "U": s("processing_upgrade_haunting_t1")}, s("processing_upgrade_haunting_t2")),
        "processing_upgrade_haunting_t3": shaped([" F ", "FUF", " F "], {"F": "minecraft:ghast_tear", "U": s("processing_upgrade_haunting_t2")}, s("processing_upgrade_haunting_t3")),
        "processing_upgrade_haunting_t4": shaped([" F ", "FUF", " F "], {"F": "minecraft:echo_shard", "U": s("processing_upgrade_haunting_t3")}, s("processing_upgrade_haunting_t4")),
        # Power & Storage
        "alternator": shaped(["CCC", "IRI", "BBB"], {"C": "minecraft:copper_ingot", "I": "minecraft:iron_ingot", "R": "minecraft:redstone_block", "B": s("blackstone_alloy")}, s("alternator")),
        "industrial_motor": shaped(["BBB", "IMI", "CCC"], {"B": s("blackstone_alloy"), "I": "minecraft:iron_ingot", "M": s("computation_mechanism"), "C": "minecraft:copper_ingot"}, s("industrial_motor")),
        "smart_battery": shaped(["CRC", "IBI", "CRC"], {"C": "minecraft:copper_block", "R": "minecraft:redstone_block", "I": "minecraft:iron_ingot", "B": s("blackstone_alloy")}, s("smart_battery")),
        "smart_tank": shaped(["CGC", "G G", "CGC"], {"C": "minecraft:copper_ingot", "G": "minecraft:glass"}, s("smart_tank")),
        "smart_vault": shaped(["BBB", "BGB", "BBB"], {"B": s("blackstone_alloy"), "G": "minecraft:barrel"}, s("smart_vault")),
        "andesite_cable": shaped(["C", "I", "C"], {"C": "minecraft:copper_ingot", "I": "minecraft:iron_nugget"}, s("andesite_cable"), 4),
        # Bearings & Kinetics
        "thruster_bearing": shaped([" B ", "CPC", " B "], {"B": s("blackstone_alloy"), "C": "minecraft:copper_ingot", "P": "minecraft:piston"}, s("thruster_bearing")),
        "aileron_bearing": shaped([" I ", "CPC", " I "], {"I": "minecraft:iron_ingot", "C": "minecraft:copper_ingot", "P": "minecraft:piston"}, s("aileron_bearing")),
        "vector_bearing": shaped([" G ", "CPC", " B "], {"G": "minecraft:gold_ingot", "C": "minecraft:copper_ingot", "P": "minecraft:piston", "B": s("blackstone_alloy")}, s("vector_bearing")),
        "bidirectional_gearbox": shaped([" I ", "IMI", " I "], {"I": "minecraft:iron_ingot", "M": s("blackstone_casing")}, s("bidirectional_gearbox")),
        "vertical_bidirectional_gearbox": shapeless([s("bidirectional_gearbox")], s("vertical_bidirectional_gearbox")),
        "variable_transmission": shaped([" R ", "IMI", " R "], {"R": "minecraft:redstone", "I": "minecraft:copper_ingot", "M": s("blackstone_casing")}, s("variable_transmission")),
        "vertical_variable_transmission": shapeless([s("variable_transmission")], s("vertical_variable_transmission")),
        "bi_directional_gearshift": shaped([" R ", "GMG", " R "], {"R": "minecraft:redstone", "G": "minecraft:gold_nugget", "M": s("bidirectional_gearbox")}, s("bi_directional_gearshift")),
        "ratchet_cogwheel": shaped([" W ", "WIW", " W "], {"W": "minecraft:oak_planks", "I": "minecraft:iron_nugget"}, s("ratchet_cogwheel"), 2),
        "large_ratchet_cogwheel": shaped([" W ", "WRW", " W "], {"W": "minecraft:oak_planks", "R": s("ratchet_cogwheel")}, s("large_ratchet_cogwheel")),
        "scissor_piston": shaped(["B B", " P ", "I I"], {"B": s("blackstone_alloy"), "P": "minecraft:sticky_piston", "I": "minecraft:iron_ingot"}, s("scissor_piston")),
        "scissor_arms": shaped(["I I", " B ", "I I"], {"I": "minecraft:iron_ingot", "B": s("blackstone_sheet")}, s("scissor_arms")),
        "scissor_piston_arm": shapeless([s("scissor_arms"), "minecraft:iron_ingot"], s("scissor_piston_arm"), 2),
        "scissor_piston_link": shaped(["BI", "IB"], {"B": s("blackstone_alloy"), "I": "minecraft:iron_ingot"}, s("scissor_piston_link"), 2),
        # Control & Navigation
        "gyroscope_link": shaped([" E ", "CMC", " B "], {"E": "minecraft:ender_pearl", "C": "minecraft:copper_ingot", "M": s("computation_mechanism"), "B": s("blackstone_alloy")}, s("gyroscope_link")),
        "analogue_joystick": shaped([" S ", " R ", " B "], {"S": "minecraft:stick", "R": "minecraft:redstone", "B": s("blackstone_alloy")}, s("analogue_joystick")),
        "analogue_contraption_controller": shaped([" G ", "CMC", "PPP"], {"G": "minecraft:gold_ingot", "C": "minecraft:copper_ingot", "M": s("computation_mechanism"), "P": "minecraft:oak_planks"}, s("analogue_contraption_controller")),
        "advanced_contraption_controller": shaped(["BGB", "CMC", "BRB"], {"B": s("blackstone_alloy"), "G": "minecraft:glass_pane", "C": s("computation_mechanism"), "M": "minecraft:redstone_block", "R": "minecraft:copper_ingot"}, s("advanced_contraption_controller")),
        "advanced_navigation_table": shaped(["M M", "PPP", "C C"], {"M": "minecraft:map", "P": "minecraft:oak_planks", "C": "minecraft:copper_ingot"}, s("advanced_navigation_table")),
        "ship_control_module": shaped([" B ", "RMR", " B "], {"B": s("blackstone_alloy"), "R": "minecraft:redstone", "M": s("computation_mechanism")}, s("ship_control_module")),
        "ship_coupler": shaped([" I ", "BEB", " I "], {"I": "minecraft:iron_ingot", "B": s("blackstone_alloy"), "E": "minecraft:iron_chain"}, s("ship_coupler")),
        "ship_dock": shaped(["BBB", "ICI", "BBB"], {"B": s("blackstone_alloy"), "I": "minecraft:iron_ingot", "C": s("ship_coupler")}, s("ship_dock")),
        "shipping_manifest": shaped([" P ", "PCP", " B "], {"P": "minecraft:paper", "C": "minecraft:copper_ingot", "B": "minecraft:oak_planks"}, s("shipping_manifest")),
        # Displays & Utility
        "acc_display_panel": shaped(["GGG", "BMB", "GGG"], {"G": "minecraft:black_stained_glass_pane", "B": s("blackstone_sheet"), "M": s("computation_mechanism")}, s("acc_display_panel"), 2),
        "acc_display": shapeless([s("acc_display_panel"), "minecraft:iron_nugget"], s("acc_display")),
        "acc_display_block": shaped(["PP", "PP"], {"P": s("acc_display_panel")}, s("acc_display_block")),
        "acc_display_half_panel": shapeless([s("acc_display_panel")], s("acc_display_half_panel"), 2),
        "acc_display_slab": shaped(["AAA"], {"A": s("acc_display_panel")}, s("acc_display_slab")),
        "universal_display_adapter": shaped(["CGC", "BMB"], {"C": "minecraft:copper_ingot", "G": "minecraft:glass_pane", "B": s("blackstone_sheet"), "M": s("computation_mechanism")}, s("universal_display_adapter")),
        "camera": shaped([" B ", "BGB", " R "], {"B": s("blackstone_sheet"), "G": "minecraft:glass_pane", "R": "minecraft:redstone"}, s("camera")),
        "claw": shaped(["I I", " I ", "B B"], {"I": "minecraft:iron_ingot", "B": s("blackstone_alloy")}, s("claw")),
        "double_button": shapeless(["minecraft:stone_button", "minecraft:stone_button"], s("double_button")),
        "copycat_double_button": shapeless([s("double_button"), "minecraft:iron_nugget"], s("copycat_double_button")),
        "entity_launcher_anchor": shaped([" I ", "B B", " I "], {"I": "minecraft:iron_ingot", "B": s("blackstone_alloy")}, s("entity_launcher_anchor")),
        "powered_zipline": shaped(["C", "I", "R"], {"C": "minecraft:copper_ingot", "I": "minecraft:iron_bars", "R": "minecraft:redstone"}, s("powered_zipline"), 2),
        "rope_knot": shaped([" S ", "SWS", " S "], {"S": "minecraft:string", "W": "minecraft:white_wool"}, s("rope_knot")),
        # Physics Gantry
        "physics_gantry_belt_wheel": shaped([" B ", "I I", " B "], {"B": s("blackstone_alloy"), "I": "minecraft:iron_ingot"}, s("physics_gantry_belt_wheel")),
        "physics_gantry_carriage": shaped(["BGB", "I I", "BBB"], {"B": s("blackstone_alloy"), "G": s("ratchet_cogwheel"), "I": "minecraft:iron_ingot"}, s("physics_gantry_carriage")),
        "physics_gantry_shaft": shaped(["I", "B", "I"], {"I": "minecraft:iron_bars", "B": s("blackstone_sheet")}, s("physics_gantry_shaft"), 2),
        # Tools & Gadgets
        "contraption_network_linker": shaped([" C ", "EPE", " B "], {"C": "minecraft:copper_ingot", "E": "minecraft:ender_pearl", "P": "minecraft:compass", "B": s("blackstone_alloy")}, s("contraption_network_linker")),
        "diagnostic_tablet": shaped(["BGB", "GMG", "BCB"], {"B": s("blackstone_alloy"), "G": "minecraft:glass_pane", "M": s("computation_mechanism"), "C": "minecraft:copper_ingot"}, s("diagnostic_tablet")),
        "entity_launcher": shaped(["B B", "ICI", " S "], {"B": s("blackstone_alloy"), "I": "minecraft:iron_ingot", "C": "minecraft:crossbow", "S": "minecraft:string"}, s("entity_launcher")),
        "configuration_clipboard": shapeless(["minecraft:paper", "minecraft:oak_planks", "minecraft:iron_nugget"], s("configuration_clipboard")),
        "physics_goggles": shaped(["GCG", "S S"], {"G": "minecraft:glass_pane", "C": "minecraft:copper_ingot", "S": "minecraft:string"}, s("physics_goggles")),
        "physics_staff": shaped(["  A", " B ", "S  "], {"A": "minecraft:amethyst_shard", "B": s("blackstone_alloy"), "S": "minecraft:breeze_rod"}, s("physics_staff")),
        "pilot_cap": shaped(["LLL", "LGL"], {"L": "minecraft:leather", "G": "minecraft:glass_pane"}, s("pilot_cap")),
        "shipping_schedule": shapeless(["minecraft:paper", "minecraft:copper_ingot"], s("shipping_schedule")),
    }


def main() -> None:
    # Clean & regenerate mod/assets (100% clean-room procedural PNGs + MC 26.4.1 JSON)
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)
    assets_dir.mkdir(parents=True, exist_ok=True)

    # Clean & regenerate mod/data
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    data_dir.mkdir(parents=True, exist_ok=True)

    pickaxe_tags: list[str] = []
    iron_tags: list[str] = []
    axe_tags: list[str] = []
    atlas_sources: list[dict[str, str]] = []
    lang: dict[str, str] = {
        f"itemGroup.{NS}.main": "Create Gadgets & Gizmos",
    }
    creative_items: list[str] = []

    def add_tex(rel_id: str, pixels: list[list[RGBA]]) -> str:
        # rel_id like "block/thruster" or "item/small_thruster"
        out = assets_dir / NS / "textures" / f"{rel_id}.png"
        write_png(out, 16, 16, pixels)
        full = f"{NS}:{rel_id}"
        atlas_sources.append({"type": "minecraft:single", "resource": full})
        return full

    for bid, tpl, hard, res, sounds, req_tool, occludes, needs_iron, _mass, shape in BLOCKS:
        # Data: block declaration
        write_json(
            data_dir / NS / "horizon" / "block" / f"{bid}.json",
            {
                "template": tpl,
                "item": True,
                "properties": {
                    "hardness": hard,
                    "explosion_resistance": res,
                    "sounds": sounds,
                    "requires_tool": req_tool,
                    "occludes": occludes,
                },
            },
        )
        # Data: MC 26.4.1 loot table (singular condition: {type: ...}, int rolls, no bonus_rolls)
        write_json(
            data_dir / NS / "loot_table" / "blocks" / f"{bid}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [
                            {"type": "minecraft:item", "name": f"{NS}:{bid}"}
                        ],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{bid}",
            },
        )
        if req_tool:
            pickaxe_tags.append(f"{NS}:{bid}")
        if needs_iron:
            iron_tags.append(f"{NS}:{bid}")
        if bid in AXE_MINEABLE:
            axe_tags.append(f"{NS}:{bid}")

        lang[f"block.{NS}.{bid}"] = pretty_name(bid)
        creative_items.append(f"{NS}:{bid}")

        # Assets: blockstates, models, textures, item def
        use_gen_item_tex = shape in ("chain", "bars", "lever", "button")
        if shape == "cube_all":
            tex = add_tex(f"block/{bid}", gen_block_texture(bid, "all", shape))
            write_json(
                assets_dir / NS / "models" / "block" / f"{bid}.json",
                {"parent": "minecraft:block/cube_all", "textures": {"all": tex}},
            )
            write_json(
                assets_dir / NS / "blockstates" / f"{bid}.json",
                {"variants": {"": {"model": f"{NS}:block/{bid}"}}},
            )
        elif shape == "cube_bt":
            side = add_tex(f"block/{bid}_side", gen_block_texture(bid, "side", shape))
            top = add_tex(f"block/{bid}_top", gen_block_texture(bid, "top", shape))
            bot = add_tex(f"block/{bid}_bottom", gen_block_texture(bid, "bottom", shape))
            write_json(
                assets_dir / NS / "models" / "block" / f"{bid}.json",
                {
                    "parent": "minecraft:block/cube_bottom_top",
                    "textures": {"side": side, "top": top, "bottom": bot},
                },
            )
            write_json(
                assets_dir / NS / "blockstates" / f"{bid}.json",
                {"variants": {"": {"model": f"{NS}:block/{bid}"}}},
            )
        elif shape == "chain":
            tex = add_tex(f"block/{bid}", gen_block_texture(bid, "all", shape))
            write_json(
                assets_dir / NS / "models" / "block" / f"{bid}.json",
                {"parent": "minecraft:block/template_chain", "textures": {"texture": tex}},
            )
            write_json(assets_dir / NS / "blockstates" / f"{bid}.json", chain_blockstate(bid))
        elif shape == "bars":
            tex = add_tex(f"block/{bid}", gen_block_texture(bid, "all", shape))
            for suf in ("post_ends", "post", "cap", "cap_alt", "side", "side_alt"):
                write_json(
                    assets_dir / NS / "models" / "block" / f"{bid}_{suf}.json",
                    {
                        "parent": f"minecraft:block/template_bars_{suf}",
                        "textures": {"bars": tex, "edge": tex},
                    },
                )
            write_json(assets_dir / NS / "blockstates" / f"{bid}.json", bars_blockstate(bid))
        elif shape == "lever":
            base_tex = add_tex(f"block/{bid}_base", gen_block_texture(bid, "side", "cube_all"))
            stick_tex = add_tex(f"block/{bid}_stick", gen_block_texture(bid, "lever", "lever"))
            write_json(
                assets_dir / NS / "models" / "block" / f"{bid}.json",
                {
                    "parent": "minecraft:block/lever",
                    "textures": {"particle": base_tex, "base": base_tex, "lever": stick_tex},
                },
            )
            write_json(
                assets_dir / NS / "models" / "block" / f"{bid}_on.json",
                {
                    "parent": "minecraft:block/lever_on",
                    "textures": {"particle": base_tex, "base": base_tex, "lever": stick_tex},
                },
            )
            write_json(
                assets_dir / NS / "blockstates" / f"{bid}.json",
                lever_blockstate(f"{NS}:block/{bid}", f"{NS}:block/{bid}_on"),
            )
        elif shape == "button":
            tex = add_tex(f"block/{bid}", gen_block_texture(bid, "side", "button"))
            write_json(
                assets_dir / NS / "models" / "block" / f"{bid}.json",
                {"parent": "minecraft:block/button", "textures": {"texture": tex}},
            )
            write_json(
                assets_dir / NS / "models" / "block" / f"{bid}_pressed.json",
                {"parent": "minecraft:block/button_pressed", "textures": {"texture": tex}},
            )
            write_json(
                assets_dir / NS / "blockstates" / f"{bid}.json",
                button_blockstate(f"{NS}:block/{bid}", f"{NS}:block/{bid}_pressed"),
            )
        elif shape == "detector":
            side = add_tex(f"block/{bid}_side", gen_block_texture(bid, "side", "detector"))
            top = add_tex(f"block/{bid}_top", gen_block_texture(bid, "top", "detector"))
            top_inv = add_tex(f"block/{bid}_top_inverted", gen_block_texture(bid, "top_inverted", "detector"))
            write_json(
                assets_dir / NS / "models" / "block" / f"{bid}.json",
                {"parent": "minecraft:block/template_daylight_detector", "textures": {"top": top, "side": side}},
            )
            write_json(
                assets_dir / NS / "models" / "block" / f"{bid}_inverted.json",
                {"parent": "minecraft:block/template_daylight_detector", "textures": {"top": top_inv, "side": side}},
            )
            write_json(assets_dir / NS / "blockstates" / f"{bid}.json", detector_blockstate(bid))
        else:
            # Custom clean-room element shapes for non-full-cube blocks (occludes=False)
            tex = add_tex(f"block/{bid}", gen_block_texture(bid, "side", shape))
            boxes = {
                "slab": ([0, 0, 0], [16, 8, 16]),
                "panel": ([0, 0, 13], [16, 16, 16]),
                "half_panel": ([0, 0, 13], [16, 8, 16]),
                "board": ([0, 0, 12], [16, 16, 16]),
                "nozzle": ([3, 3, 3], [13, 13, 15]),
                "camera": ([4, 4, 3], [12, 12, 13]),
                "claw": ([3, 0, 3], [13, 14, 13]),
                "adapter": ([4, 4, 4], [12, 12, 12]),
                "anchor": ([4, 0, 4], [12, 12, 12]),
                "knot": ([5, 5, 5], [11, 11, 11]),
                "cog_small": ([2, 6, 2], [14, 10, 14]),
                "cog_large": ([0, 6, 0], [16, 10, 16]),
                "console": ([1, 0, 1], [15, 13, 15]),
            }
            frm, to = boxes[shape]
            write_json(
                assets_dir / NS / "models" / "block" / f"{bid}.json",
                box_model({"particle": tex, "all": tex}, frm, to),
            )
            write_json(
                assets_dir / NS / "blockstates" / f"{bid}.json",
                {"variants": {"": {"model": f"{NS}:block/{bid}"}}},
            )

        # Item model & MC 26.4.1 items/*.json definition
        if use_gen_item_tex:
            itex = add_tex(f"item/{bid}", gen_block_texture(bid, "side", shape))
            write_json(
                assets_dir / NS / "models" / "item" / f"{bid}.json",
                {"parent": "minecraft:item/generated", "textures": {"layer0": itex}},
            )
        else:
            write_json(
                assets_dir / NS / "models" / "item" / f"{bid}.json",
                {"parent": f"{NS}:block/{bid}"},
            )
        write_json(
            assets_dir / NS / "items" / f"{bid}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{bid}"}},
        )

    # Standalone items
    for iid, tpl in ITEMS:
        write_json(
            data_dir / NS / "horizon" / "item" / f"{iid}.json",
            {"template": tpl},
        )
        lang[f"item.{NS}.{iid}"] = pretty_name(iid)
        creative_items.append(f"{NS}:{iid}")
        itex = add_tex(f"item/{iid}", gen_item_texture(iid))
        write_json(
            assets_dir / NS / "models" / "item" / f"{iid}.json",
            {"parent": "minecraft:item/generated", "textures": {"layer0": itex}},
        )
        write_json(
            assets_dir / NS / "items" / f"{iid}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{iid}"}},
        )

    # Block sprite atlas (Horizon / MC 26.4.1)
    write_json(
        assets_dir / "minecraft" / "atlases" / "blocks.json",
        {"sources": atlas_sources},
    )

    # Clean-room English lang
    write_json(assets_dir / NS / "lang" / "en_us.json", lang)

    # Creative tab
    write_json(
        data_dir / NS / "horizon" / "creative_tab" / "main.json",
        {
            "title": f"itemGroup.{NS}.main",
            "icon": f"{NS}:thruster",
            "items": creative_items,
        },
    )

    # Vanilla mining tags
    write_json(
        data_dir / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": sorted(pickaxe_tags)},
    )
    write_json(
        data_dir / "minecraft" / "tags" / "block" / "needs_iron_tool.json",
        {"replace": False, "values": sorted(iron_tags)},
    )
    write_json(
        data_dir / "minecraft" / "tags" / "block" / "mineable" / "axe.json",
        {"replace": False, "values": sorted(axe_tags)},
    )

    # Clean-room vanilla-compatible recipes
    recipes = build_recipes()
    for rname, rdata in recipes.items():
        write_json(data_dir / NS / "recipe" / f"{rname}.json", rdata)

    print(
        f"[ARR clean-room] Generated {len(BLOCKS)} blocks, {len(ITEMS)} standalone items "
        f"({len(BLOCKS) + len(ITEMS)} total item defs), {len(BLOCKS)} MC 26.4.1 loot tables, "
        f"{len(recipes)} recipes, {len(atlas_sources)} procedural textures, 1 creative tab under '{NS}'. "
        "Zero ARR assets copied."
    )


if __name__ == "__main__":
    main()
