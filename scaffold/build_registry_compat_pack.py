#!/usr/bin/env python3
"""Build a clean-room MC 26.4.1 Resource Pack providing ONLY missing `assets/<ns>/items/*.json`
model pointers for older-Horizon (26.3) registry mods installed in `atm10a-live` (e.g. mekanism,
mekanismtools, integrateddynamics, functionalstorage, etc.).

Zero third-party `.hmod` files are modified and zero artwork is copied.
"""
import json
import re
import zipfile
from pathlib import Path

BASE = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
DIST = BASE / "dist"
LIVE_DIR = Path.home() / ".local" / "share" / "horizon" / "instances" / "atm10a-live"
JARS_DIR = Path.home() / ".local" / "share" / "horizon" / "jars"
OUT_ZIP = DIST / "atm10a_26_4_1_registry_item_models.zip"

HOT_WORDS = ("molten", "lava", "magma", "blazing", "fiery", "blaze", "hell", "pyro", "slag", "plasma")

# Custom non-standard texture subdirectories referenced by installed mods whose
# packages omit `assets/minecraft/atlases/blocks.json`.
EXTRA_ATLAS_DIRS = (
    "aspect",
    "blocks",
    "customoverlay",
    "fluid",
    "items",
    "mek_chemical",
    "mek_liquid",
    "model",
    "models",
    "pipe",
    "pnc_model",
)

# Mods whose models reference concrete `<ns>:entity/...` textures that must be
# registered via targeted `single` atlas entries (never a blanket `entity/` dir).
ENTITY_REF_MODS = ("mekanism_horizon", "numismatics", "sophisticatedstorage")

# Clean-room item model texture-path typo overrides (zero artwork copied).
ITEM_MODEL_OVERRIDES = {
    "assets/securitycraft/models/item/keypad_door.json": {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": "securitycraft:item/keypad_door"},
    },
    "assets/regions_unexplored/models/item/brown_wall_mushroom.json": {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": "regions_unexplored:block/brown_wall_mushroom"},
    },
    "assets/regions_unexplored/models/item/yellow_wall_bioshroom.json": {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": "regions_unexplored:block/yellow_wall_bioshroom"},
    },
}


def collect_entity_single_sources() -> list[str]:
    """Collect verified `<ns>:entity/...` texture IDs referenced by models in ENTITY_REF_MODS."""
    refs: set[str] = set()
    available_pngs: set[str] = set()
    for sub in ("horizon-native-mods", "horizon-mods"):
        mdir = LIVE_DIR / sub
        if not mdir.exists():
            continue
        for mid in ENTITY_REF_MODS:
            hp = mdir / f"{mid}.hmod"
            if not hp.is_file():
                continue
            with zipfile.ZipFile(hp) as z:
                names = set(z.namelist())
                for n in names:
                    if n.startswith("assets/") and "/textures/entity/" in n and n.endswith(".png"):
                        parts = n.split("/textures/", 1)
                        ns = parts[0].split("/", 1)[1]
                        available_pngs.add(f"{ns}:{parts[1][:-4]}")
                mf = next((n for n in ("horizon-mod.toml", "horizon.mod.toml") if n in names), None)
                if mf:
                    raw_mf = z.read(mf).decode("utf-8", errors="ignore")
                    for sha in re.findall(r'sha512\s*=\s*"([0-9a-f]{128})"', raw_mf):
                        jp = JARS_DIR / f"{sha}.jar"
                        if jp.is_file():
                            try:
                                with zipfile.ZipFile(jp) as jz:
                                    for jn in jz.namelist():
                                        if jn.startswith("assets/") and "/textures/entity/" in jn and jn.endswith(".png"):
                                            parts = jn.split("/textures/", 1)
                                            ns = parts[0].split("/", 1)[1]
                                            available_pngs.add(f"{ns}:{parts[1][:-4]}")
                            except Exception:
                                pass
                for n in names:
                    if "/models/" not in n or not n.endswith(".json"):
                        continue
                    try:
                        j = json.loads(z.read(n).decode("utf-8", errors="replace"))
                    except Exception:
                        continue
                    texs = j.get("textures")
                    if not isinstance(texs, dict):
                        continue
                    for v in texs.values():
                        if isinstance(v, str) and ":" in v and not v.startswith("#"):
                            ns, rel = v.split(":", 1)
                            if ns != "minecraft" and rel.startswith("entity/"):
                                refs.add(f"{ns}:{rel}")
    return sorted(refs & available_pngs)


def pick_bucket_model(name: str) -> str:
    low = name.lower()
    return "minecraft:item/lava_bucket" if any(w in low for w in HOT_WORDS) else "minecraft:item/water_bucket"


def main():
    our_ids = {p.stem for p in DIST.glob("*.hmod")}
    our_ids.add("occultism_horizon")

    added: dict[str, str] = {}
    counts: dict[str, int] = {}

    for sub in ("horizon-native-mods", "horizon-mods"):
        mdir = LIVE_DIR / sub
        if not mdir.exists():
            continue
        for hp in sorted(mdir.glob("*.hmod")):
            pid = hp.stem
            if pid in our_ids:
                continue
            with zipfile.ZipFile(hp) as z:
                names = set(z.namelist())
                existing_items = {n for n in names if n.startswith("assets/") and "/items/" in n and n.endswith(".json")}
                block_models: dict[str, set[str]] = {}
                for n in names:
                    if n.startswith("assets/") and "/models/block/" in n and n.endswith(".json"):
                        parts = n.split("/")
                        if len(parts) == 5 and parts[1] != "minecraft":
                            block_models.setdefault(parts[1], set()).add(parts[4][:-5])

                mod_added = 0
                # 1. Every models/item/<name>.json lacking assets/<ns>/items/<name>.json
                for n in sorted(names):
                    if not n.startswith("assets/") or "/models/item/" not in n or not n.endswith(".json"):
                        continue
                    parts = n.split("/")
                    if len(parts) != 5 or parts[1] == "minecraft":
                        continue
                    ns, fname = parts[1], parts[4][:-5]
                    item_key = f"assets/{ns}/items/{fname}.json"
                    if item_key in existing_items or item_key in added:
                        continue
                    raw = z.read(n).decode("utf-8", errors="ignore")
                    if "neoforge:fluid_container" in raw or "forge:fluid_container" in raw or "neoforge:item/bucket" in raw:
                        target_model = pick_bucket_model(fname)
                    else:
                        target_model = f"{ns}:item/{fname}"
                    added[item_key] = json.dumps({"model": {"type": "minecraft:model", "model": target_model}}, indent=2) + "\n"
                    mod_added += 1

                # 2. Every horizon/block/<name>.json (item != false) lacking items/<name>.json & models/item/<name>.json
                for n in sorted(names):
                    if not n.startswith("data/") or "/horizon/block/" not in n or not n.endswith(".json"):
                        continue
                    parts = n.split("/")
                    if len(parts) != 5 or parts[1] == "minecraft":
                        continue
                    ns, fname = parts[1], parts[4][:-5]
                    item_key = f"assets/{ns}/items/{fname}.json"
                    if item_key in existing_items or item_key in added:
                        continue
                    try:
                        bobj = json.loads(z.read(n).decode("utf-8", errors="replace"))
                    except Exception:
                        continue
                    if bobj.get("item") is False:
                        continue
                    if fname in block_models.get(ns, ()):
                        added[item_key] = json.dumps({"model": {"type": "minecraft:model", "model": f"{ns}:block/{fname}"}}, indent=2) + "\n"
                        mod_added += 1

                if mod_added:
                    counts[pid] = mod_added

    entity_singles = collect_entity_single_sources()
    atlas_sources = [
        {"type": "directory", "source": d, "prefix": f"{d}/"} for d in EXTRA_ATLAS_DIRS
    ] + [{"type": "single", "resource": res} for res in entity_singles]
    added["assets/minecraft/atlases/blocks.json"] = json.dumps({"sources": atlas_sources}, indent=2) + "\n"

    for path_key, payload in ITEM_MODEL_OVERRIDES.items():
        added[path_key] = json.dumps(payload, indent=2) + "\n"

    mcmeta = {
        "pack": {
            "description": "Clean-room MC 26.4.1 item model pointers, atlas sources, and typo overrides (ATM10A Live)",
            "pack_format": 104,
            "min_format": [104, 0],
            "max_format": [104, 0],
        }
    }

    OUT_ZIP.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(OUT_ZIP, "w", compression=zipfile.ZIP_DEFLATED) as zout:
        zout.writestr("pack.mcmeta", json.dumps(mcmeta, indent=2) + "\n")
        for k, v in sorted(added.items()):
            zout.writestr(k, v)

    print(
        f"Wrote {OUT_ZIP} ({len(added)} files across {len(counts)} registry mods, "
        f"{len(EXTRA_ATLAS_DIRS)} atlas dirs, {len(entity_singles)} entity singles, "
        f"{len(ITEM_MODEL_OVERRIDES)} model overrides)"
    )
    for k, v in sorted(counts.items(), key=lambda x: -x[1]):
        print(f"  {k:30s}: {v}")


if __name__ == "__main__":
    main()
