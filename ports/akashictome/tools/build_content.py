#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content data for Akashic Tome.

Asset policy: CLEAN_ROOM_ORIGINAL
- Upstream textures, models, sounds, and lang files are NEVER copied into mod/.
- Player's local AkashicTome-1.8-30.jar is wired via [[jar]] with
  take = ["assets/akashictome"] (client-only external asset layer).
- Only clean-room Horizon 26.4.1 item declaration, item model definition,
  and recipe JSON files are written into mod/.
"""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/AkashicTome-1.8-30.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MANIFEST = MOD_DIR / "horizon-mod.toml"
NS = "akashictome"


def ensure_use_jar() -> None:
    """Wire the upstream jar's assets via [[jar]] if not already present."""
    if not JAR_PATH.is_file():
        print(f"[ARR] Jar not found at {JAR_PATH}; skipping use-jar check.")
        return
    text = MANIFEST.read_text(encoding="utf-8") if MANIFEST.exists() else ""
    if "[[jar]]" in text and 'id = "akashictome"' in text:
        print(f"[ARR] [[jar]] already wired in {MANIFEST.name}.")
        return
    raise RuntimeError("CLEAN_ROOM_ORIGINAL: [[jar]] staging disabled")
    print(f"[ARR] Wired [[jar]] for {JAR_PATH.name} (take=[assets/akashictome]).")


def write_clean_room_content() -> None:
    """Write minimal clean-room Horizon 26.4.1 data and item definition."""
    # Item declaration: non-stackable book, not enchantable.
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "item" / "tome.json",
        {
            "template": "minecraft:book",
            "max_stack_size": 1,
            "components": {
                "!minecraft:enchantable": {},
            },
        },
    )

    # Horizon 26.4.1 shapeless recipe: 1 book + 1 bookshelf -> tome.
    # Uses minecraft:bookshelf directly because #c:bookshelves is not defined in standalone 26.4.1.
    cc.write_json(
        MOD_DIR / "data" / NS / "recipe" / "tome.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [
                "minecraft:book",
                "minecraft:bookshelf",
            ],
            "result": {
                "id": "akashictome:tome",
            },
        },
    )

    # Custom crafting serializer handled by AttachmentKind in mod/src/lib.rs.
    cc.write_json(
        MOD_DIR / "data" / NS / "recipe" / "attachment.json",
        {
            "type": "akashictome:attachment",
        },
    )

    # Clean-room Horizon 26.4.1 item model definition pointing to the jar's item model.
    cc.write_item_definition(MOD_DIR, NS, "tome", "akashictome:item/tome")
    print("[ARR] Wrote clean-room data/akashictome/ (3 JSON) + item definition (1 JSON).")


def main() -> None:
    write_clean_room_content()
    print("[CLEAN_ROOM_ORIGINAL] Standalone clean-room assets only (no [[jar]]).")


if __name__ == "__main__":
    main()
