#!/usr/bin/env python3
"""Generate clean-room data for Clean Swing (CLEAN_ROOM_ORIGINAL).

Asset policy: CLEAN_ROOM_ORIGINAL
Zero [[jar]] dependencies. Emits the clean-room `cleanswing:ignore_block` tag
matching `mod/src/rules.rs` (`DEFAULT_IGNORED_BLOCKS = ["minecraft:torch"]`).
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as ca

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"


def main():
    ca.write_json(
        MOD_DIR / "data" / "cleanswing" / "tags" / "block" / "ignore_block.json",
        {"replace": False, "values": ["minecraft:torch"]},
    )
    print("[CLEAN_ROOM_ORIGINAL] Wrote clean-room cleanswing:ignore_block tag (0 [[jar]] deps).")


if __name__ == "__main__":
    main()
