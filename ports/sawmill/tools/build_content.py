#!/usr/bin/env python3
"""Generate clean-room functional data and wire client-only [[jar]] layer for Universal Sawmill.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Emits only minimal clean-room recipe/loot/tag JSON matching vanilla MC 26.4.1 format and the
  26.4.1 item model definition wrapper (`assets/sawmill/items/sawmill.json`).
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar --take assets/sawmill`
  (client-only passive layer so dedicated servers / headless tests never require the jar).
"""
from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/sawmill-1.21-1.8.1-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MANIFEST = MOD_DIR / "horizon-mod.toml"
NAMESPACES = ["sawmill"]
ASSET_POLICY = "ARR_USE_JAR"


def write_clean_data() -> None:
    """Write minimal clean-room vanilla-format recipe, loot table, tag, and item wrapper."""
    # Reset generated folders cleanly (never leave stale files)
    for sub in ("data", "assets"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)

    # 1. Crafting table recipe for sawmill:sawmill (matching vanilla shaped format)
    cc.write_json(
        MOD_DIR / "data" / "sawmill" / "recipe" / "sawmill.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "building",
            "pattern": ["---", "|E|", "###"],
            "key": {
                "-": "minecraft:stick",
                "|": "#minecraft:wooden_fences",
                "E": "minecraft:iron_ingot",
                "#": "#minecraft:wooden_slabs",
            },
            "result": {"id": "sawmill:sawmill", "count": 1},
            "show_notification": True,
        },
    )

    # 2. Block loot table (MC 26.4.1 schema: int rolls, singular condition:{type}, no bonus_rolls)
    cc.write_json(
        MOD_DIR / "data" / "sawmill" / "loot_table" / "blocks" / "sawmill.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": "sawmill:sawmill"}],
                    "rolls": 1,
                }
            ],
            "random_sequence": "sawmill:blocks/sawmill",
        },
    )

    # 3. Recipe unlock advancement (MC 26.4.1 schema: plural "recipes", flat string "items")
    cc.write_json(
        MOD_DIR / "data" / "sawmill" / "advancement" / "recipes" / "sawmill.json",
        {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_slabs": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "#minecraft:wooden_slabs"}]},
                },
                "has_fences": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "#minecraft:wooden_fences"}]},
                },
                "has_sticks": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "minecraft:stick"}]},
                },
                "has_iron": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {"items": [{"items": "minecraft:iron_ingot"}]},
                },
                "has_the_recipe": {
                    "trigger": "minecraft:recipe_unlocked",
                    "conditions": {"recipes": "sawmill:sawmill"},
                },
            },
            "requirements": [
                ["has_the_recipe", "has_slabs", "has_fences", "has_sticks", "has_iron"]
            ],
            "rewards": {"recipes": ["sawmill:sawmill"]},
        },
    )

    # 4. Vanilla mineable/axe tag (merges cleanly; does not claim minecraft namespace)
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json",
        {"replace": False, "values": ["sawmill:sawmill"]},
    )

    # 5. Carpenter villager trades (MC 26.4.1 villager_trade + tags/villager_trade + trade_set)
    write_carpenter_trades()

    # 6. Horizon 26.4.1 item model definition wrapper (points to passive jar model sawmill:item/sawmill)
    cc.write_item_definition(MOD_DIR, "sawmill", "sawmill", "sawmill:item/sawmill")


def _variant_predicate(variants: list[str]) -> dict:
    """MC 26.4.1 merchant_predicate matching one or more villager biome variants."""
    val: str | list[str] = variants[0] if len(variants) == 1 else variants
    return {
        "type": "minecraft:entity_properties",
        "entity": "this",
        "predicate": {
            "minecraft:predicates": {
                "minecraft:villager/variant": val,
            }
        },
    }


def _stack(item_id: str, count: int = 1) -> dict:
    if count == 1:
        return {"id": item_id}
    return {"id": item_id, "count": count}


def write_carpenter_trades() -> None:
    """Emit all 12 vanilla upstream Carpenter trades in native MC 26.4.1 format."""
    vt_root = MOD_DIR / "data" / "sawmill" / "villager_trade" / "carpenter"
    tag_root = MOD_DIR / "data" / "sawmill" / "tags" / "villager_trade" / "carpenter"
    ts_root = MOD_DIR / "data" / "sawmill" / "trade_set" / "carpenter"

    by_level: dict[int, list[str]] = {lvl: [] for lvl in range(1, 6)}

    def add_trade(level: int, name: str, body: dict) -> None:
        cc.write_json(vt_root / str(level) / f"{name}.json", body)
        by_level[level].append(f"sawmill:carpenter/{level}/{name}")

    # Standard 8 overworld wood families for random log/wood/sapling buy trades.
    random_woods = [
        ("oak", "minecraft:oak_log", "minecraft:oak_wood", "minecraft:oak_sapling"),
        ("spruce", "minecraft:spruce_log", "minecraft:spruce_wood", "minecraft:spruce_sapling"),
        ("birch", "minecraft:birch_log", "minecraft:birch_wood", "minecraft:birch_sapling"),
        ("jungle", "minecraft:jungle_log", "minecraft:jungle_wood", "minecraft:jungle_sapling"),
        ("acacia", "minecraft:acacia_log", "minecraft:acacia_wood", "minecraft:acacia_sapling"),
        ("dark_oak", "minecraft:dark_oak_log", "minecraft:dark_oak_wood", "minecraft:dark_oak_sapling"),
        ("mangrove", "minecraft:mangrove_log", "minecraft:mangrove_wood", "minecraft:mangrove_propagule"),
        ("cherry", "minecraft:cherry_log", "minecraft:cherry_wood", "minecraft:cherry_sapling"),
    ]

    # Biome-variant wood entries matching upstream BiomeToWoodList (DEFAULT_WOODS = [oak]).
    # Covers all 7 vanilla villager variants: plains, savanna, desert, jungle, snow, taiga, swamp.
    biome_wood_specs = [
        ("oak", ["minecraft:plains", "minecraft:savanna"], "minecraft:oak_planks", "minecraft:oak_log", "minecraft:stripped_oak_log", "minecraft:oak_chest_boat", "minecraft:oak_hanging_sign"),
        ("birch", ["minecraft:plains"], "minecraft:birch_planks", "minecraft:birch_log", "minecraft:stripped_birch_log", "minecraft:birch_chest_boat", "minecraft:birch_hanging_sign"),
        ("jungle", ["minecraft:desert", "minecraft:jungle"], "minecraft:jungle_planks", "minecraft:jungle_log", "minecraft:stripped_jungle_log", "minecraft:jungle_chest_boat", "minecraft:jungle_hanging_sign"),
        ("bamboo", ["minecraft:jungle"], "minecraft:bamboo_planks", "minecraft:bamboo_block", "minecraft:stripped_bamboo_block", "minecraft:bamboo_chest_raft", "minecraft:bamboo_hanging_sign"),
        ("spruce", ["minecraft:snow", "minecraft:taiga"], "minecraft:spruce_planks", "minecraft:spruce_log", "minecraft:stripped_spruce_log", "minecraft:spruce_chest_boat", "minecraft:spruce_hanging_sign"),
        ("mangrove", ["minecraft:swamp"], "minecraft:mangrove_planks", "minecraft:mangrove_log", "minecraft:stripped_mangrove_log", "minecraft:mangrove_chest_boat", "minecraft:mangrove_hanging_sign"),
    ]

    # Level 1: 4x log -> 1 emerald; 1 emerald -> 24 torches
    for w, log_id, _, _ in random_woods:
        add_trade(
            1,
            f"log_{w}_emerald",
            {
                "wants": _stack(log_id, 4),
                "gives": _stack("minecraft:emerald", 1),
                "max_uses": 16,
                "reputation_discount": 0.05,
                "xp": 2,
            },
        )
    add_trade(
        1,
        "emerald_torch",
        {
            "wants": _stack("minecraft:emerald", 1),
            "gives": _stack("minecraft:torch", 24),
            "max_uses": 16,
            "reputation_discount": 0.05,
            "xp": 1,
        },
    )

    # Level 2: 1 emerald -> 1 armor stand; 4x wood -> 1 emerald
    add_trade(
        2,
        "emerald_armor_stand",
        {
            "wants": _stack("minecraft:emerald", 1),
            "gives": _stack("minecraft:armor_stand", 1),
            "max_uses": 12,
            "reputation_discount": 0.05,
            "xp": 5,
        },
    )
    for w, _, wood_id, _ in random_woods:
        add_trade(
            2,
            f"wood_{w}_emerald",
            {
                "wants": _stack(wood_id, 4),
                "gives": _stack("minecraft:emerald", 1),
                "max_uses": 16,
                "reputation_discount": 0.05,
                "xp": 10,
            },
        )

    # Level 3: iron_axe -> 2 emerald; 8x sapling -> 1 emerald; 1 emerald -> 12 planks (biome);
    #          1 emerald + 4x log -> 4x stripped_log (biome)
    add_trade(
        3,
        "iron_axe_emerald",
        {
            "wants": _stack("minecraft:iron_axe", 1),
            "gives": _stack("minecraft:emerald", 2),
            "max_uses": 12,
            "reputation_discount": 0.2,
            "xp": 20,
        },
    )
    for w, _, _, sapling_id in random_woods:
        add_trade(
            3,
            f"sapling_{w}_emerald",
            {
                "wants": _stack(sapling_id, 8),
                "gives": _stack("minecraft:emerald", 1),
                "max_uses": 16,
                "reputation_discount": 0.05,
                "xp": 20,
            },
        )
    for w, variants, planks_id, log_id, stripped_id, _, _ in biome_wood_specs:
        pred = _variant_predicate(variants)
        add_trade(
            3,
            f"emerald_planks_{w}",
            {
                "wants": _stack("minecraft:emerald", 1),
                "gives": _stack(planks_id, 12),
                "max_uses": 16,
                "reputation_discount": 0.05,
                "xp": 10,
                "merchant_predicate": pred,
            },
        )
        add_trade(
            3,
            f"strip_log_{w}",
            {
                "wants": _stack("minecraft:emerald", 1),
                "additional_wants": _stack(log_id, 4),
                "gives": _stack(stripped_id, 4),
                "max_uses": 16,
                "reputation_discount": 0.05,
                "xp": 10,
                "merchant_predicate": pred,
            },
        )

    # Level 4: diamond_axe -> 4 emerald; 1 emerald -> 1 chest_boat (biome)
    add_trade(
        4,
        "diamond_axe_emerald",
        {
            "wants": _stack("minecraft:diamond_axe", 1),
            "gives": _stack("minecraft:emerald", 4),
            "max_uses": 12,
            "reputation_discount": 0.2,
            "xp": 30,
        },
    )
    for w, variants, _, _, _, chest_boat_id, _ in biome_wood_specs:
        add_trade(
            4,
            f"emerald_chest_boat_{w}",
            {
                "wants": _stack("minecraft:emerald", 1),
                "gives": _stack(chest_boat_id, 1),
                "max_uses": 16,
                "reputation_discount": 0.05,
                "xp": 15,
                "merchant_predicate": _variant_predicate(variants),
            },
        )

    # Level 5: 1 emerald -> 1 piston; 1 emerald -> 1 hanging_sign (biome)
    add_trade(
        5,
        "emerald_piston",
        {
            "wants": _stack("minecraft:emerald", 1),
            "gives": _stack("minecraft:piston", 1),
            "max_uses": 6,
            "reputation_discount": 0.05,
            "xp": 30,
        },
    )
    for w, variants, _, _, _, _, hanging_sign_id in biome_wood_specs:
        add_trade(
            5,
            f"emerald_hanging_sign_{w}",
            {
                "wants": _stack("minecraft:emerald", 1),
                "gives": _stack(hanging_sign_id, 1),
                "max_uses": 16,
                "reputation_discount": 0.05,
                "xp": 30,
                "merchant_predicate": _variant_predicate(variants),
            },
        )

    for lvl, ids in by_level.items():
        cc.write_json(tag_root / f"level_{lvl}.json", {"values": ids})
        cc.write_json(
            ts_root / f"level_{lvl}.json",
            {
                "amount": 2,
                "random_sequence": f"sawmill:trade_set/carpenter/level_{lvl}",
                "trades": f"#sawmill:carpenter/level_{lvl}",
            },
        )


def wire_use_jar() -> None:
    """Register the client-only [[jar]] passive layer in horizon-mod.toml if not yet present."""
    if not JAR_PATH.is_file():
        print(f"[ARR] Source jar not found at {JAR_PATH}; skipping use-jar.")
        return

    text = MANIFEST.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        print("[ARR] [[jar]] layer already declared in horizon-mod.toml.")
        return

    env = os.environ.copy()
    env["PATH"] = f"{cc.PORTABLE_RUST_BIN}:{env.get('PATH', '')}"
    env["CARGO_HOME"] = str(cc.SHARED_CARGO_HOME)
    # Stage inside port .work/horizon-home to keep host ~/.local/share/horizon untouched.
    local_home = PORT_DIR / ".work" / "horizon-home"
    local_home.mkdir(parents=True, exist_ok=True)
    env["HORIZON_HOME"] = str(local_home)

    cmd = [
        str(cc.CARGO_HORIZON_MOD),
        "horizon-mod",
        "use-jar",
        str(JAR_PATH),
        "--take",
        "assets/sawmill",
    ]
    res = subprocess.run(cmd, cwd=str(MOD_DIR), env=env, text=True, capture_output=True)
    if res.returncode != 0:
        raise RuntimeError(f"use-jar failed: {res.stderr or res.stdout}")
    print(f"[ARR] Wired client-only [[jar]] layer (--take assets/sawmill): {JAR_PATH.name}")


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    write_clean_data()
    wire_use_jar()
    print("[ARR] Clean-room data generated (no upstream ARR assets copied into mod/ or .hmod).")


if __name__ == "__main__":
    main()
