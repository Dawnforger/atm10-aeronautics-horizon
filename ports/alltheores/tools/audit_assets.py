#!/usr/bin/env python3
"""Static creative-tab / texture audit for AllTheOres (ARR_USE_JAR).

Checks every id in the creative tab (+ 23 molten fluids) against:
  mod/assets/alltheores/items/<id>.json -> model -> (jar | vanilla) model chain -> textures (jar | vanilla)
and verifies `assets/minecraft/atlases/blocks.json` covers every referenced alltheores texture.
Exit code != 0 on any problem.
"""
from __future__ import annotations
import json, sys, zipfile
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
JAR = Path("/home/dawn/Desktop/atm10A server files/mods/alltheores-3.2.0_neoforge_1.21.1.jar")
NS = "alltheores"
VANILLA_MODELS = {"minecraft:item/generated", "minecraft:block/cube_all", "minecraft:item/lava_bucket",
                  "minecraft:item/water_bucket", "minecraft:block/cube_bottom_top"}
VANILLA_TEX_PREFIXES = ("minecraft:",)


def main() -> int:
    errs: list[str] = []
    z = zipfile.ZipFile(JAR)
    names = set(z.namelist())
    tab = json.loads((PORT / "mod/data/alltheores/horizon/creative_tab/alltheores.json").read_text())
    ids = [i.split(":", 1)[1] for i in tab["items"]]
    fluids = sorted(p.stem for p in (PORT / "mod/data/alltheores/horizon/fluid").glob("molten_*.json"))
    need_tex: set[str] = set()

    def model_chain(mid: str, owner: str):
        ns, path = mid.split(":", 1)
        if mid in VANILLA_MODELS:
            return
        if ns != NS:
            errs.append(f"{owner}: model {mid} outside {NS} and not known vanilla"); return
        f = f"assets/{NS}/models/{path}.json"
        if f not in names:
            errs.append(f"{owner}: missing jar model {f}"); return
        m = json.loads(z.read(f))
        if "loader" in m:
            errs.append(f"{owner}: model {mid} uses custom loader {m['loader']}"); return
        if "parent" in m:
            model_chain(m["parent"] if ":" in m["parent"] else "minecraft:" + m["parent"], owner)
        for k, t in (m.get("textures") or {}).items():
            if t.startswith("#"): continue
            tns, tp = (t.split(":", 1) if ":" in t else ("minecraft", t))
            if tns == NS:
                if f"assets/{NS}/textures/{tp}.png" not in names:
                    errs.append(f"{owner}: missing jar texture {t} (model {mid})")
                else:
                    need_tex.add(f"{NS}:{tp}")
            elif tns != "minecraft":
                errs.append(f"{owner}: foreign texture {t}")

    for i in sorted(set(ids)):
        f = PORT / f"mod/assets/{NS}/items/{i}.json"
        if not f.exists():
            errs.append(f"{i}: missing items/{i}.json"); continue
        d = json.loads(f.read_text())
        mm = d["model"]
        if mm.get("type") != "minecraft:model":
            errs.append(f"{i}: unexpected item model type {mm.get('type')}"); continue
        model_chain(mm["model"], i)
    for fl in fluids:
        need_tex.update({f"{NS}:block/fluid/molten_metal", f"{NS}:block/fluid/molten_metal_flow"})
    # lang keys (block.* for blocks, item.* otherwise) served by the jar layer
    lang = json.loads(z.read(f"assets/{NS}/lang/en_us.json"))
    block_ids = {p.stem for p in (PORT / "mod/data/alltheores/loot_table/blocks").glob("*.json")}
    for i in sorted(set(ids)):
        key = ("block." if i in block_ids else "item.") + f"{NS}.{i}"
        if key not in lang:
            errs.append(f"{i}: missing lang key {key}")
    for fl in fluids:
        if f"fluid_type.{NS}.{fl}_type" not in lang:
            errs.append(f"{fl}: missing fluid_type lang key")
    # blockstates
    for b in sorted(n for n in names if n.startswith(f"assets/{NS}/blockstates/") and n.endswith(".json")):
        bs = json.loads(z.read(b))
        for v in (bs.get("variants") or {}).values():
            model_chain(v["model"], b)
    atlas = json.loads((PORT / "mod/assets/minecraft/atlases/blocks.json").read_text()) if (PORT / "mod/assets/minecraft/atlases/blocks.json").exists() else {"sources": []}
    have = {s["resource"] for s in atlas["sources"] if s.get("type", "").endswith("single")}
    for t in sorted(need_tex - have):
        errs.append(f"atlas missing {t}")
    for t in sorted(have - {f"{NS}:{n[len(f'assets/{NS}/textures/'):-4]}" for n in names if n.endswith('.png')}):
        errs.append(f"atlas lists nonexistent texture {t}")
    # ARR: no byte-copied upstream assets in mod/assets
    for p in (PORT / "mod/assets").rglob("*"):
        if p.is_file():
            rel = "assets/" + str(p.relative_to(PORT / "mod/assets"))
            if rel in names and z.read(rel) == p.read_bytes():
                errs.append(f"ARR leak: {rel} byte-identical to upstream")
    print(f"items checked={len(set(ids))} fluids={len(fluids)} textures_needed={len(need_tex)} atlas_entries={len(have)} errors={len(errs)}")
    for e in errs[:60]: print("  ", e)
    return 1 if errs else 0

if __name__ == "__main__":
    sys.exit(main())
