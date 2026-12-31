#!/usr/bin/env python3
"""Standalone CLEAN_ROOM_ORIGINAL asset builder for Chipped.

Asset policy: CLEAN_ROOM_ORIGINAL
- Zero `[[jar]]` dependencies and zero upstream jar reads/copies.
- Preserves existing clean-room structural metadata:
  - `mod/src/catalog.rs` (2,139 blocks, 277 palettes, 7 workbenches, 6 tools)
  - `mod/data/chipped/tags/**` (554) & `mod/data/minecraft/tags/**` (44)
  - `mod/data/chipped/loot_table/blocks/*.json` (2,139)
  - `mod/data/chipped/recipe/*.json` (20)
- Regenerates 100% original 16x16 RGBA pixel art, blockstates (incl. all 132
  connecting glass panes), block/item models, MC 26.4.1 `items/*.json`, and
  `lang/en_us.json` via `tools/generate_cleanroom_assets.py`.
"""
from __future__ import annotations

import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import generate_cleanroom_assets as gca  # noqa: E402


def main() -> None:
    stats = gca.generate_all()
    print(
        f"[CLEAN_ROOM_ORIGINAL][COMPACT] Ready: {stats['blocks']} blocks, "
        f"{stats['tools']} tools, {stats['unique_block_pngs']} unique block PNGs, "
        f"{stats['item_pngs']} item PNGs, {stats['glass_panes']} glass panes, "
        f"{stats['lang_keys']} lang keys."
    )


if __name__ == "__main__":
    main()
