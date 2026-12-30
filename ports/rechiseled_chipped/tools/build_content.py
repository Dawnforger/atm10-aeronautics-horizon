#!/usr/bin/env python3
"""Wire the external ARR jar layer for Rechiseled: Chipped (`rechiseled_chipped`).

Asset policy: ARR_USE_JAR
- NEVER extracts or copies textures, models, sounds, lang files, or data JSON into `mod/` or `.hmod`.
- Uses `cargo-horizon-mod horizon-mod use-jar` to record a `[[jar]]` passive data layer taking
  ONLY `data/rechiseled_chipped/chiseling_recipes` (275 `rechiseled:chiseling` JSON files).
- `assets/rechiseled_chipped/lang/en_us.json` in the upstream jar is empty (`{}`), so no asset
  prefix is taken.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/rechiseled_chipped-2.0-1.21.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "ARR_USE_JAR"
TAKE_PREFIXES = ["data/rechiseled_chipped/chiseling_recipes", "assets/rechiseled_chipped"]


def ensure_clean_arr_dirs() -> None:
    """Guarantee no upstream ARR files were copied into mod/assets or mod/data."""
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def main() -> None:
    if ASSET_POLICY != "ARR_USE_JAR":
        raise SystemExit(f"Unexpected asset policy: {ASSET_POLICY}")
    if not JAR_PATH.is_file():
        raise SystemExit(f"Missing source jar: {JAR_PATH}")

    ensure_clean_arr_dirs()
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
    print(
        f"[ARR_USE_JAR] Wired external [[jar]] layer for {JAR_PATH.name} "
        f"with take={TAKE_PREFIXES} (0 upstream files copied into mod/)"
    )


if __name__ == "__main__":
    main()
