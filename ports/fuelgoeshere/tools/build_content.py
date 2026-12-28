#!/usr/bin/env python3
"""Generate clean-room mod/data for Fuel Goes Here.

Asset policy: ARR_USE_JAR
The source jar contains zero creative assets (no textures, models, sounds, or
lang files) and only one item-tag file (`fuelgoeshere:forced_fuels`) listing
the two vanilla item IDs `minecraft:coal` and `minecraft:charcoal`. Rather than
copying anything from the ARR jar, this script writes the minimal clean-room
item tag JSON directly so datapacks can extend `#fuelgoeshere:forced_fuels`.
"""
import json
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
TAG_PATH = MOD_DIR / "data" / "fuelgoeshere" / "tags" / "item" / "forced_fuels.json"

DEFAULT_FORCED_FUELS = [
    "minecraft:coal",
    "minecraft:charcoal",
]


def main() -> None:
    TAG_PATH.parent.mkdir(parents=True, exist_ok=True)
    payload = {
        "replace": False,
        "values": DEFAULT_FORCED_FUELS,
    }
    TAG_PATH.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    print(f"[ARR clean-room] wrote {TAG_PATH} ({len(DEFAULT_FORCED_FUELS)} default forced fuels)")


if __name__ == "__main__":
    main()
