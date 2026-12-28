#!/usr/bin/env python3
"""Wire Structory: Towers external [[jar]] passive data layer.

Asset policy: ARR_USE_JAR (Stardust Labs License).
NEVER extracts or copies upstream assets/ or data/ into mod/ or the .hmod.
Instead, invokes `cargo-horizon-mod horizon-mod use-jar` so Horizon reads the
player's verified local jar directly from <HORIZON_HOME>/jars/<sha512>.jar.
"""
from __future__ import annotations

import json
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/Structory_Towers_26.1_v1.0.16.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
TAKE_PREFIXES = [
    "data/structory_towers",
    "data/minecraft",
]
ASSET_POLICY = "ARR_USE_JAR"


def assert_clean_arr_dirs() -> None:
    """Fail if any upstream files were accidentally placed in mod/assets or mod/data."""
    for sub in ("assets", "data"):
        root = MOD_DIR / sub
        if root.exists():
            files = [p for p in root.rglob("*") if p.is_file()]
            if files:
                raise RuntimeError(
                    f"[ARR_USE_JAR] Refusing to bundle {len(files)} file(s) under mod/{sub}/"
                )


def inspect_jar_summary() -> dict[str, int]:
    """Count passive data entries covered by TAKE_PREFIXES without extracting bytes."""
    counts = {p: 0 for p in TAKE_PREFIXES}
    counts["overlay_ignored_files"] = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in z.namelist():
            if name.endswith("/"):
                continue
            if "overlay/" in name:
                counts["overlay_ignored_files"] += 1
                continue
            for pref in TAKE_PREFIXES:
                if name.startswith(pref + "/") or name == pref:
                    counts[pref] += 1
                    break
    return counts


def main() -> None:
    if not JAR_PATH.is_file():
        raise SystemExit(f"Source jar not found: {JAR_PATH}")
    assert_clean_arr_dirs()
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
    counts = inspect_jar_summary()
    print(f"[{ASSET_POLICY}] Staged [[jar]] layer for {JAR_PATH.name}")
    print(f"[{ASSET_POLICY}] take={TAKE_PREFIXES}")
    print(f"[{ASSET_POLICY}] summary={json.dumps(counts, sort_keys=True)}")


if __name__ == "__main__":
    main()
