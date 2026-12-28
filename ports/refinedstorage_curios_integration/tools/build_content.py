#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Refined Storage - Curios Integration from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT)

Normalizations for Horizon 26.4.1:
- Extracts `data/refinedstorage_curios_integration/` and `data/curios/`
- Extracts `assets/refinedstorage_curios_integration/` (slot icon + en_us lang)
- Marks item tag entries in `data/curios/tags/item/refinedstorage_curios_integration.json`
  with `"required": false` so the tag loads cleanly when `refinedstorage` is absent while
  resolving identically whenever `refinedstorage` / `refinedstorage_quartz_arsenal` are present.
- Copies upstream LICENSE/NOTICE files if present in the jar.
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/refinedstorage-curios-integration-1.0.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["refinedstorage_curios_integration", "curios"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"


def normalize_curios_item_tag(tag_path: Path) -> int:
    """Convert bare item id strings in the Curios tag to optional entries so standalone loads succeed."""
    if not tag_path.exists():
        return 0
    data = json.loads(tag_path.read_text(encoding="utf-8"))
    values = data.get("values", [])
    normalized = []
    changed = 0
    for entry in values:
        if isinstance(entry, str):
            normalized.append({"id": entry, "required": False})
            changed += 1
        else:
            normalized.append(entry)
    if changed:
        data["values"] = normalized
        cc.write_json(tag_path, data)
    return changed


def main():
    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
        tag_path = MOD_DIR / "data" / "curios" / "tags" / "item" / "refinedstorage_curios_integration.json"
        opt_count = normalize_curios_item_tag(tag_path)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
        licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        print(
            f"[PERMISSIVE] data={counts} optionalized_tag_entries={opt_count} "
            f"assets={assets} licenses={licenses}"
        )
    else:
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}. Use cc.stage_use_jar() if external layer needed.")


if __name__ == "__main__":
    main()
