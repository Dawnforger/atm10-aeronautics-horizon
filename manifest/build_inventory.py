#!/usr/bin/env python3
"""Audit all ATM10 Aeronautics jars against Horizon's registry and partition into waves.

Produces:
  manifest/atm10a_inventory.json
  manifest/PORTING_BOARD.md
"""
import glob
import hashlib
import io
import json
import os
import re
import zipfile
from collections import Counter
from pathlib import Path

ROOT = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
MANIFEST_DIR = ROOT / "manifest"
PORTS_DIR = ROOT / "ports"
DIST_DIR = ROOT / "dist"

JAR_DIRS = [
    ("server", Path("/home/dawn/Desktop/atm10A server files/mods")),
    ("client", Path("/home/dawn/Desktop/atm10A client-only mods")),
]
REG_TOML_DIR = Path("/home/dawn/Documents/Claude/occultism-port/.work/horizon-mods/mods")
INDEX_JSON = Path("/home/dawn/.local/share/horizon/mod-browser/horizon-index.json")

# Performance, shader, memory, crash, launcher, network-fix, client-loading-screen, or Java-specific mods
DISREGARDED_PERF_INFRA = {
    "sodium",
    "sodium_extra",
    "iris",
    "ferritecore",
    "immediatelyfast",
    "modernfix",
    "alltheleaks",
    "invasiveopts",
    "fastbench",
    "fastfurnace",
    "fastsuite",
    "aiimprovements",
    "flickerfix",
    "pipezlagfix",
    "modelfix",
    "spark",
    "observable",
    "crash_assistant",
    "crashutilities",
    "connectivity",
    "cupboard",
    "memorysettings",
    "yeetusexperimentus",
    "bcc",
    "borderlesswindow",
    "drippyloadingscreen",
    "fancymenu",
    "justzoom",
    "notenoughanimations",
    "rebind_narrator",
    "nochatreports",
    "neo_auth",
    "lmft",
    "openloader",
    "ftbquestslangsplitter",
    "darkmodeeverywhere",
    "simplebackups",
    "getittogetherdrops",
    "heyberryshutup",
    "novillagerdm",
    "netherportalfix",
    "sound_physics_remastered",
}

# Pure Java/NeoForge mod-loader libraries, config libs, animation/UI libs, JEI/KubeJS glue
LIBRARY_OR_COMPAT_INLINED = {
    "kotlinforforge",
    "mezz_config",
    "edivadlib",
    "cryonicconfig",
    "deimos",
    "melody",
    "caelus",
    "glodium",
    "searchables",
    "supermartijn642configlib",
    "supermartijn642corelib",
    "prickle",
    "lionfishapi",
    "athena",
    "azimuth",
    "silentlib",
    "monolib",
    "cristellib",
    "playeranimator",
    "smartbrainlib",
    "cucumber",
    "ctm",
    "curios",
    "jupiter",
    "octolib",
    "commoncapabilities",
    "placebo",
    "blockui",
    "uranus",
    "bookshelf",
    "resourcefulconfig",
    "resourcefullib",
    "yungsapi",
    "framework",
    "aaron",
    "geckolib",
    "brandonscore",
    "titanium",
    "yet_another_config_lib_v3",
    "lithostitched",
    "architectury",
    "mcjtylib",
    "rhino",
    "ftblibrary",
    "konkrete",
    "modonomicon",
    "tesseract_api",
    "fusion",
    "owo",
    "codechickenlib",
    "polylib",
    "balm",
    "cloth_config",
    "cyclopscore",
    "zerocore",
    "moonlight",
    "craterlib",
    "ldlib2",
    "valhelsia_core",
    "guideme",
    "patchouli",
    "kubejs",
    "kubejstweaks",
    "kubejs_enderio",
    "occultism_kubejs",
    "theurgy_kubejs",
    "ponderjs",
    "ftbxmodcompat",
    "ae2jeiintegration",
    "refinedstorage_jei_integration",
    "jei_mekanism_multiblocks",
    "jearchaeology",
    "jeistuff",
    "ftbjeiextras",
    "oracle_index",
    "moogs_structure_lib",
}

MANUAL_ALIASES = {
    "appliedenergistics2": "ae2_horizon",
    "ae2": "ae2_horizon",
    "occultism": "occultism_horizon",
    "bigreactors": "bigreactors",
    "extremereactors": "bigreactors",
    "baubleyheartcanisters": "bhc",
    "bhc": "bhc",
    "silentgear": "silentgear",
    "create": "create_reborn",
    "createaddition": "createaddition",
    "createenchantmentindustry": "createenchantmentindustry",
    "refinedstorage": "refined_storage_horizon",
    "refinedstoragequartzarsenal": "refinedstorage_quartz_arsenal",
    "refinedtypes": "refinedtypes",
    "betterfortresses": "betterfortresses",
    "betterstrongholds": "betterstrongholds",
    "betterwitchhuts": "betterwitchhuts",
    "yungsbetternetherfortresses": "betterfortresses",
    "yungsbetterstrongholds": "betterstrongholds",
    "yungsbetterwitchhuts": "betterwitchhuts",
    "yungsextras": "yungsextras",
    "superfactorymanager": "sfm",
    "sfm": "sfm",
    "theundergarden": "undergarden",
    "undergarden": "undergarden",
    "witherskeletontweaks": "wstweaks",
    "wstweaks": "wstweaks",
    "extremesoundmuffler": "extremesoundmuffler",
    "constructionsticks": "constructionstick",
    "constructionstick": "constructionstick",
    "arsnouveau": "ars_nouveau",
    "enderio": "enderio",
    "enderstorage": "enderstorage",
    "sophisticatedcore": "sophisticatedcore",
    "chisel": "chisel",
    "botanypots": "botanypots",
    "bridgingmod": "bridgingmod",
    "actuallyadditions": "actuallyadditions",
    "additionallights": "additional_lights",
    "allthearcanistgear": "allthearcanistgear",
    "apothicenchanting": "apothic_enchanting",
    "apothicspawners": "apothic_spawners",
    "appleskin": "appleskin_hzn",
    "artifacts": "artifacts",
    "bellsandwhistles": "bellsandwhistles",
    "bibliocraft": "bibliocraft",
    "buildinggadgets2": "buildinggadgets2",
    "bwncr": "bwncr",
    "charginggadgets": "charginggadgets",
    "cloudglass": "cloudglass",
    "clumps": "clumps",
    "controlling": "controlling",
    "accelerateddecay": "accelerateddecay",
}

PERMISSIVE_KEYWORDS = [
    "mit",
    "apache",
    "lgpl",
    "gpl",
    "mpl",
    "bsd",
    "cc0",
    "unlicense",
    "wtfpl",
    "public domain",
    "cc-by",
    "cc by",
    "academic free",
]
ARR_KEYWORDS = [
    "all rights reserved",
    "arr",
    "dsmsl",
    "proprietary",
    "custom",
    "polyform",
    "tr7zw",
    "terrarium",
    "supplementaries team",
    "stardust labs",
    "no derivatives",
    "nc-nd",
    "blu's license",
]

# Wave categorization hints
WAVE6_AERO_MEGA = {
    "aeronautics_bundled",
    "createthrusters_bundled",
    "createpropulsion",
    "aeroworks",
    "createdeliveryrequired",
    "simulatedcoasters",
    "sable",
    "oritechsablecompat",
    "waystonessable",
    "functionalstoragecreateaero",
    "immersiveengineering",
    "railcraft",
    "supplementaries",
    "cataclysm",
    "excessive_utilities",
    "aether",
    "twilightforest",
    "deeperdarker",
    "draconicevolution",
    "mahoutsukai",
    "mffs",
    "stevescarts",
}

WAVE3_TECH_ADDONS = {
    "ae2ct",
    "ae2importexportcard",
    "ae2netanalyser",
    "ae2wtlib",
    "aeinfinitybooster",
    "advanced_ae",
    "expandedae",
    "extendedae",
    "megacells",
    "merequester",
    "appmek",
    "arseng",
    "polyeng",
    "cabletiers",
    "extrastorage",
    "interdimensionalwirelesstransmitter",
    "refinedstorage_curios_integration",
    "refinedstorage_mekanism_integration",
    "universalgrid",
    "mekanisticrouters",
    "oritechthings",
    "mysticalautomation",
    "mysticalcustomization",
    "botanypotsmystical",
    "enderrf",
    "energymeter",
    "pipez",
    "wirelesschargers",
    "solargeneration",
    "retrofactorymanager",
    "dysoncubeproject",
    "integratedscripting",
    "integratedterminals",
    "integrateddynamics",
    "integratedtunnels",
    "rftoolsbase",
    "rftoolsbuilder",
    "rftoolspower",
    "rftoolsstorage",
    "rftoolsutility",
    "xnet",
    "pneumaticcraft",
    "oritech",
    "extended_industrialization",
    "industrialforegoing",
    "laserio",
    "modular_routers",
    "compactmachines",
    "entangled",
    "rangedpumps",
    "itemcollectors",
    "cobblegengalore",
    "mob_grinding_utils",
    "fluxnetworks",
    "logisticsnetworks",
    "createstockbridge",
    "bits_n_bobs",
    "create_dragons_plus",
    "numismatics",
    "create_aquatic_ambitions",
    "rechiseledcreate",
    "xycraft_core",
    "xycraft_machines",
    "xycraft_override",
    "xycraft_world",
    "productivemetalworks",
    "sgearmetalworks",
    "productivebees",
    "modularbees",
    "productivetrees",
    "powah",
}

WAVE4_MAGIC_WORLD = {
    "ars_additions",
    "ars_creo",
    "ars_elemancy",
    "ars_elemental",
    "ars_ocultas",
    "ars_polymorphia",
    "ars_technica",
    "ars_unification",
    "not_enough_glyphs",
    "starbunclemania",
    "apotheosis",
    "apothic_attributes",
    "allthemodium",
    "alltheores",
    "allthetweaks",
    "allthecompressed",
    "atmcompat",
    "forbidden_arcanus",
    "evilcraft",
    "theurgy",
    "relics",
    "reliquary",
    "reliquified_artifacts",
    "potionsmaster",
    "pylons",
    "tempad",
    "tiab",
    "waystones",
    "epitaphs",
    "trophymanager",
    "regions_unexplored",
    "livingthings",
    "sussysniffers",
    "illagerwarship",
    "hellish_trials",
    "repeatable_trial_vaults",
    "dummmmmmy",
    "redstonepen",
    "shiny",
    "camol",
}

WAVE5_STORAGE_DECOR = {
    "sophisticatedbackpacks",
    "sophisticatedstorage",
    "sophisticateditemactions",
    "sophisticatedstoragecreateintegration",
    "pocketstorage",
    "utilityvest",
    "cookingforblockheads",
    "farmingforblockheads",
    "easy_villagers",
    "refurbished_furniture",
    "domum_ornamentum",
    "structurize",
    "chipped",
    "rechiseled",
    "rechiseled_chipped",
    "connectedglass",
    "crystalix",
    "dyenamics",
    "dyenamicsandfriends",
    "everythingcopper",
    "luminax",
    "simplylight",
    "xtonesreworked",
    "storagedelight",
    "sushigocrafting",
    "herbsandharvest",
    "merrymaking",
    "mcwbridges",
    "mcwfurnitures",
    "mcwholidays",
    "mcwlights",
    "mcwroofs",
    "mcwstairs",
    "mcwwindows",
    "sawmill",
    "botanytrees",
    "trashcans",
    "trashslot",
    "crafting_on_a_stick",
    "craftingtweaks",
    "elevatorid",
    "treetap",
    "shrink",
    "cosmeticarmorreworked",
    "colorfulhearts",
    "overloadedarmorbar",
    "solcarrot",
    "ftbchunks",
    "ftbessentials",
    "ftbfiltersystem",
    "ftbquests",
    "ftbranks",
    "ftbteams",
    "ftbultimine",
    "journeymap",
    "naturescompass",
    "explorerscompass",
    "polymorph",
    "almostunified",
    "torchmaster",
    "securitycraft",
}


def norm(s: str) -> str:
    return re.sub(r"[^a-z0-9]", "", str(s).lower())


def load_registry() -> dict[str, dict]:
    ported_map: dict[str, dict] = {}

    if INDEX_JSON.exists():
        idx = json.loads(INDEX_JSON.read_text(encoding="utf-8", errors="replace"))
        for p in idx.get("projects", []):
            rid = p.get("id", "")
            rname = p.get("name", rid)
            entry = {"id": rid, "name": rname, "kind": p.get("kind", "")}
            for k in [rid, rname, rid.replace("_horizon", ""), rid.replace("_hzn", ""), rid.replace("_port", "")]:
                nk = norm(k)
                if nk:
                    ported_map.setdefault(nk, entry)

    for p in glob.glob(str(REG_TOML_DIR / "*.toml")):
        slug = Path(p).stem
        txt = Path(p).read_text(encoding="utf-8", errors="replace")
        id_m = re.search(r'^id\s*=\s*"([^"]+)"', txt, re.M)
        name_m = re.search(r'^name\s*=\s*"([^"]+)"', txt, re.M)
        kind_m = re.search(r'^kind\s*=\s*"([^"]+)"', txt, re.M)
        ns_m = re.search(r"^namespaces\s*=\s*\[([^\]]*)\]", txt, re.M)
        rid = id_m.group(1) if id_m else slug
        rname = name_m.group(1) if name_m else slug
        kind = kind_m.group(1) if kind_m else ""
        entry = {"id": rid, "name": rname, "kind": kind}
        candidates = [
            slug,
            rid,
            rname,
            rid.replace("_horizon", ""),
            rid.replace("_hzn", ""),
            rid.replace("_port", ""),
        ]
        if ns_m:
            candidates.extend(re.findall(r'"([^"]+)"', ns_m.group(1)))
        for m in re.finditer(
            r"modrinth\.com/mod/([a-zA-Z0-9_-]+)|curseforge\.com/minecraft/mc-mods/([a-zA-Z0-9_-]+)",
            txt,
        ):
            candidates.append(m.group(1) or m.group(2))
        for k in candidates:
            nk = norm(k)
            if nk:
                ported_map.setdefault(nk, entry)

    return ported_map


def classify_license(lic: str) -> str:
    low = (lic or "").lower()
    if any(k in low for k in ("all rights reserved", "arr", "dsmsl", "nc-nd", "polyform", "tr7zw", "terrarium", "stardust labs")):
        return "ARR_USE_JAR"
    if any(k in low for k in PERMISSIVE_KEYWORDS):
        # Mixed licenses that say "Assets: All Rights Reserved" should use external jar for assets
        if "assets" in low and ("all rights" in low or "arr" in low):
            return "ARR_USE_JAR"
        return "PERMISSIVE_EXTRACT"
    if any(k in low for k in ARR_KEYWORDS):
        return "ARR_USE_JAR"
    return "ARR_USE_JAR"


def sha512_file(path: Path) -> str:
    h = hashlib.sha512()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def inspect_jar_meta(jar_path: Path, side: str) -> dict:
    base = re.split(r"[-_]\d|\+mc|[-_]neoforge|[-_]mc1|[-_]1\.21|[-_]universal", jar_path.stem, maxsplit=1)[0]
    mod_id = ""
    display = ""
    version = ""
    lic = ""
    url = ""
    authors = ""
    nested_jars = []
    classes = 0
    data_files = 0
    asset_files = 0
    namespaces = set()
    loader = "unknown"

    with zipfile.ZipFile(jar_path) as z:
        names = z.namelist()
        classes = sum(1 for n in names if n.endswith(".class"))
        for n in names:
            if n.startswith("data/") and not n.endswith("/"):
                data_files += 1
                parts = n.split("/")
                if len(parts) > 2 and parts[1] != "minecraft" and parts[1] != "c" and parts[1] != "neoforge":
                    namespaces.add(parts[1])
            elif n.startswith("assets/") and not n.endswith("/"):
                asset_files += 1
                parts = n.split("/")
                if len(parts) > 2 and parts[1] != "minecraft":
                    namespaces.add(parts[1])

        # Nested jarjar jars (e.g. create-aeronautics-bundled)
        for n in names:
            if n.startswith("META-INF/jarjar/") and n.endswith(".jar"):
                try:
                    raw = z.read(n)
                    with zipfile.ZipFile(io.BytesIO(raw)) as nz:
                        nnames = nz.namelist()
                        ncls = sum(1 for x in nnames if x.endswith(".class"))
                        ndat = sum(1 for x in nnames if x.startswith("data/") and not x.endswith("/"))
                        nast = sum(1 for x in nnames if x.startswith("assets/") and not x.endswith("/"))
                        nid = Path(n).stem
                        ntoml = next((x for x in ("META-INF/neoforge.mods.toml", "META-INF/mods.toml") if x in nnames), None)
                        if ntoml:
                            ntxt = nz.read(ntoml).decode("utf-8", errors="replace")
                            m = re.search(r'^\s*modId\s*=\s*"([^"]+)"', ntxt, re.M)
                            if m:
                                nid = m.group(1)
                        nested_jars.append(
                            {"file": Path(n).name, "mod_id": nid, "classes": ncls, "data": ndat, "assets": nast}
                        )
                except Exception as exc:
                    nested_jars.append({"file": Path(n).name, "error": str(exc)})

        toml_name = next((n for n in ("META-INF/neoforge.mods.toml", "META-INF/mods.toml") if n in names), None)
        if toml_name:
            loader = "neoforge" if "neoforge" in toml_name else "forge"
            txt = z.read(toml_name).decode("utf-8", errors="replace")
            m_id = re.search(r'^\s*modId\s*=\s*"([^"]+)"', txt, re.M)
            m_disp = re.search(r'^\s*displayName\s*=\s*"([^"]+)"', txt, re.M)
            m_ver = re.search(r'^\s*version\s*=\s*"([^"]+)"', txt, re.M)
            m_lic = re.search(r'^\s*license\s*=\s*"([^"]+)"', txt, re.M)
            m_auth = re.search(r'^\s*authors\s*=\s*"([^"]+)"', txt, re.M)
            m_url = re.search(r'^\s*(?:displayURL|issueTrackerURL)\s*=\s*"([^"]+)"', txt, re.M)
            mod_id = m_id.group(1) if m_id else ""
            display = m_disp.group(1) if m_disp else ""
            version = m_ver.group(1) if m_ver else ""
            lic = m_lic.group(1) if m_lic else ""
            authors = m_auth.group(1) if m_auth else ""
            url = m_url.group(1) if m_url else ""
        elif "fabric.mod.json" in names:
            loader = "fabric"
            fj = json.loads(z.read("fabric.mod.json").decode("utf-8", errors="replace"))
            mod_id = fj.get("id", "")
            display = fj.get("name", "")
            version = str(fj.get("version", ""))
            lic_v = fj.get("license", "")
            lic = ", ".join(lic_v) if isinstance(lic_v, list) else str(lic_v)
            authors_v = fj.get("authors", [])
            authors = ", ".join(a if isinstance(a, str) else a.get("name", "") for a in authors_v)
            url = str((fj.get("contact") or {}).get("sources") or (fj.get("contact") or {}).get("homepage") or "")

    eff_id = mod_id or base.lower().replace("-", "_").replace(" ", "_")
    # Handle duplicate mod_id jars like the three Moog's structure packs
    port_slug = norm(eff_id)
    if eff_id == "moogs_structures":
        if "End" in jar_path.name:
            port_slug = "moogs_end_structures"
        elif "Soaring" in jar_path.name:
            port_slug = "moogs_soaring_structures"
        elif "Voyager" in jar_path.name:
            port_slug = "moogs_voyager_structures"
        elif "Lib" in jar_path.name:
            port_slug = "moogs_structure_lib"
    else:
        port_slug = re.sub(r"[^a-z0-9_]", "_", eff_id.lower()).strip("_")

    return {
        "port_id": port_slug,
        "mod_id": eff_id,
        "name": display or base,
        "version": version,
        "side": side,
        "loader": loader,
        "jar_file": jar_path.name,
        "jar_path": str(jar_path),
        "license": lic or "Unknown",
        "asset_policy": classify_license(lic or ""),
        "authors": authors,
        "url": url,
        "classes": classes,
        "nested_classes": sum(nj.get("classes", 0) for nj in nested_jars),
        "data_files": data_files,
        "nested_data_files": sum(nj.get("data", 0) for nj in nested_jars),
        "asset_files": asset_files,
        "nested_asset_files": sum(nj.get("assets", 0) for nj in nested_jars),
        "namespaces": sorted(namespaces),
        "nested_jars": nested_jars,
    }


def assign_wave(rec: dict) -> int:
    pid = rec["port_id"]
    mid = rec["mod_id"]
    total_cls = rec["classes"] + rec["nested_classes"]
    total_data = rec["data_files"] + rec["nested_data_files"]
    if pid in WAVE6_AERO_MEGA or mid in WAVE6_AERO_MEGA:
        return 6
    if total_cls == 0 and total_data > 0:
        return 1
    if total_cls <= 15 and total_data > 0 and rec["nested_jars"] == []:
        return 1
    if pid in WAVE3_TECH_ADDONS or mid in WAVE3_TECH_ADDONS:
        return 3
    if pid in WAVE4_MAGIC_WORLD or mid in WAVE4_MAGIC_WORLD:
        return 4
    if pid in WAVE5_STORAGE_DECOR or mid in WAVE5_STORAGE_DECOR:
        return 5
    if total_cls <= 90 and not rec["nested_jars"]:
        return 2
    if total_cls <= 320:
        return 3
    if total_cls <= 650:
        return 5
    return 6


def main():
    MANIFEST_DIR.mkdir(parents=True, exist_ok=True)
    PORTS_DIR.mkdir(parents=True, exist_ok=True)
    DIST_DIR.mkdir(parents=True, exist_ok=True)

    ported_map = load_registry()
    records = []

    for side, d in JAR_DIRS:
        for jar_path in sorted(d.glob("*.jar")):
            rec = inspect_jar_meta(jar_path, side)
            # Determine category
            matched = None
            base = re.split(r"[-_]\d|\+mc|[-_]neoforge|[-_]mc1|[-_]1\.21|[-_]universal", jar_path.stem, maxsplit=1)[0]
            alias_target = MANUAL_ALIASES.get(norm(rec["mod_id"])) or MANUAL_ALIASES.get(norm(rec["port_id"]))
            for cand in [alias_target, rec["mod_id"], rec["port_id"], rec["name"], base]:
                if cand and norm(cand) in ported_map:
                    matched = ported_map[norm(cand)]
                    break
            # Avoid false positive matching for Moog's structure packs
            if rec["port_id"] in {"moogs_end_structures", "moogs_soaring_structures", "moogs_voyager_structures"}:
                matched = None
            # Avoid matching libs incorrectly when exact port_id is in disregard/lib
            if rec["port_id"] in DISREGARDED_PERF_INFRA or rec["mod_id"] in DISREGARDED_PERF_INFRA:
                rec["category"] = "disregarded_perf_infra"
                rec["wave"] = 0
                rec["registry_match"] = matched["id"] if matched else None
            elif rec["port_id"] in LIBRARY_OR_COMPAT_INLINED or rec["mod_id"] in LIBRARY_OR_COMPAT_INLINED:
                rec["category"] = "library_or_compat_inlined"
                rec["wave"] = 0
                rec["registry_match"] = matched["id"] if matched else None
            elif matched:
                rec["category"] = "already_ported"
                rec["wave"] = 0
                rec["registry_match"] = f"{matched['id']} ({matched['name']})"
            else:
                rec["category"] = "to_port"
                rec["wave"] = assign_wave(rec)
                rec["registry_match"] = None
                rec["mode"] = "content" if (rec["classes"] + rec["nested_classes"] == 0) else "native"

            # Pull live status from ports/<id>/STATUS.json if present
            status_path = PORTS_DIR / rec["port_id"] / "STATUS.json"
            if status_path.exists():
                try:
                    rec["port_status"] = json.loads(status_path.read_text(encoding="utf-8"))
                except Exception:
                    rec["port_status"] = None
            else:
                rec["port_status"] = None

            records.append(rec)

    # Ensure unique port_id
    seen = Counter()
    for r in records:
        seen[r["port_id"]] += 1
        if seen[r["port_id"]] > 1:
            r["port_id"] = f"{r['port_id']}_{seen[r['port_id']]}"

    counts = Counter(r["category"] for r in records)
    wave_counts = Counter(r["wave"] for r in records if r["category"] == "to_port")
    policy_counts = Counter(r["asset_policy"] for r in records if r["category"] == "to_port")

    summary = {
        "total_jars": len(records),
        "categories": dict(counts),
        "waves": {str(k): wave_counts[k] for k in sorted(wave_counts)},
        "asset_policies": dict(policy_counts),
        "horizon_pin": {
            "nightly": "nightly-2026-12-25-0342a42",
            "game": "26.4.1",
            "horizon": "0342a42bd8279d6d5ba4b06ef6f3271b797f5667",
            "mixins": "4b21053b491513f3991272cca1898e39889de06c",
        },
        "mods": records,
    }

    (MANIFEST_DIR / "atm10a_inventory.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")

    # Write Markdown dashboard
    wave_titles = {
        1: "Wave 1 — Content, Data-Driven & Micro Mods",
        2: "Wave 2 — Small/Medium Utility & Gameplay Mods",
        3: "Wave 3 — Tech, AE2, RS, Mekanism & Automation Addons",
        4: "Wave 4 — Magic, Ars, Apotheosis, ATM & World Mods",
        5: "Wave 5 — Major Storage, Decor, Macaw's & FTB Mods",
        6: "Wave 6 — Create Aeronautics Ecosystem & Mega-Mods",
    }

    lines = [
        "# ATM10 Aeronautics → Horizon Porting Board",
        "",
        f"Pinned target: **Horizon Nightly `nightly-2026-12-25-0342a42`** (`0342a42`, MC `26.4.1`, mixins `4b21053`).",
        "",
        "## Summary",
        "",
        "| Category | Count |",
        "|---|---|",
        f"| Total ATM10A Jars | **{len(records)}** |",
        f"| Already Ported (in Horizon Registry) | {counts['already_ported']} |",
        f"| Disregarded (Perf / Shader / Infra / Java-only) | {counts['disregarded_perf_infra']} |",
        f"| Libraries / Compat / KubeJS / JEI Glue (inlined) | {counts['library_or_compat_inlined']} |",
        f"| **To Port** | **{counts['to_port']}** |",
        "",
        f"Asset policy breakdown among `to_port`: `{policy_counts['PERMISSIVE_EXTRACT']}` permissive extract, `{policy_counts['ARR_USE_JAR']}` ARR / external `use-jar`.",
        "",
        "| Wave | Description | Total | Verified | Built | In Progress / Pending | Failed |",
        "|---|---|---|---|---|---|---|",
    ]
    for w in range(1, 7):
        wmods = [r for r in records if r["category"] == "to_port" and r["wave"] == w]
        verified = sum(1 for r in wmods if (r.get("port_status") or {}).get("status") == "verified")
        built = sum(1 for r in wmods if (r.get("port_status") or {}).get("status") in {"built", "check_passed"})
        failed = sum(1 for r in wmods if (r.get("port_status") or {}).get("status") == "failed")
        pend = len(wmods) - verified - built - failed
        lines.append(f"| {w} | {wave_titles[w].split(' — ')[1]} | {len(wmods)} | {verified} | {built} | {pend} | {failed} |")

    for w in range(1, 7):
        wmods = sorted(
            [r for r in records if r["category"] == "to_port" and r["wave"] == w],
            key=lambda x: (x["classes"] + x["nested_classes"], x["port_id"]),
        )
        lines.extend([
            "",
            f"## {wave_titles[w]} ({len(wmods)})",
            "",
            "| `port_id` | Name | Mode | Policy | Classes | Data | Assets | Status | Parity | Tests | Headless |",
            "|---|---|---|---|---:|---:|---:|---|---:|---|---|",
        ])
        for r in wmods:
            st = r.get("port_status") or {}
            status = st.get("status", "pending")
            parity = f"{st.get('parity_pct', 0)}%" if st else "-"
            tests = st.get("tests_summary", "-")
            hl = st.get("headless", "-")
            cls = r["classes"] + r["nested_classes"]
            dat = r["data_files"] + r["nested_data_files"]
            ast = r["asset_files"] + r["nested_asset_files"]
            lines.append(
                f"| `{r['port_id']}` | {r['name']} | {r.get('mode','native')} | {r['asset_policy']} | {cls} | {dat} | {ast} | {status} | {parity} | {tests} | {hl} |"
            )

    (MANIFEST_DIR / "PORTING_BOARD.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"Wrote {MANIFEST_DIR / 'atm10a_inventory.json'} and {MANIFEST_DIR / 'PORTING_BOARD.md'}")
    print(f"Total={len(records)} categories={dict(counts)} waves={dict(sorted(wave_counts.items()))}")


if __name__ == "__main__":
    main()
