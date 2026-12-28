#!/usr/bin/env python3
"""Content builder for Journeymap.

Asset policy: ARR_USE_JAR
The upstream JourneyMap jar contains no data/ entries (no blocks, items,
recipes, loot tables, or worldgen) and is All Rights Reserved. Therefore we
NEVER copy upstream assets, textures, models, shaders, sounds, or lang files
into mod/ or the packaged .hmod.
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc  # noqa: F401

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/journeymap-neoforge-1.21.1-6.0.9.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["journeymap"]
ASSET_POLICY = "ARR_USE_JAR"


def main():
    # Ensure no stray upstream assets/data files are ever present in mod/
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            entries = [p for p in target.rglob("*") if p.is_file()]
            if entries:
                raise RuntimeError(
                    f"[ARR_USE_JAR] Refusing to pack unexpected files under {target}: {entries[:5]}"
                )
    print(f"[ARR_USE_JAR] Clean-room native mod; no upstream assets extracted from {JAR_PATH.name}.")


if __name__ == "__main__":
    main()
