#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Illager-Warship from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (Academic Free License v3.0, author: Wario)

Horizon 26.4.1 normalizations applied:
- `worldgen/structure/warship.json`: qualify bare biome names with `minecraft:`.
- `worldgen/template_pool/warship.json`: convert `minecraft:block_ignore`
  block-state entries from `{"Name": ...}` (1.21.1) to `{"id": ...}` (26.4.1,
  required by `horizon-world/src/registry/json.rs`).
- `structure/*.nbt`: copied verbatim from the upstream jar. Horizon's
  `read_template_data` upgrades `DataVersion: 3465` templates automatically
  (including `minecraft:chain` -> `minecraft:iron_chain`, `minecraft:scute` ->
  `minecraft:turtle_scute`, banner patterns, enchanted books, and entity
  equipment). Note: Horizon `0342a42`'s `place template` currently drops
  `decorated_pot` block entity fields (`sherds`, `item`, `components`) in both
  list and compound formats even at higher DataVersions; keeping upstream NBT
  verbatim avoids introducing non-vanilla formats.
"""
import json
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/illagerwarship-1.0.1-neoforge-1.21.1.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ['illagerwarship']
ASSET_POLICY = 'PERMISSIVE_EXTRACT'


def qualify_id(value: str) -> str:
    if value.startswith("#"):
        inner = value[1:]
        return f"#{inner}" if ":" in inner else f"#minecraft:{inner}"
    return value if ":" in value else f"minecraft:{value}"


def normalize_structure(path: Path) -> bool:
    if not path.is_file():
        return False
    data = json.loads(path.read_text(encoding="utf-8"))
    changed = False
    biomes = data.get("biomes")
    if isinstance(biomes, list):
        new_biomes = [qualify_id(b) if isinstance(b, str) else b for b in biomes]
        if new_biomes != biomes:
            data["biomes"] = new_biomes
            changed = True
    elif isinstance(biomes, str):
        new_biome = qualify_id(biomes)
        if new_biome != biomes:
            data["biomes"] = new_biome
            changed = True
    if changed:
        cc.write_json(path, data)
    return changed


def normalize_block_ignore_entry(entry: object) -> tuple[object, bool]:
    if isinstance(entry, dict) and "Name" in entry and "id" not in entry:
        out = dict(entry)
        out["id"] = out.pop("Name")
        return out, True
    return entry, False


def normalize_template_pool(path: Path) -> bool:
    if not path.is_file():
        return False
    data = json.loads(path.read_text(encoding="utf-8"))
    changed = False
    for weighted in data.get("elements", []):
        if not isinstance(weighted, dict):
            continue
        element = weighted.get("element")
        if not isinstance(element, dict):
            continue
        proc_holder = element.get("processors")
        if not isinstance(proc_holder, dict):
            continue
        for proc in proc_holder.get("processors", []):
            if not isinstance(proc, dict):
                continue
            if proc.get("processor_type") == "minecraft:block_ignore" and isinstance(proc.get("blocks"), list):
                new_blocks = []
                for b in proc["blocks"]:
                    nb, c = normalize_block_ignore_entry(b)
                    new_blocks.append(nb)
                    changed = changed or c
                proc["blocks"] = new_blocks
    if changed:
        cc.write_json(path, data)
    return changed


def verify_templates() -> list[str]:
    struct_dir = MOD_DIR / "data" / "illagerwarship" / "structure"
    found = sorted(p.name for p in struct_dir.glob("*.nbt"))
    for required in ("warshipfix.nbt", "illager-warship.nbt"):
        if required not in found:
            raise RuntimeError(f"Missing expected structure template: {required}")
    return found


def main():
    if ASSET_POLICY != "PERMISSIVE_EXTRACT":
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}.")
        return

    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    norm_struct = normalize_structure(MOD_DIR / "data" / "illagerwarship" / "worldgen" / "structure" / "warship.json")
    norm_pool = normalize_template_pool(MOD_DIR / "data" / "illagerwarship" / "worldgen" / "template_pool" / "warship.json")
    templates = verify_templates()

    print(
        f"[PERMISSIVE] data={counts} assets={assets} licenses={licenses} "
        f"normalized_structure={norm_struct} normalized_pool={norm_pool} templates={templates}"
    )


if __name__ == "__main__":
    main()
