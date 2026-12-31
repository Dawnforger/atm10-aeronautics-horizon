#!/usr/bin/env python3
"""Content builder for Journeymap.

Asset policy: CLEAN_ROOM_ORIGINAL
This port ships zero upstream assets, textures, models, shaders, sounds, or
lang files, and declares no [[jar]] layer. All functionality is pure clean-room
Rust targeting Horizon's native minimap/waypoint APIs.
"""
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "CLEAN_ROOM_ORIGINAL"


def main() -> None:
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            entries = [p for p in target.rglob("*") if p.is_file()]
            if entries:
                raise RuntimeError(
                    f"[CLEAN_ROOM_ORIGINAL] Unexpected files under {target}: {entries[:5]}"
                )
    print("[CLEAN_ROOM_ORIGINAL] Clean-room native mod; zero assets and no [[jar]] layer.")


if __name__ == "__main__":
    main()
