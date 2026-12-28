#!/usr/bin/env python3
"""Prepare external [[jar]] layer for Clean Swing (ARR_USE_JAR).

Asset policy: ARR_USE_JAR
Never extracts or copies upstream jar contents into mod/assets/, mod/data/, or the .hmod.
Instead wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar` taking only
`data/cleanswing` (the `cleanswing:ignore_block` block tag).
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/cleanswing-1.10-1.21.jar')
JAR_SHA512 = "73b9ceb4e16d81c9a121271b7c8bebaf25750cedee953a0d2faed43fdf21f2206031691fecfa06807e9e28f8e401c590febfaff71c51a3f73bd3e574dbe861d2"
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MANIFEST = MOD_DIR / "horizon-mod.toml"
TAKE_PREFIXES = ["data/cleanswing"]


def main():
    text = MANIFEST.read_text(encoding="utf-8")
    if "[[jar]]" in text and JAR_SHA512 in text:
        print(f"[ARR_USE_JAR] [[jar]] already configured for {JAR_PATH.name} (take={TAKE_PREFIXES})")
    else:
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
        print(f"[ARR_USE_JAR] Staged external jar {JAR_PATH.name} (take={TAKE_PREFIXES})")


if __name__ == "__main__":
    main()
