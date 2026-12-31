#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 assets and data for MmmMmmMmmMmm (dummmmmmy).

Asset policy: CLEAN_ROOM_ORIGINAL (Supplementaries Team License v.1.5)
- NEVER copies upstream textures, models, sounds, or lang files from the source jar.
- Generates 100% clean-room procedural textures, 26.4.1 item model definitions,
  English localization, Horizon item/entity declarations, 26.4.1 recipe, damage types,
  and gameplay tags.
"""
from __future__ import annotations

import json
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSETS_DIR = MOD_DIR / "assets" / "dummmmmmy"
DATA_DIR = MOD_DIR / "data"


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    """Write a minimal RGBA PNG using only stdlib zlib/struct."""
    assert len(pixels) == width * height
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r, g, b, a))

    def chunk(ctype: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(ctype + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + ctype + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def generate_target_dummy_icon() -> None:
    """Clean-room 16x16 pixel-art target dummy icon."""
    palette = {
        ".": (0, 0, 0, 0),
        "O": (44, 30, 18, 255),     # dark wood outline
        "W": (140, 98, 57, 255),    # oak wood post/base
        "w": (176, 130, 82, 255),   # light wood highlight
        "S": (201, 169, 64, 255),   # straw shade
        "s": (232, 204, 96, 255),   # straw bright
        "H": (214, 180, 74, 255),   # hay head
        "R": (196, 48, 43, 255),    # bullseye red
        "C": (244, 236, 218, 255),  # bullseye cream
        "B": (106, 106, 112, 255),  # stone base slab
        "b": (144, 144, 152, 255),  # stone base light
    }
    art = [
        "......OOOO......",
        ".....OHHHHO.....",
        ".....OHsHHO.....",
        ".....OSSSSO.....",
        ".OO..OOWWOO..OO.",
        "OWwOOOsCCsOOOwwO",
        ".OOWwwCRRCwwWOO.",
        "..OOOsCRRCssOO..",
        ".....OsCCsO.....",
        ".....OSSSSO.....",
        "......OWwO......",
        "......OWWO......",
        "......OWwO......",
        "....OOWWWOOWO...",
        "...OBbbbbbbBO...",
        "...OOOOOOOOOO...",
    ]
    assert len(art) == 16 and all(len(r) == 16 for r in art)
    pixels = [palette[ch] for row in art for ch in row]
    write_png_rgba(ASSETS_DIR / "textures" / "item" / "target_dummy.png", 16, 16, pixels)


def generate_assets() -> None:
    generate_target_dummy_icon()

    # 26.4.1 item model definition
    write_json(
        ASSETS_DIR / "items" / "target_dummy.json",
        {
            "model": {
                "type": "minecraft:model",
                "model": "dummmmmmy:item/target_dummy",
            }
        },
    )

    # Item model referencing our clean-room texture
    write_json(
        ASSETS_DIR / "models" / "item" / "target_dummy.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {
                "layer0": "dummmmmmy:item/target_dummy",
            },
        },
    )

    # Block atlas entry for the item texture (all referenced textures must be atlased)
    write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "single", "resource": "dummmmmmy:item/target_dummy"},
            ]
        },
    )

    # Clean-room English localization
    write_json(
        ASSETS_DIR / "lang" / "en_us.json",
        {
            "item.dummmmmmy.target_dummy": "Target Dummy",
            "entity.dummmmmmy.target_dummy": "Target Dummy",
            "death.attack.dummmmmmy.critical": "%1$s was struck critically",
            "death.attack.dummmmmmy.true": "%1$s took true damage",
            "tag.item.dummmmmmy.aquatic_mob_heads": "Aquatic Mob Heads",
            "tag.item.dummmmmmy.arthropod_heads": "Arthropod Heads",
            "tag.item.dummmmmmy.nether_mob_heads": "Nether Mob Heads",
            "tag.item.dummmmmmy.undead_heads": "Undead Heads",
        },
    )


def generate_data() -> None:
    # Horizon item declaration (max stack size 16 matching TargetDummyItem)
    write_json(
        DATA_DIR / "dummmmmmy" / "horizon" / "item" / "target_dummy.json",
        {
            "template": "minecraft:stick",
            "max_stack_size": 16,
        },
    )

    # Horizon living entity declaration (husk does not burn in sunlight; 0.6x2.0 hitbox; silent ambient/step)
    write_json(
        DATA_DIR / "dummmmmmy" / "horizon" / "entity_type" / "target_dummy.json",
        {
            "template": "minecraft:husk",
            "width": 0.6,
            "height": 2.0,
            "experience_multiplier": 0.0,
            "allowed_in_peaceful": True,
            "attributes": {
                "minecraft:max_health": 200.0,
                "minecraft:movement_speed": 0.0,
                "minecraft:follow_range": 16.0,
                "minecraft:armor": 0.0,
                "minecraft:attack_damage": 0.0,
                "minecraft:knockback_resistance": 1.0,
            },
            "sounds": {
                "ambient": "none",
                "hurt": "minecraft:entity.armor_stand.hit",
                "death": "minecraft:entity.armor_stand.break",
                "step": "none",
            },
        },
    )

    # Horizon 26.4.1 shaped crafting recipe (flat string keys)
    write_json(
        DATA_DIR / "dummmmmmy" / "recipe" / "dummy_crafting.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "group": "dummmmmmy",
            "pattern": [
                "0",
                "1",
            ],
            "key": {
                "0": "minecraft:hay_block",
                "1": "minecraft:armor_stand",
            },
            "result": {
                "id": "dummmmmmy:target_dummy",
                "count": 1,
            },
        },
    )

    # Recipe unlock advancement (26.4.1 singular `advancement` folder)
    write_json(
        DATA_DIR / "dummmmmmy" / "advancement" / "recipes" / "dummy_crafting.json",
        {
            "parent": "minecraft:recipes/root",
            "rewards": {
                "recipes": ["dummmmmmy:dummy_crafting"],
            },
            "criteria": {
                "has_hay_block": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {
                        "items": [
                            {
                                "items": "minecraft:hay_block",
                            }
                        ]
                    },
                },
                "has_the_recipe": {
                    "trigger": "minecraft:recipe_unlocked",
                    "conditions": {
                        "recipes": ["dummmmmmy:dummy_crafting"],
                    },
                },
            },
            "requirements": [
                ["has_hay_block", "has_the_recipe"],
            ],
        },
    )

    # Damage types
    write_json(
        DATA_DIR / "dummmmmmy" / "damage_type" / "critical.json",
        {
            "exhaustion": 0.0,
            "message_id": "dummmmmmy.critical",
            "scaling": "never",
        },
    )
    write_json(
        DATA_DIR / "dummmmmmy" / "damage_type" / "true.json",
        {
            "exhaustion": 0.0,
            "message_id": "dummmmmmy.true",
            "scaling": "never",
        },
    )

    # Damage type tags (vanilla-only entries so no broken optional external refs)
    damage_tags = {
        "is_cold": ["minecraft:freeze"],
        "is_explosion": ["#minecraft:is_explosion"],
        "is_fire": [{"id": "#minecraft:is_fire", "required": False}],
        "is_thorn": [
            "minecraft:thorns",
            "minecraft:cactus",
            "minecraft:sweet_berry_bush",
            "minecraft:sting",
        ],
        "is_wither": ["minecraft:wither", "minecraft:wither_skull"],
    }
    for name, values in damage_tags.items():
        write_json(
            DATA_DIR / "dummmmmmy" / "tags" / "damage_type" / f"{name}.json",
            {"values": values},
        )

    # Item head tags for mob-type classification
    item_tags = {
        "aquatic_mob_heads": ["minecraft:turtle_helmet"],
        "arthropod_heads": ["minecraft:dragon_head"],
        "nether_mob_heads": ["minecraft:piglin_head"],
        "undead_heads": [
            "minecraft:zombie_head",
            "minecraft:skeleton_skull",
            "minecraft:wither_skeleton_skull",
        ],
    }
    for name, values in item_tags.items():
        write_json(
            DATA_DIR / "dummmmmmy" / "tags" / "item" / f"{name}.json",
            {"values": values},
        )

    # Vanilla entity type tags for underwater breathing and fall damage immunity
    for tag in ("can_breathe_under_water", "fall_damage_immune"):
        write_json(
            DATA_DIR / "minecraft" / "tags" / "entity_type" / f"{tag}.json",
            {"values": ["dummmmmmy:target_dummy"]},
        )


def main() -> None:
    generate_assets()
    generate_data()
    print("[ARR clean-room] Generated procedural assets and Horizon 26.4.1 data for dummmmmmy.")


if __name__ == "__main__":
    main()
