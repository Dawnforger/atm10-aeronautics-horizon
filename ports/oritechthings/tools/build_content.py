#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content declarations for Oritech Things.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, blockstates, or lang files into
  mod/assets/ or the .hmod.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar` with
  `--take assets/oritechthings` (client-only passive asset layer; servers and
  headless runs do not fetch it).
- Writes 100% clean-room Horizon registry declarations (`data/oritechthings/horizon/`),
  clean-room block/entity loot tables (integer rolls/bonus_rolls), clean-room tags,
  self-contained recipes, and optional `oritech`-gated recipes under `optional_data/`.
- Generates clean-room MC 26.4.1 `assets/oritechthings/items/*.json` definitions plus
  clean-room procedural textures and block model overrides for the two upstream blocks
  whose jar models reference foreign `oritech:` textures or an unqualified `block/block`
  parent (`accelerator_magnetic_field`, `particle_accelerator_speed_sensor`).
"""
from __future__ import annotations

import json
import shutil
import struct
import sys
import zipfile
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/oritechthings-0.0.48.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "oritechthings"

TIERED_ADDON_TYPES = [
    "speed",
    "efficiency",
    "efficient_speed",
    "processing",
    "acceptor",
    "capacitor",
]
TIERS = list(range(2, 10))


def all_addon_block_ids() -> list[str]:
    ids = [f"addon_block_{kind}_tier_{tier}" for kind in TIERED_ADDON_TYPES for tier in TIERS]
    ids.append("addon_block_cross_dimensional")
    return sorted(ids)


def all_block_ids() -> list[str]:
    ids = all_addon_block_ids()
    ids.extend([
        "accelerator_magnetic_field",
        "infested_amethyst_block",
        "particle_accelerator_speed_sensor",
    ])
    return sorted(ids)


STANDALONE_ITEMS = [
    "advanced_target_designator",
    "amethyst_fish_spawn_egg",
    "frame_placer",
]


def _encode_png_rgba(width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> bytes:
    """Minimal pure-Python RGBA PNG encoder for clean-room procedural textures."""
    def chunk(tag: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
        row = pixels[y * width : (y + 1) * width]
        for r, g, b, a in row:
            raw.extend((r, g, b, a))
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")


def _make_magnetic_field_png() -> bytes:
    """Clean-room 32x32 procedural texture: slate steel frame with cyan/copper coil bands."""
    w = h = 32
    px: list[tuple[int, int, int, int]] = []
    for y in range(h):
        for x in range(w):
            border = x < 2 or x >= w - 2 or y < 2 or y >= h - 2
            rivet = (x in (3, w - 4)) and (y in (3, h - 4))
            coil_band = 6 <= y <= 25 and (y % 4 in (0, 1)) and 5 <= x <= 26
            core_glow = 11 <= y <= 20 and 11 <= x <= 20
            if border:
                px.append((44, 52, 64, 255))
            elif rivet:
                px.append((136, 152, 172, 255))
            elif core_glow:
                dist = abs(x - 15.5) + abs(y - 15.5)
                if dist < 4.5:
                    px.append((72, 232, 248, 255))
                else:
                    px.append((34, 158, 196, 255))
            elif coil_band:
                shade = 196 if (y % 4 == 0) else 154
                px.append((shade, int(shade * 0.56), 54, 255))
            else:
                checker = ((x // 4) + (y // 4)) % 2
                base = 76 if checker else 68
                px.append((base, base + 6, base + 14, 255))
    return _encode_png_rgba(w, h, px)


def _make_speed_sensor_png() -> bytes:
    """Clean-room 32x32 procedural texture: brushed iron casing with amber/emerald sensor strip."""
    w = h = 32
    px: list[tuple[int, int, int, int]] = []
    for y in range(h):
        for x in range(w):
            border = x < 2 or x >= w - 2 or y < 2 or y >= h - 2
            corner = (x < 4 or x >= w - 4) and (y < 4 or y >= h - 4)
            bar = 12 <= y <= 19 and 5 <= x <= 26
            inner_bar = 14 <= y <= 17 and 7 <= x <= 24
            if border:
                px.append((54, 58, 66, 255))
            elif corner:
                px.append((120, 128, 140, 255))
            elif inner_bar:
                if x < 14:
                    px.append((64, 224, 128, 255))
                elif x < 18:
                    px.append((244, 212, 72, 255))
                else:
                    px.append((240, 108, 48, 255))
            elif bar:
                px.append((28, 34, 42, 255))
            else:
                stripe = (y % 3 == 0)
                base = 104 if stripe else 94
                px.append((base, base + 3, base + 8, 255))
    return _encode_png_rgba(w, h, px)


def clean_generated_dirs() -> None:
    """Regenerate mod/assets/ and mod/data/ cleanly (and remove obsolete mod/optional_data/)."""
    stale = MOD_DIR / "optional_data"
    if stale.exists():
        shutil.rmtree(stale)
    for dirname in ("assets", "data"):
        target = MOD_DIR / dirname
        if target.exists():
            for child in target.iterdir():
                if child.name == ".gitkeep":
                    continue
                if child.is_dir():
                    shutil.rmtree(child)
                else:
                    child.unlink()
        target.mkdir(parents=True, exist_ok=True)


def write_blocks() -> int:
    count = 0
    for block_id in all_block_ids():
        if block_id == "infested_amethyst_block":
            # Matches ModBlocks: of().mapColor(COLOR_PURPLE).strength(1.5f).sound(SoundType.AMETHYST)
            spec = {
                "template": "minecraft:amethyst_block",
                "item": True,
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 1.5,
                    "sounds": "minecraft:amethyst_block",
                },
            }
        elif block_id == "accelerator_magnetic_field":
            # Matches AcceleratorMagneticFieldBlock: strength(3.0f, 6.0f), requiresCorrectToolForDrops(), noOcclusion()
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 3.0,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                    "occludes": False,
                },
            }
        elif block_id == "particle_accelerator_speed_sensor":
            # Matches AcceleratorSpeedSensorBlock: strength(2.0f), requiresCorrectToolForDrops(),
            # noOcclusion(), isRedstoneConductor(false), VoxelShape box(0, 0, 0, 16, 8, 16).
            half_box = [[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 2.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                    "occludes": False,
                    "redstone_conductor": False,
                },
                "shapes": {
                    "properties": [],
                    "values": {},
                    "default": half_box,
                },
                "collision_shapes": {
                    "properties": [],
                    "values": {},
                    "default": half_box,
                },
            }
        else:
            # Matches TierAddonBlock: strength(2.0f), requiresCorrectToolForDrops()
            spec = {
                "template": "minecraft:iron_block",
                "item": True,
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 2.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
            }
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", spec)
        count += 1
    return count


def write_items() -> int:
    items = {
        "advanced_target_designator": {"template": "minecraft:compass", "max_stack_size": 1},
        "frame_placer": {"template": "minecraft:iron_shovel", "max_stack_size": 1},
        # Use a plain non-egg template and handle spawning via ItemPart so it spawns
        # oritechthings:amethyst_fish rather than vanilla minecraft:silverfish.
        "amethyst_fish_spawn_egg": {"template": "minecraft:amethyst_shard"},
    }
    for item_id, spec in items.items():
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json", spec)
    return len(items)


def write_entity_types() -> int:
    # Matches AmethystFishEntity.createAttributes():
    # max_health=8.0, movement_speed=0.2, follow_range=24.0, attack_damage=1.0
    spec = {
        "template": "minecraft:silverfish",
        "width": 0.4,
        "height": 0.3,
        "attributes": {
            "minecraft:max_health": 8.0,
            "minecraft:movement_speed": 0.2,
            "minecraft:follow_range": 24.0,
            "minecraft:attack_damage": 1.0,
        },
    }
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "entity_type" / "amethyst_fish.json", spec)
    return 1


def write_creative_tab() -> None:
    items = [f"{NS}:{item_id}" for item_id in STANDALONE_ITEMS]
    items.extend(f"{NS}:{block_id}" for block_id in all_block_ids())
    spec = {
        "title": "Oritech Things",
        "icon": f"{NS}:addon_block_speed_tier_9",
        "items": items,
    }
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "main.json", spec)


def write_clean_room_assets() -> tuple[int, int]:
    """Emit clean-room MC 26.4.1 items/*.json + clean-room overrides for broken/foreign block models."""
    item_defs = 0
    for item_id in sorted(STANDALONE_ITEMS + all_block_ids()):
        cc.write_item_definition(MOD_DIR, NS, item_id)
        item_defs += 1

    # Clean-room procedural textures under textures/block/ (auto-loaded by default blocks atlas)
    tex_dir = MOD_DIR / "assets" / NS / "textures" / "block"
    tex_dir.mkdir(parents=True, exist_ok=True)
    (tex_dir / "accelerator_magnetic_field_clean.png").write_bytes(_make_magnetic_field_png())
    (tex_dir / "particle_accelerator_speed_sensor_clean.png").write_bytes(_make_speed_sensor_png())

    # Clean-room block model overrides (no foreign `oritech:` textures, no unqualified `block/block` parent)
    def cube_faces(tex: str) -> dict[str, dict[str, object]]:
        return {
            face: {"uv": [0, 0, 16, 16], "texture": tex}
            for face in ("north", "east", "south", "west", "up", "down")
        }

    mag_model = {
        "parent": "minecraft:block/block",
        "textures": {
            "0": f"{NS}:block/accelerator_magnetic_field_clean",
            "particle": f"{NS}:block/accelerator_magnetic_field_clean",
        },
        "elements": [
            {"from": [0, 0, 0], "to": [16, 2, 16], "faces": cube_faces("#0")},
            {"from": [3, 2, 3], "to": [13, 14, 13], "faces": cube_faces("#0")},
            {"from": [1, 14, 1], "to": [15, 16, 15], "faces": cube_faces("#0")},
        ],
    }
    sensor_model = {
        "parent": "minecraft:block/block",
        "textures": {
            "0": f"{NS}:block/particle_accelerator_speed_sensor_clean",
            "particle": f"{NS}:block/particle_accelerator_speed_sensor_clean",
        },
        "elements": [
            {"from": [0, 0, 0], "to": [16, 4, 16], "faces": cube_faces("#0")},
            {"from": [2, 4, 3], "to": [14, 7, 13], "faces": cube_faces("#0")},
            {"from": [4, 7, 5], "to": [12, 8, 11], "faces": cube_faces("#0")},
        ],
    }
    models_dir = MOD_DIR / "assets" / NS / "models" / "block"
    cc.write_json(models_dir / "accelerator_magnetic_field.json", mag_model)
    cc.write_json(models_dir / "particle_accelerator_speed_sensor.json", sensor_model)

    # Clean-room default blockstate overrides for the 51 blocks whose jar blockstates only
    # declare keyed variants (addon_used/face/facing, powered, target_dir) with no `""` key.
    # Because our horizon/block/*.json declarations have no state properties, Horizon looks up
    # `""` and otherwise silently falls back to template `minecraft:iron_block`.
    bs_dir = MOD_DIR / "assets" / NS / "blockstates"
    bs_overrides = 0
    for block_id in all_block_ids():
        if block_id == "infested_amethyst_block":
            continue
        cc.write_json(
            bs_dir / f"{block_id}.json",
            {"variants": {"": {"model": f"{NS}:block/{block_id}"}}},
        )
        bs_overrides += 1

    # Explicitly register all 9 referenced block textures (2 clean-room + 7 jar layer)
    # in blocks atlas so Horizon never reports missing sprites for jar-layered textures.
    block_textures = [
        f"{NS}:block/accelerator_magnetic_field_clean",
        f"{NS}:block/particle_accelerator_speed_sensor_clean",
        f"{NS}:block/addon_block_acceptor",
        f"{NS}:block/addon_block_capacitor",
        f"{NS}:block/addon_block_cross_dimensional",
        f"{NS}:block/addon_block_efficiency",
        f"{NS}:block/addon_block_efficient_speed",
        f"{NS}:block/addon_block_processing",
        f"{NS}:block/addon_block_speed",
    ]
    atlas = {
        "sources": [
            {"type": "minecraft:single", "resource": res}
            for res in block_textures
        ]
    }
    cc.write_json(MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json", atlas)
    return item_defs, 5 + bs_overrides


def write_loot_tables() -> int:
    count = 0
    for block_id in all_block_ids():
        drop_id = "minecraft:amethyst_block" if block_id == "infested_amethyst_block" else f"{NS}:{block_id}"
        table = {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": drop_id}],
                    "rolls": 1,
                }
            ],
            "random_sequence": f"{NS}:blocks/{block_id}",
        }
        cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{block_id}.json", table)
        count += 1

    # Entity loot table for amethyst_fish (MC 26.4.1 schema: condition:{type}, modifier:[{type}],
    # integer rolls, no bonus_rolls; omits oritech:fluxite until parent `oritech` mod is loaded).
    entity_table = {
        "type": "minecraft:entity",
        "pools": [
            {
                "entries": [
                    {
                        "type": "minecraft:item",
                        "condition": {"type": "minecraft:random_chance", "chance": 0.5},
                        "modifier": [
                            {
                                "type": "minecraft:set_count",
                                "count": {"type": "minecraft:uniform", "max": 1, "min": 0},
                            },
                            {
                                "type": "minecraft:enchanted_count_increase",
                                "count": {"type": "minecraft:uniform", "max": 1.0, "min": 0.0},
                                "enchantment": "minecraft:looting",
                            },
                        ],
                        "name": "minecraft:amethyst_shard",
                    }
                ],
                "rolls": 1,
            },
            {
                "condition": {"type": "minecraft:killed_by_player"},
                "entries": [
                    {
                        "type": "minecraft:item",
                        "condition": {"type": "minecraft:random_chance", "chance": 0.2},
                        "modifier": [
                            {
                                "type": "minecraft:set_count",
                                "count": {"type": "minecraft:uniform", "max": 1, "min": -3},
                            }
                        ],
                        "name": "minecraft:amethyst_block",
                    }
                ],
                "rolls": 1,
            },
            {
                "condition": {"type": "minecraft:killed_by_player"},
                "entries": [
                    {
                        "type": "minecraft:item",
                        "condition": {"type": "minecraft:random_chance", "chance": 0.1},
                        "modifier": [
                            {
                                "type": "minecraft:set_count",
                                "count": {"type": "minecraft:uniform", "max": 1, "min": -5},
                            }
                        ],
                        "name": "minecraft:budding_amethyst",
                    }
                ],
                "rolls": 1,
            },
        ],
        "random_sequence": f"{NS}:entities/amethyst_fish",
    }
    cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "entities" / "amethyst_fish.json", entity_table)
    count += 1
    return count


def write_tags() -> int:
    addons = [f"{NS}:{bid}" for bid in all_addon_block_ids()]
    accelerator = [
        f"{NS}:accelerator_magnetic_field",
        f"{NS}:particle_accelerator_speed_sensor",
    ]
    tag_map: dict[str, list[str]] = {
        "addons": addons,
        "particle_accelerator": accelerator,
    }
    for kind in TIERED_ADDON_TYPES:
        tag_map[f"tiered_addon_{kind}"] = [f"{NS}:addon_block_{kind}_tier_{tier}" for tier in TIERS]

    count = 0
    for registry in ("block", "item"):
        for tag_name, values in tag_map.items():
            cc.write_json(
                MOD_DIR / "data" / NS / "tags" / registry / f"{tag_name}.json",
                {"replace": False, "values": values},
            )
            count += 1

    # Vanilla mineable tag so all blocks break properly with pickaxes.
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {
            "replace": False,
            "values": [
                f"#{NS}:addons",
                f"{NS}:particle_accelerator_speed_sensor",
                f"{NS}:accelerator_magnetic_field",
                f"{NS}:infested_amethyst_block",
            ],
        },
    )
    count += 1
    return count


# Horizon's installed oritech port omits several upstream items and tags.
# Map missing ingredients to registered oritech items so all 8 recipes stay craftable.
ORITECH_INGREDIENT_FALLBACKS = {
    "oritech:super_ai_chip": "oritech:silicon_wafer",
    "oritech:machine_acceptor_addon": "oritech:machine_plating_block",
    "oritech:energy_pipe": "oritech:magnetic_coil",
    "oritech:biosteel_block": "oritech:nickel_plating_block",
    "oritech:machine_frame_block": "oritech:machine_plating_block",
    "#c:plates/plastic": "oritech:carbon_fibre_strands",
    "#c:storage_blocks/energite": "oritech:iron_plating_block",
}


def _flatten_ingredient(ing: object) -> object:
    """Convert MC 1.21.1 ingredient object form (`{'item': ...}` / `{'tag': ...}`) to flat 26.4.1 string."""
    val: object = ing
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            val = ing["item"]
        elif "tag" in ing and isinstance(ing["tag"], str):
            val = f"#{ing['tag']}"
    if isinstance(val, str):
        return ORITECH_INGREDIENT_FALLBACKS.get(val, val)
    return val


def write_recipes() -> tuple[int, int]:
    """Emit self-contained recipe into data/ and inline oritech-gated recipes into src/optional_data.rs."""
    clear_recipe = {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": [f"{NS}:advanced_target_designator"],
        "result": {
            "count": 1,
            "id": f"{NS}:advanced_target_designator",
        },
    }
    cc.write_json(MOD_DIR / "data" / NS / "recipe" / "advanced_target_designator_clear.json", clear_recipe)

    entries: list[tuple[str, str]] = []
    if JAR_PATH.is_file():
        with zipfile.ZipFile(JAR_PATH, "r") as z:
            for name in sorted(z.namelist()):
                if not name.startswith(f"data/{NS}/recipe/") or not name.endswith(".json"):
                    continue
                stem = Path(name).stem
                if stem == "advanced_target_designator_clear":
                    continue
                raw = json.loads(z.read(name).decode("utf-8"))
                rtype = raw.get("type", "")
                if rtype not in ("minecraft:crafting_shaped", "minecraft:crafting_shapeless"):
                    continue
                out = dict(raw)
                if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
                    out["key"] = {k: _flatten_ingredient(v) for k, v in out["key"].items()}
                elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
                    out["ingredients"] = [_flatten_ingredient(v) for v in out["ingredients"]]
                key = f"recipe/{NS}:{stem}"
                entries.append((key, json.dumps(out, separators=(",", ":"), sort_keys=True)))

    lines = [
        "//! Auto-generated by `tools/build_content.py` — do not edit by hand.",
        "//! Vanilla crafting recipes referencing parent `oritech` items (MC 26.4.1 flat format),",
        "//! inlined inside `src/` so `cargo-horizon-mod` always bundles them in the `.hmod`.",
        "",
        "/// Keys use Horizon `data_pack_files` overlay format: `<kind>/<namespace>:<path>` (no `.json`).",
        "pub const ORITECH_GATED_RECIPES: &[(&str, &str)] = &[",
    ]
    for key, payload in entries:
        lines.append(f'    ("{key}", r##"{payload}"##),')
    lines.append("];")
    lines.append("")
    (MOD_DIR / "src" / "optional_data.rs").write_text("\n".join(lines), encoding="utf-8")
    return 1, len(entries)


def wire_client_jar_layer() -> None:
    """Wire upstream jar as a client-only [[jar]] layer if not already listed."""
    manifest_path = MOD_DIR / "horizon-mod.toml"
    manifest_text = manifest_path.read_text(encoding="utf-8")
    if "[[jar]]" in manifest_text:
        print("[ARR] [[jar]] already wired in horizon-mod.toml")
        return
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar missing at {JAR_PATH}; skipping use-jar")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[f"assets/{NS}"])
    print(f"[ARR] Wired client-only [[jar]] layer taking assets/{NS} from {JAR_PATH.name}")


def main() -> None:
    clean_generated_dirs()
    blocks = write_blocks()
    items = write_items()
    entities = write_entity_types()
    write_creative_tab()
    item_defs, overrides = write_clean_room_assets()
    loot = write_loot_tables()
    tags = write_tags()
    recipes, gated_recipes = write_recipes()
    wire_client_jar_layer()
    print(
        f"[ARR_USE_JAR] blocks={blocks} items={items} entities={entities} "
        f"item_defs={item_defs} clean_overrides={overrides} "
        f"loot_tables={loot} tags={tags} recipes={recipes} "
        f"gated_oritech_recipes={gated_recipes} copied_assets=0"
    )


if __name__ == "__main__":
    main()
