#!/usr/bin/env python3
"""Generate clean-room mod/assets and mod/data for reliquified_artifacts.

Asset policy: CLEAN_ROOM_ORIGINAL
Strictly NO textures, models, sounds, or lang files are copied from the upstream jar.
Instead, this script generates:
  - Horizon 26.4.1 item declaration for `reliquified_artifacts:mimi_dust`
  - Horizon 26.4.1 shaped crafting recipe for `reliquified_artifacts:mimi_dust`
  - Optional-ref item tags (`mimic_loot`, `mimificable`, `anglers_hat_valuables`)
  - Clean-room procedural 16x16 RGBA texture + 26.4.1 item definition/model + en_us lang
"""
from __future__ import annotations

import json
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "reliquified_artifacts"

ARTIFACT_IDS = [
    "artifacts:umbrella",
    "artifacts:plastic_drinking_hat",
    "artifacts:whoopee_cushion",
    "artifacts:novelty_drinking_hat",
    "artifacts:snorkel",
    "artifacts:night_vision_goggles",
    "artifacts:villager_hat",
    "artifacts:superstitious_hat",
    "artifacts:cowboy_hat",
    "artifacts:anglers_hat",
    "artifacts:lucky_scarf",
    "artifacts:scarf_of_invisibility",
    "artifacts:cross_necklace",
    "artifacts:panic_necklace",
    "artifacts:shock_pendant",
    "artifacts:flame_pendant",
    "artifacts:thorn_pendant",
    "artifacts:charm_of_sinking",
    "artifacts:charm_of_shrinking",
    "artifacts:cloud_in_a_bottle",
    "artifacts:obsidian_skull",
    "artifacts:antidote_vessel",
    "artifacts:universal_attractor",
    "artifacts:crystal_heart",
    "artifacts:helium_flamingo",
    "artifacts:chorus_totem",
    "artifacts:warp_drive",
    "artifacts:digging_claws",
    "artifacts:feral_claws",
    "artifacts:power_glove",
    "artifacts:fire_gauntlet",
    "artifacts:pocket_piston",
    "artifacts:vampiric_glove",
    "artifacts:golden_hook",
    "artifacts:onion_ring",
    "artifacts:pickaxe_heater",
    "artifacts:withered_bracelet",
    "artifacts:bunny_hoppers",
    "artifacts:kitty_slippers",
    "artifacts:running_shoes",
    "artifacts:snowshoes",
    "artifacts:steadfast_spikes",
    "artifacts:flippers",
    "artifacts:rooted_boots",
    "artifacts:everlasting_beef",
    "artifacts:eternal_steak",
    "artifacts:aqua_dashers",
    "artifacts:strider_shoes",
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write a minimal RGBA PNG using only stdlib struct + zlib."""
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type 0 (None)
        for x in range(width):
            r, g, b, a = pixels[y * width + x]
            raw.extend((r, g, b, a))

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    png = bytearray(b"\x89PNG\r\n\x1a\n")
    png.extend(chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)))
    png.extend(chunk(b"IDAT", zlib.compress(bytes(raw), level=9)))
    png.extend(chunk(b"IEND", b""))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(bytes(png))


def generate_mimi_dust_texture() -> list[tuple[int, int, int, int]]:
    """Clean-room procedural 16x16 arcane violet-magenta crystalline dust icon."""
    # Pattern: 0=transparent, 1=deep shadow, 2=mid purple, 3=bright magenta, 4=sparkle core
    grid = [
        "0000000000000000",
        "0000000400000000",
        "0000000000030000",
        "0000012000000000",
        "0000123200100000",
        "0001234321210000",
        "0012344432320000",
        "0012343433210000",
        "0001233322310000",
        "0012234322210000",
        "0012332212321000",
        "0001222112210000",
        "0000112211100000",
        "0004001100030000",
        "0000000000000000",
        "0000000000000000",
    ]
    palette = {
        "0": (0, 0, 0, 0),
        "1": (68, 22, 92, 255),
        "2": (132, 46, 172, 255),
        "3": (208, 86, 228, 255),
        "4": (250, 214, 255, 255),
    }
    pixels: list[tuple[int, int, int, int]] = []
    for row in grid:
        for ch in row:
            pixels.append(palette[ch])
    return pixels


def main() -> None:
    # 1. Horizon 26.4.1 item declaration (only our own namespace!)
    write_json(
        MOD_DIR / "data" / NS / "horizon" / "item" / "mimi_dust.json",
        {
            "template": "minecraft:glowstone_dust",
            "rarity": "epic",
        },
    )

    # 2. Shaped recipe (MC 26.4.1 string key format, no neoforge:conditions)
    write_json(
        MOD_DIR / "data" / NS / "recipe" / "mimi_dust.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "group": "relic",
            "pattern": [
                " A ",
                "BCB",
                " A ",
            ],
            "key": {
                "A": "minecraft:glowstone_dust",
                "B": "minecraft:redstone",
                "C": "minecraft:echo_shard",
            },
            "result": {
                "id": f"{NS}:mimi_dust",
                "count": 1,
            },
        },
    )

    # 3. Clean-room item tags (optional refs for unported parent mod `artifacts`)
    optional_artifacts = [{"id": aid, "required": False} for aid in ARTIFACT_IDS]
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "mimic_loot.json",
        {"replace": False, "values": optional_artifacts},
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "mimificable.json",
        {"replace": False, "values": optional_artifacts},
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "anglers_hat_valuables.json",
        {
            "replace": False,
            "values": [
                {"id": "#c:raw_materials", "required": False},
                "minecraft:amethyst_shard",
                "minecraft:echo_shard",
                "minecraft:prismarine_crystals",
                "minecraft:nautilus_shell",
                "minecraft:heart_of_the_sea",
            ],
        },
    )

    # 4. Clean-room 26.4.1 item model definition + model + procedural PNG + atlas + lang
    write_json(
        MOD_DIR / "assets" / NS / "items" / "mimi_dust.json",
        {"model": {"type": "minecraft:model", "model": f"{NS}:item/mimi_dust"}},
    )
    write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "mimi_dust.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": f"{NS}:item/mimi_dust"},
        },
    )
    write_png_rgba(
        MOD_DIR / "assets" / NS / "textures" / "item" / "mimi_dust.png",
        16,
        16,
        generate_mimi_dust_texture(),
    )
    write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {
                    "type": "minecraft:single",
                    "resource": f"{NS}:item/mimi_dust",
                }
            ]
        },
    )
    write_json(
        MOD_DIR / "assets" / NS / "lang" / "en_us.json",
        {
            f"item.{NS}.mimi_dust": "Mimi-Dust",
            f"tooltip.{NS}.mimi_dust": "Use on a chest containing relics to awaken a mimic scaled by relic count.",
            f"tooltip.{NS}.modified": "Modified by [Reliquified Artifacts]",
        },
    )

    print(f"[ARR clean-room] Generated data+assets for {NS} (0 upstream ARR files copied)")


if __name__ == "__main__":
    main()
