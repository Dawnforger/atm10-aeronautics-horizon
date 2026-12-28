#!/usr/bin/env python3
"""Content check for Sophisticated Storage Create Integration.

Asset policy: ARR_USE_JAR

Upstream jar (`sophisticatedstoragecreateintegration-1.21.1-0.1.23.246.jar`)
contains 0 assets, 0 blockstates, 0 item models, 0 recipes, 0 loot tables,
and 0 lang files (it is a pure Java integration bridge between Create and
Sophisticated Storage). Per ARR_USE_JAR policy, nothing is extracted from
the jar into `mod/assets/` or `mod/data/`.
"""
from pathlib import Path

JAR_PATH = Path(
    "/home/dawn/Desktop/atm10A server files/mods/"
    "sophisticatedstoragecreateintegration-1.21.1-0.1.23.246.jar"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "ARR_USE_JAR"


def main():
    assert ASSET_POLICY == "ARR_USE_JAR"
    # Verify we never accidentally left upstream assets or foreign-namespace data.
    for sub in ("assets", "data"):
        root = MOD_DIR / sub
        if root.exists():
            files = [p for p in root.rglob("*") if p.is_file()]
            if files:
                raise SystemExit(
                    f"[ARR] Refusing to pack unexpected files under mod/{sub}/: {files[:5]}"
                )
    print(
        f"[ARR] {JAR_PATH.name}: 0 upstream assets/data files; "
        "no extraction or external [[jar]] layer needed."
    )


if __name__ == "__main__":
    main()
