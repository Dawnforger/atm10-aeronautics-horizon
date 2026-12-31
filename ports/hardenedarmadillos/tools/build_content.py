#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Hardened Armadillos from its ATM10A jar.

Asset policy: CLEAN_ROOM_ORIGINAL
No upstream textures, models, sounds, or lang files are copied into mod/.
All gameplay rules (blocking periodic shedding and brushing, adding 1-3 scutes on death,
clean-room tooltip text, and /hardenedarmadillos status command) are implemented in pure
clean-room Rust in mod/src/.
"""
from pathlib import Path

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/hardenedarmadillos-1.21.1-0.2.0.jar')
ASSET_POLICY = 'CLEAN_ROOM_ORIGINAL'


def main():
    print(
        f"[{ASSET_POLICY}] Skipping upstream asset/lang extraction for {JAR_PATH.name}; "
        "behavior and tooltip text are implemented clean-room in mod/src/."
    )


if __name__ == "__main__":
    main()
