#!/usr/bin/env python3
"""Prepare mod/assets and mod/data for FTB Chunks.

Asset policy: CLEAN_ROOM_ORIGINAL (All Rights Reserved).
Never extracts textures, models, sounds, lang files, or foreign-namespace data
from the upstream jar. Clean-room defaults live directly in mod/src/rules.rs.
"""
import shutil
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ALLOWED_NAMESPACES = {"ftbchunks"}
ASSET_POLICY = "CLEAN_ROOM_ORIGINAL"


def clean_foreign_namespaces(root: Path) -> int:
    removed = 0
    if not root.exists():
        return 0
    for child in sorted(root.iterdir()):
        if child.is_dir() and child.name not in ALLOWED_NAMESPACES:
            shutil.rmtree(child)
            removed += 1
    return removed


def main() -> None:
    removed_data = clean_foreign_namespaces(MOD_DIR / "data")
    removed_assets = clean_foreign_namespaces(MOD_DIR / "assets")
    (MOD_DIR / "data").mkdir(parents=True, exist_ok=True)
    (MOD_DIR / "assets").mkdir(parents=True, exist_ok=True)
    print(
        f"[CLEAN_ROOM_ORIGINAL] Clean-room native mod; no upstream assets/data extracted. "
        f"(cleaned foreign dirs: data={removed_data}, assets={removed_assets})"
    )


if __name__ == "__main__":
    main()
