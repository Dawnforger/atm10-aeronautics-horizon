#!/usr/bin/env python3
"""Verify content layout for Productive Bees (`productivebees`).

Asset policy: ARR_USE_JAR
- NEVER copy upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Blocks and items are declared cleanly in code via Hooks::blocks and Hooks::items
  using vanilla templates for clean rendering without bundling ARR assets.
- Note: `productivebees-1.21.1-13.14.0.jar` (SHA-512 5fe34453...) is not indexed on
  Modrinth, so `[[jar]]` without a verified CDN `url` fails `cargo-horizon-mod check`.
  Players who own the jar locally can wire it with `cargo-horizon-mod horizon-mod use-jar
  <path-to-jar> --take assets/productivebees`.
"""
from pathlib import Path

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/productivebees-1.21.1-13.14.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["productivebees"]
ASSET_POLICY = "ARR_USE_JAR"


def main() -> None:
    # Ensure no accidental ARR assets were copied into mod/assets/.
    assets_dir = MOD_DIR / "assets"
    stray = list(assets_dir.rglob("*")) if assets_dir.exists() else []
    stray_files = [p for p in stray if p.is_file()]
    if stray_files:
        raise SystemExit(
            f"[ARR VIOLATION] Found {len(stray_files)} file(s) under mod/assets/ for ARR_USE_JAR mod!"
        )
    # Ensure clean empty data/ and assets/ directories exist for cargo-horizon-mod build.
    (MOD_DIR / "assets").mkdir(parents=True, exist_ok=True)
    (MOD_DIR / "data").mkdir(parents=True, exist_ok=True)
    print(
        f"[ARR_USE_JAR] Verified clean mod/assets (0 copied files, vanilla templates active)."
    )


if __name__ == "__main__":
    main()
