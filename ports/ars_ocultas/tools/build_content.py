#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data definitions for Ars Ocultas.

Asset policy: ARR_USE_JAR
- Never copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar` taking only
  `assets/ars_ocultas` (client-only passive asset layer; zero jar bytes enter the .hmod).
- Authors clean-room Horizon 26.4.1 block/menu/item-def/loot/tag/recipe declarations in mod/.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ars_ocultas-1.21.1-2.6.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MANIFEST = MOD_DIR / "horizon-mod.toml"
ASSET_POLICY = "ARR_USE_JAR"


def ensure_clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_clean_room_data() -> dict[str, int]:
    """Emit clean-room Horizon 26.4.1 data & item-definition JSON files."""
    ensure_clean_dir(MOD_DIR / "data")
    ensure_clean_dir(MOD_DIR / "assets")

    counts = {"block": 0, "menu": 0, "item_def": 0, "loot": 0, "tag": 0, "recipe": 0}

    # Horizon 26.4.1 block declaration (sounds must be a real block ID, not sound-group name)
    cc.write_json(
        MOD_DIR / "data/ars_ocultas/horizon/block/altar.json",
        {
            "template": "minecraft:stone",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:stone",
                "requires_tool": True,
            },
        },
    )
    counts["block"] += 1

    # Horizon 26.4.1 menu declaration: 27 slots (3x9), 2 integer data slots (status, source)
    cc.write_json(
        MOD_DIR / "data/ars_ocultas/horizon/menu/altar.json",
        {
            "slots": 27,
            "data_slots": 2,
        },
    )
    counts["menu"] += 1

    # Horizon 26.4.1 item model definition (did not exist in 1.21.1; resolves jar block model)
    cc.write_item_definition(MOD_DIR, "ars_ocultas", "altar", "ars_ocultas:block/altar")
    counts["item_def"] += 1

    # Clean-room block model override: upstream jar uses `minecraft:block/cube_top`,
    # which Horizon 0342a42 does not ship; `minecraft:block/cube_bottom_top` is present.
    cc.write_json(
        MOD_DIR / "assets/ars_ocultas/models/block/altar.json",
        {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {
                "top": "ars_ocultas:block/altar_top",
                "bottom": "ars_ocultas:block/altar_side",
                "side": "ars_ocultas:block/altar_side",
            },
        },
    )

    # Clean-room block atlas entries for textures referenced by jar model `ars_ocultas:block/altar`
    cc.write_json(
        MOD_DIR / "assets/minecraft/atlases/blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": "ars_ocultas:block/altar_side"},
                {"type": "minecraft:single", "resource": "ars_ocultas:block/altar_top"},
            ]
        },
    )

    # Standard self-drop block loot table (Horizon 26.4.1 schema: int rolls, no bonus_rolls,
    # singular pool-level `condition: { "type": ... }`)
    cc.write_json(
        MOD_DIR / "data/ars_ocultas/loot_table/blocks/altar.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": "ars_ocultas:altar"}],
                }
            ],
            "random_sequence": "ars_ocultas:blocks/altar",
        },
    )
    counts["loot"] += 1

    # Tool tags matching upstream mineable/pickaxe + needs_iron_tool
    cc.write_json(
        MOD_DIR / "data/minecraft/tags/block/mineable/pickaxe.json",
        {"values": ["ars_ocultas:altar"]},
    )
    cc.write_json(
        MOD_DIR / "data/minecraft/tags/block/needs_iron_tool.json",
        {"values": ["ars_ocultas:altar"]},
    )
    counts["tag"] += 2

    # Clean-room cross-mod bridge recipes (normalized to 26.4.1 `recipe/` path)
    recipes = {
        "altar": {
            "type": "ars_nouveau:enchanting_apparatus",
            "keepNbtOfReagent": False,
            "reagent": {"item": "occultism:golden_sacrificial_bowl"},
            "pedestalItems": [
                {"item": "occultism:silver_ingot"},
                {"item": "ars_nouveau:drygmy_shard"},
                {"item": "occultism:silver_ingot"},
                {"item": "ars_nouveau:sourcestone"},
                {"item": "occultism:silver_ingot"},
                {"item": "ars_nouveau:mob_jar"},
                {"item": "occultism:silver_ingot"},
                {"item": "ars_nouveau:sourcestone"},
            ],
            "result": {"id": "ars_ocultas:altar", "count": 1},
            "sourceCost": 5000,
        },
        "spirit_attuned_gem": {
            "type": "ars_nouveau:enchanting_apparatus",
            "keepNbtOfReagent": False,
            "reagent": {"item": "ars_nouveau:source_gem"},
            "pedestalItems": [
                {"item": "ars_nouveau:conjuration_essence"},
                {"item": "ars_nouveau:manipulation_essence"},
                {"item": "occultism:demons_dream_essence"},
            ],
            "result": {"id": "occultism:spirit_attuned_gem", "count": 1},
            "sourceCost": 500,
        },
        "gold_transmute": {
            "type": "ars_nouveau:imbuement",
            "input": {"item": "occultism:silver_ingot"},
            "output": {"id": "minecraft:gold_ingot", "count": 1},
            "pedestalItems": [
                {"item": "ars_nouveau:manipulation_essence"},
                {"item": "ars_nouveau:magebloom"},
                {"item": "occultism:spirit_attuned_gem"},
            ],
            "source": 2000,
        },
        "silver_transmute": {
            "type": "ars_nouveau:imbuement",
            "input": {"item": "minecraft:gold_ingot"},
            "output": {"id": "occultism:silver_ingot", "count": 1},
            "pedestalItems": [
                {"item": "ars_nouveau:manipulation_essence"},
                {"item": "occultism:demons_dream_essence"},
                {"item": "occultism:spirit_attuned_gem"},
            ],
            "source": 2000,
        },
        "craft_stabilizer_tier4": {
            "type": "occultism:ritual",
            "ritual_type": "occultism:craft",
            "activation_item": {"item": "occultism:book_of_binding_bound_marid"},
            "pentacle_id": "occultism:craft_marid",
            "duration": 240,
            "ritual_dummy": {"item": "occultism:ritual_dummy/craft_stabilizer_tier4"},
            "ingredients": [
                {"item": "occultism:storage_stabilizer_tier3"},
                {"tag": "c:storage_blocks/iesnium"},
                {"item": "minecraft:ender_eye"},
                {"item": "occultism:spirit_attuned_crystal"},
                {"item": "minecraft:end_rod"},
                {"item": "minecraft:shulker_shell"},
                {"item": "minecraft:dragon_breath"},
            ],
            "result": {"id": "occultism:storage_stabilizer_tier4", "count": 1},
        },
    }
    for name, body in recipes.items():
        cc.write_json(MOD_DIR / "data/ars_ocultas/recipe" / f"{name}.json", body)
        counts["recipe"] += 1

    return counts


def wire_use_jar() -> None:
    """Attach the player's local jar as a client-only [[jar]] asset layer if not yet listed."""
    text = MANIFEST.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        print("[ARR_USE_JAR] [[jar]] already wired in horizon-mod.toml")
        return
    if not JAR_PATH.exists():
        print(f"[ARR_USE_JAR] Source jar not found at {JAR_PATH}; skipping use-jar")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/ars_ocultas"])
    print(f"[ARR_USE_JAR] Wired local jar passive asset layer: {JAR_PATH.name}")


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    counts = write_clean_room_data()
    wire_use_jar()
    print(f"[ARR_USE_JAR] clean-room data={counts} (zero upstream assets copied)")


if __name__ == "__main__":
    main()
