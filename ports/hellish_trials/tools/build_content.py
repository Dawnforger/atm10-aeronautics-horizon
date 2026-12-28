#!/usr/bin/env python3
"""Wire the external Hellish Trials jar as a passive Horizon [[jar]] data layer.

Asset policy: ARR_USE_JAR
  - Never copies upstream textures, models, sounds, lang, or data files into mod/ or .hmod.
  - Verifies the source jar SHA-512 and stages it via `cargo-horizon-mod horizon-mod use-jar`
    with `--take data/hellish_trials` so both client and server/headless runs layer its
    47 structures, 9 loot tables, 9 worldgen definitions, and 1 biome tag directly from the
    player's local verified jar cache.
"""
from __future__ import annotations

import hashlib
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/HellishTrials-neoforge-1.0.5.jar")
EXPECTED_SHA512 = (
    "1a8034fab1a8e8240fcf69eed2d65428ea2a20bb4da51cba9104a8bc267cb70de"
    "3472014b1c74a351755fd9f8ce8c70c51629387f5c587ad38344855aee1529e"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["hellish_trials"]
ASSET_POLICY = "ARR_USE_JAR"
TAKE_PREFIXES = ["data/hellish_trials"]


def sha512_file(path: Path) -> str:
    h = hashlib.sha512()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def ensure_clean_arr_dirs() -> None:
    """Guarantee no upstream assets/ or data/ bytes leaked into mod/."""
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            # Keep empty directory if scaffold created it; fail loudly if populated.
            files = [p for p in target.rglob("*") if p.is_file()]
            if files:
                raise RuntimeError(
                    f"[ARR_USE_JAR] Refusing to pack upstream files in {target}: {files[:5]}"
                )
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def inspect_jar_counts(jar_path: Path) -> dict[str, int]:
    counts = {"structure": 0, "loot_table": 0, "worldgen": 0, "tags": 0, "assets": 0, "other_data": 0}
    with zipfile.ZipFile(jar_path) as z:
        for name in z.namelist():
            if name.endswith("/"):
                continue
            if name.startswith("assets/"):
                counts["assets"] += 1
            elif name.startswith("data/hellish_trials/structure/"):
                counts["structure"] += 1
            elif name.startswith("data/hellish_trials/loot_table/"):
                counts["loot_table"] += 1
            elif name.startswith("data/hellish_trials/worldgen/"):
                counts["worldgen"] += 1
            elif name.startswith("data/hellish_trials/tags/"):
                counts["tags"] += 1
            elif name.startswith("data/"):
                counts["other_data"] += 1
    return counts


def main() -> None:
    if ASSET_POLICY != "ARR_USE_JAR":
        raise RuntimeError(f"Unexpected ASSET_POLICY={ASSET_POLICY!r}")
    if not JAR_PATH.is_file():
        raise FileNotFoundError(f"Missing source jar: {JAR_PATH}")

    actual = sha512_file(JAR_PATH)
    if actual != EXPECTED_SHA512:
        raise RuntimeError(
            f"Source jar SHA-512 mismatch for {JAR_PATH.name}: got {actual}, expected {EXPECTED_SHA512}"
        )

    ensure_clean_arr_dirs()
    counts = inspect_jar_counts(JAR_PATH)
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
    print(f"[ARR_USE_JAR] Wired {JAR_PATH.name} with take={TAKE_PREFIXES} counts={counts}")


if __name__ == "__main__":
    main()
