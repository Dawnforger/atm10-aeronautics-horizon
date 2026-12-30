#!/usr/bin/env python3
"""Static content audit for the Apothic Attributes Horizon port (Horizon 0342a42 / MC 26.4.1 schemas).

Usage: validate_content.py [path/to/built.hmod]
Exits non-zero on any failure. Checks the generated `mod/` tree (and the .hmod when given).
"""
from __future__ import annotations

import json
import sys
import zipfile
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
MOD = PORT / "mod"
NS = "apothic_attributes"
errors: list[str] = []


def fail(msg: str) -> None:
    errors.append(msg)


def load(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except Exception as e:  # noqa: BLE001
        fail(f"invalid JSON {path.relative_to(MOD)}: {e}")
        return None


# ---- every JSON file parses -------------------------------------------------------------
for p in sorted(MOD.rglob("*.json")):
    if ".horizon" in p.parts or "target" in p.parts:
        continue
    load(p)

data = MOD / "data" / NS
lang = load(MOD / "assets" / NS / "lang" / "en_us.json") or {}

# ---- mob effects (7) -------------------------------------------------------------------------
EFFECTS = {"bleeding", "detonation", "grievous", "knowledge", "sundering", "vitality", "flying"}
found = {p.stem for p in (data / "horizon" / "mob_effect").glob("*.json")}
if found != EFFECTS:
    fail(f"mob_effect set mismatch: {sorted(found ^ EFFECTS)}")
for e in sorted(EFFECTS):
    obj = load(data / "horizon" / "mob_effect" / f"{e}.json") or {}
    if obj.get("category") not in {"beneficial", "harmful", "neutral"}:
        fail(f"mob_effect {e}: bad category {obj.get('category')!r}")
    if not isinstance(obj.get("color"), int):
        fail(f"mob_effect {e}: color must be int")
    for m in obj.get("attribute_modifiers", []):
        if m.get("operation") not in {"add_value", "add_multiplied_base", "add_multiplied_total"}:
            fail(f"mob_effect {e}: bad operation {m.get('operation')!r}")
        if not str(m.get("attribute", "")).startswith(f"{NS}:"):
            fail(f"mob_effect {e}: foreign attribute {m.get('attribute')!r}")
    if f"effect.{NS}.{e}" not in lang:
        fail(f"lang: missing effect.{NS}.{e}")
    if not (MOD / "assets" / NS / "textures" / "mob_effect" / f"{e}.png").is_file():
        fail(f"missing mob_effect texture {e}.png")

# ---- potions (31) ------------------------------------------------------------------------------
potions = {p.stem: load(p) or {} for p in (data / "horizon" / "potion").glob("*.json")}
if len(potions) != 31:
    fail(f"expected 31 potions, found {len(potions)}")
for name, obj in potions.items():
    effs = obj.get("effects")
    if not effs or not isinstance(effs, list):
        fail(f"potion {name}: effects missing")
        continue
    for eff in effs:
        eid = eff.get("id", "")
        if eid.startswith(f"{NS}:") and eid.split(":")[1] not in EFFECTS:
            fail(f"potion {name}: unknown own effect {eid}")
        if not isinstance(eff.get("duration"), int) or eff["duration"] <= 0:
            fail(f"potion {name}: bad duration")
    key = f"item.minecraft.potion.effect.{obj.get('name')}"
    for kind in ("potion", "splash_potion", "lingering_potion"):
        if f"item.minecraft.{kind}.effect.{obj.get('name')}" not in lang:
            fail(f"lang: missing item.minecraft.{kind}.effect.{obj.get('name')}")
    del key

# ---- brewing recipes (99 = 37 mixes + 31 splash + 31 lingering), inlined in optional_data.rs ------------
import re

if (data / "recipe").exists():
    fail("static data/apothic_attributes/recipe/ must not exist (Horizon rejects `reagent` objects there)")
od = (MOD / "src" / "optional_data.rs").read_text(encoding="utf-8")
entries = re.findall(r'\("([a-z0-9_]+)", r##"(.*?)"##\),', od)
if len(entries) != 99:
    fail(f"expected 99 inlined brewing recipes, found {len(entries)}")
if len({n for n, _ in entries}) != len(entries):
    fail("duplicate brewing recipe names")
for name, txt in entries:
    try:
        r = json.loads(txt)
    except Exception as e:  # noqa: BLE001
        fail(f"{name}: invalid inline JSON {e}")
        continue
    if r.get("type") != "minecraft:brewing":
        fail(f"{name}: type must be minecraft:brewing")
    for bad in ("#c:", "#neoforge:", "neoforge:", "\"conditions\"", "\"fabric:"):
        if bad in txt:
            fail(f"{name}: forbidden token {bad!r}")
    for k in ("input", "reagent", "output"):
        if k not in r:
            fail(f"{name}: missing {k}")
    if not isinstance(r.get("reagent", {}).get("item"), str):
        fail(f"{name}: reagent.item must be a flat item string")
    to = r.get("output", {}).get("components", {}).get("minecraft:potion_contents", {}).get("potion", "")
    frm = r.get("input", {}).get("potion_contents", {}).get("potions", "")
    for pid in (to, frm):
        if pid.startswith(f"{NS}:") and pid.split(":")[1] not in potions:
            fail(f"{name}: references undefined potion {pid}")
    if not to.startswith(f"{NS}:"):
        fail(f"{name}: output potion {to!r} is not an apothic_attributes potion")
recipes = entries
for need in ("fn data_pack_files", "recipe_property_sets", "modify_entity_attributes"):
    if need not in (MOD / "src" / "lib.rs").read_text(encoding="utf-8"):
        fail(f"lib.rs lacks {need}")

# ---- damage types (5) + tags ---------------------------------------------------------------------
DT = {"bleeding", "cold_damage", "current_hp_damage", "detonation", "fire_damage"}
got = {p.stem for p in (data / "damage_type").glob("*.json")}
if got != DT:
    fail(f"damage_type set mismatch: {sorted(got ^ DT)}")
for d in sorted(DT):
    obj = load(data / "damage_type" / f"{d}.json") or {}
    if obj.get("message_id") != f"{NS}:{d}":
        fail(f"damage_type {d}: unexpected message_id {obj.get('message_id')!r}")
    if obj.get("scaling") not in {"never", "always", "when_caused_by_living_non_player"}:
        fail(f"damage_type {d}: bad scaling")
    if f"death.attack.{NS}:{d}" not in lang:
        fail(f"lang: missing death.attack.{NS}:{d}")

tag_files = list((MOD / "data").rglob("tags/**/*.json"))
for tp in tag_files:
    t = load(tp) or {}
    for v in t.get("values", []):
        if isinstance(v, dict):
            vid = str(v.get("id", ""))
            allowed_opt = vid.startswith(f"{NS}:") or vid == "#minecraft:is_fire"
            if not allowed_opt or v.get("required") is not False:
                fail(f"{tp.name}: object entry must be an own damage type or optional #minecraft:is_fire with required=false: {v}")
            continue
        if not isinstance(v, str):
            fail(f"{tp.name}: bad tag entry {v!r}")
            continue
        if v.startswith(f"{NS}:"):
            fail(f"{tp.name}: own damage type {v} must be required=false (Horizon resolves damage tags before mod types)")
        if "neoforge:" in v or v.startswith("#c:") or (v.startswith("#") and ":" not in v):
            fail(f"{tp.name}: unresolved tag ref {v}")
ba = MOD / "data" / "minecraft" / "tags" / "damage_type" / "bypasses_armor.json"
if not ba.is_file():
    fail("missing data/minecraft/tags/damage_type/bypasses_armor.json")
else:
    vals = {v["id"] for v in (load(ba) or {}).get("values", []) if isinstance(v, dict)}
    want = {f"{NS}:{d}" for d in ("bleeding", "detonation", "fire_damage", "cold_damage")}
    if vals != want:
        fail(f"bypasses_armor values mismatch: {sorted(vals ^ want)}")
    if (load(ba) or {}).get("replace") is not False:
        fail("bypasses_armor must have replace=false (merge)")

# ---- namespaces / manifest -------------------------------------------------------------------------
for ns_dir in (MOD / "data").iterdir():
    if ns_dir.name not in {NS, "minecraft"}:
        fail(f"foreign data namespace {ns_dir.name}")
for ns_dir in (MOD / "assets").iterdir():
    if ns_dir.name != NS:
        fail(f"foreign assets namespace {ns_dir.name}")
toml = (MOD / "horizon-mod.toml").read_text(encoding="utf-8")
for bad in ("neoforge", "curios", "patchouli", "jei"):
    if bad in toml.lower().replace("neoforge (", ""):
        fail(f"horizon-mod.toml declares foreign namespace {bad}")

# ---- attribute lang (22) -------------------------------------------------------------------------------
rules = (MOD / "src" / "rules.rs").read_text(encoding="utf-8")
paths = [ln.split('"')[1] for ln in rules.splitlines() if ln.strip().startswith("path: ")]
if len(paths) != 22:
    fail(f"rules.rs declares {len(paths)} attributes, expected 22")
for pth in paths:
    if f"attribute.name.{NS}.{pth}" not in lang:
        fail(f"lang: missing attribute.name.{NS}.{pth}")
if "apothic_attributes.sounds" in lang:
    pass
for needed in ("apothic_attributes/sounds.json", "apothic_attributes/sounds/dodge.ogg", "apothic_attributes/particles/apoth_crit.json"):
    if not (MOD / "assets" / needed).is_file():
        fail(f"missing asset {needed}")

# ---- NOTICE bundled in the .hmod --------------------------------------------------------------------------
if not (MOD / "NOTICE").is_file():
    fail("mod/NOTICE missing (PERMISSIVE_EXTRACT attribution)")
if len(sys.argv) > 1:
    with zipfile.ZipFile(sys.argv[1]) as z:
        names = set(z.namelist())
        if "NOTICE" not in names and "mod/NOTICE" not in names:
            fail("NOTICE not packed inside .hmod")
        else:
            body = z.read("NOTICE" if "NOTICE" in names else "mod/NOTICE").decode("utf-8")
            if "MIT" not in body or "Shadows_of_Fire" not in body:
                fail("packed NOTICE lacks MIT / author attribution")
        for must in (
            "data/minecraft/tags/damage_type/bypasses_armor.json",
            f"data/{NS}/damage_type/bleeding.json",
        ):
            if must not in names:
                fail(f".hmod missing {must}")
        print(f"hmod entries: {len(names)}; NOTICE packed: {'NOTICE' in names or 'mod/NOTICE' in names}")

if errors:
    print("CONTENT AUDIT FAILED:")
    for e in errors:
        print("  -", e)
    sys.exit(1)
print(
    f"content audit OK: {len(EFFECTS)} mob_effects, {len(potions)} potions, {len(recipes)} recipes, "
    f"{len(DT)} damage_types, {len(tag_files)} tags, {len(paths)} attributes"
)
