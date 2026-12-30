#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 declarations for FTB Filter System.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into
  mod/assets/ or the .hmod package.
- Wires the player's local jar as a client-only [[jar]] layer via
  `cargo-horizon-mod horizon-mod use-jar --take assets/ftbfiltersystem`.
- Emits clean-room Horizon item declaration, MC 26.4.1 item model definition,
  and MC 26.4.1 shaped crafting recipe (flat string ingredient format).
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/ftb-filter-system-neoforge-21.1.4.jar')
JAR_URL = "https://mediafilez.forgecdn.net/files/7429/11/ftb-filter-system-neoforge-21.1.4.jar"
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACE = "ftbfiltersystem"
ASSET_POLICY = "ARR_USE_JAR"


def main():
    assert ASSET_POLICY == "ARR_USE_JAR", "ftbfiltersystem must remain ARR_USE_JAR"

    # 1. Clean-room Horizon 26.4.1 item registration (copies vanilla paper properties)
    cc.write_json(
        MOD_DIR / "data" / NAMESPACE / "horizon" / "item" / "smart_filter.json",
        {
            "template": "minecraft:paper",
        },
    )

    # 2. Clean-room MC 26.4.1 shaped crafting recipe (flat string ingredients)
    cc.write_json(
        MOD_DIR / "data" / NAMESPACE / "recipe" / "smart_filter.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "P": "minecraft:paper",
                "S": "minecraft:string",
                "T": "minecraft:stick",
            },
            "pattern": [
                "TST",
                "SPS",
                "TST",
            ],
            "result": {
                "count": 1,
                "id": "ftbfiltersystem:smart_filter",
            },
        },
    )

    # 3. Clean-room MC 26.4.1 item model definition (points at jar's model layer)
    cc.write_json(
        MOD_DIR / "assets" / NAMESPACE / "items" / "smart_filter.json",
        {"model": {"type": "minecraft:model", "model": f"{NAMESPACE}:item/smart_filter"}},
    )

    # 3b. Clean-room atlas entry so Horizon's sprite atlas explicitly includes the jar sprite
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {
                    "type": "minecraft:single",
                    "resource": f"{NAMESPACE}:item/smart_filter",
                }
            ]
        },
    )

    # 4. Wire player's local jar for client-only assets/lang (zero ARR bytes in .hmod)
    if JAR_PATH.is_file():
        manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
        if "[[jar]]" not in manifest:
            cc.stage_use_jar(
                MOD_DIR,
                JAR_PATH,
                take_prefixes=["assets/ftbfiltersystem"],
            )
            print(f"[ARR_USE_JAR] Wired [[jar]] client layer for {JAR_PATH.name}")
        else:
            print(f"[ARR_USE_JAR] [[jar]] already declared in horizon-mod.toml")
    else:
        print(f"[ARR_USE_JAR] Warning: source jar not found at {JAR_PATH}; skipping use-jar")

    print("[ARR_USE_JAR] Generated clean-room item declaration, 26.4.1 recipe, and item model def.")


if __name__ == "__main__":
    main()
