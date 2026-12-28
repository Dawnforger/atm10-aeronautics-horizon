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

    # 2. Block loot table (drops sawmill:sawmill, survives explosion)
    cc.write_json(
        MOD_DIR / "data" / "sawmill" / "loot_table" / "blocks" / "sawmill.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1.0,
                    "bonus_rolls": 0.0,
                    "conditions": [{"condition": "minecraft:survives_explosion"}],
                    "entries": [{"type": "minecraft:item", "name": "sawmill:sawmill"}],
                }
            ],
            "random_sequence": "sawmill:blocks/sawmill",
        },
    )

    # 3. Vanilla mineable/axe tag (merges cleanly; does not claim minecraft namespace)
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json",
        {"replace": False, "values": ["sawmill:sawmill"]},
    )

    # 4. Horizon 26.4.1 item model definition wrapper (points to passive jar model sawmill:item/sawmill)
    cc.write_item_definition(MOD_DIR, "sawmill", "sawmill", "sawmill:item/sawmill")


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
