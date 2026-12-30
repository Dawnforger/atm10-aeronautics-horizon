#!/usr/bin/env python3
"""Clean-room client assets for Allthemodium (ARR_USE_JAR).

Writes ONLY clean-room JSON (never copies upstream bytes):
  * `assets/allthemodium/items/<id>.json`  - MC 26.x item model definitions for every creative-tab id
  * `assets/allthemodium/models/item/*.json` - tiny clean-room models for items upstream has no model for
    (crushed_* ) and 2D GUI sprites for trident/shield (upstream parents `entity/trident` and
    `item/handheld shield` no longer exist in 26.x)
  * `assets/minecraft/atlases/blocks.json` - explicit `single` sources for every jar texture reachable
    from an item model or blockstate (the jar layer's textures are not auto-discovered by the atlas)

Every model/texture referenced is served by the `[[jar]]` layer (exact SHA-512) or by vanilla.
"""
from __future__ import annotations

import json
import shutil
import zipfile
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
ASSETS = PORT_DIR / "mod" / "assets"
NS = "allthemodium"
JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/allthemodium-3.2.1_mc_1.21.1.jar")
VANILLA_JAR = Path("/home/dawn/.local/share/horizon-launcher/linked-minecraft/versions/26.3/26.3.jar")

# Fluid buckets: NeoForge `fluid_container` loader is unsupported in Horizon -> vanilla bucket models.
BUCKET_MODELS = {
    "soul_lava_bucket": "minecraft:item/lava_bucket",
    "molten_allthemodium_bucket": "minecraft:item/lava_bucket",
    "molten_vibranium_bucket": "minecraft:item/lava_bucket",
    "molten_unobtainium_bucket": "minecraft:item/lava_bucket",
    "vapor_allthemodium_bucket": "minecraft:item/powder_snow_bucket",
    "vapor_vibranium_bucket": "minecraft:item/powder_snow_bucket",
    "vapor_unobtainium_bucket": "minecraft:item/powder_snow_bucket",
}
# Upstream has no model/texture for these (registered, lang key present): reuse the raw-ore sprite.
CRUSHED = {f"crushed_{t}": f"{NS}:item/raw_{t}" for t in ("allthemodium", "vibranium", "unobtainium")}
GUI_CONTEXTS = ["gui", "ground", "fixed", "on_shelf"]
FLIP = {
    "left_rotation": [0.0, 0.0, 0.0, 1.0],
    "right_rotation": [0.0, 0.0, 0.0, 1.0],
    "scale": [1.0, -1.0, -1.0],
    "translation": [0.0, 0.0, 0.0],
}


def _m(model: str) -> dict:
    return {"type": "minecraft:model", "model": model}


def special_defs() -> dict[str, dict]:
    """Item definitions with state-dependent models (26.x replaced `overrides` predicates)."""
    out: dict[str, dict] = {}
    out["allthemodium_bow"] = {
        "model": {
            "type": "minecraft:condition",
            "property": "minecraft:using_item",
            "on_false": _m(f"{NS}:item/allthemodium_bow"),
            "on_true": {
                "type": "minecraft:range_dispatch",
                "property": "minecraft:use_duration",
                "scale": 0.05,
                "fallback": _m(f"{NS}:item/allthemodium_bow_pulling_0"),
                "entries": [
                    {"threshold": 0.65, "model": _m(f"{NS}:item/allthemodium_bow_pulling_1")},
                    {"threshold": 0.9, "model": _m(f"{NS}:item/allthemodium_bow_pulling_2")},
                ],
            },
        }
    }
    cb = f"{NS}:item/unobtainium_crossbow"
    out["unobtainium_crossbow"] = {
        "model": {
            "type": "minecraft:select",
            "property": "minecraft:charge_type",
            "cases": [
                {"when": "arrow", "model": _m(f"{cb}_arrow")},
                {"when": "rocket", "model": _m(f"{cb}_firework")},
            ],
            "fallback": {
                "type": "minecraft:condition",
                "property": "minecraft:using_item",
                "on_false": _m(cb),
                "on_true": {
                    "type": "minecraft:range_dispatch",
                    "property": "minecraft:crossbow/pull",
                    "fallback": _m(f"{cb}_pulling_0"),
                    "entries": [
                        {"threshold": 0.58, "model": _m(f"{cb}_pulling_1")},
                        {"threshold": 1.0, "model": _m(f"{cb}_pulling_2")},
                    ],
                },
            },
        }
    }
    out["alloy_trident"] = {
        "model": {
            "type": "minecraft:select",
            "property": "minecraft:display_context",
            "cases": [{"when": GUI_CONTEXTS, "model": _m(f"{NS}:item/alloy_trident_gui")}],
            "fallback": {
                "type": "minecraft:condition",
                "property": "minecraft:using_item",
                "transformation": FLIP,
                "on_false": {
                    "type": "minecraft:special",
                    "base": "minecraft:item/trident_in_hand",
                    "model": {"type": "minecraft:trident"},
                },
                "on_true": {
                    "type": "minecraft:special",
                    "base": "minecraft:item/trident_throwing",
                    "model": {"type": "minecraft:trident"},
                },
            },
        }
    }
    out["vibranium_shield"] = {
        "model": {
            "type": "minecraft:select",
            "property": "minecraft:display_context",
            "cases": [{"when": GUI_CONTEXTS, "model": _m(f"{NS}:item/vibranium_shield_gui")}],
            "fallback": {
                "type": "minecraft:condition",
                "property": "minecraft:using_item",
                "transformation": FLIP,
                "on_false": {
                    "type": "minecraft:special",
                    "base": "minecraft:item/shield",
                    "model": {"type": "minecraft:shield"},
                },
                "on_true": {
                    "type": "minecraft:special",
                    "base": "minecraft:item/shield_blocking",
                    "model": {"type": "minecraft:shield"},
                },
            },
        }
    }
    return out


def clean_room_models() -> dict[str, dict]:
    models = {
        f"item/{k}": {"parent": "minecraft:item/generated", "textures": {"layer0": v}} for k, v in CRUSHED.items()
    }
    models["item/alloy_trident_gui"] = {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": f"{NS}:item/alloy_trident"},
    }
    models["item/vibranium_shield_gui"] = {
        "parent": "minecraft:item/generated",
        "textures": {"layer0": f"{NS}:item/vibranium_bigshield"},
    }
    return models


def _write(path: Path, obj: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n")


class Resolver:
    """Walks model chains across: clean-room models (this port), the jar layer, vanilla."""

    def __init__(self, local_models: dict[str, dict]):
        self.jar = zipfile.ZipFile(JAR_PATH)
        self.jar_names = set(self.jar.namelist())
        self.vanilla_names: set[str] = set()
        if VANILLA_JAR.exists():
            self.vanilla_names = set(zipfile.ZipFile(VANILLA_JAR).namelist())
        self.local = {f"{NS}:{k}": v for k, v in local_models.items()}
        self.textures: set[str] = set()
        self.errors: list[str] = []

    def jar_model(self, mid: str) -> dict | None:
        ns, p = mid.split(":", 1)
        f = f"assets/{ns}/models/{p}.json"
        return json.loads(self.jar.read(f)) if f in self.jar_names else None

    def walk(self, mid: str, owner: str, depth: int = 0) -> None:
        mid = mid if ":" in mid else f"minecraft:{mid}"
        ns, p = mid.split(":", 1)
        if ns == "minecraft":
            if p.startswith("builtin/"):
                return
            if self.vanilla_names and f"assets/minecraft/models/{p}.json" not in self.vanilla_names:
                self.errors.append(f"{owner}: vanilla model {mid} not in 26.x client jar")
            return
        if ns != NS:
            self.errors.append(f"{owner}: foreign model {mid}")
            return
        m = self.local.get(mid) or self.jar_model(mid)
        if m is None:
            self.errors.append(f"{owner}: missing model {mid}")
            return
        if "loader" in m:
            self.errors.append(f"{owner}: custom loader {m['loader']} in {mid}")
        if depth > 12:
            self.errors.append(f"{owner}: model parent cycle at {mid}")
            return
        if "parent" in m:
            self.walk(m["parent"], owner, depth + 1)
        for t in (m.get("textures") or {}).values():
            if t.startswith("#"):
                continue
            tns, tp = t.split(":", 1) if ":" in t else ("minecraft", t)
            if tns == NS:
                if f"assets/{NS}/textures/{tp}.png" not in self.jar_names:
                    self.errors.append(f"{owner}: texture {t} missing from jar (model {mid})")
                else:
                    self.textures.add(f"{NS}:{tp}")
            elif tns == "minecraft":
                if self.vanilla_names and f"assets/minecraft/textures/{tp}.png" not in self.vanilla_names:
                    self.errors.append(f"{owner}: vanilla texture {t} missing (model {mid})")
            else:
                self.errors.append(f"{owner}: foreign texture {t}")

    def walk_def(self, d: dict, owner: str) -> None:
        def rec(node: dict) -> None:
            t = node.get("type")
            if t == "minecraft:model":
                self.walk(node["model"], owner)
            elif t == "minecraft:special":
                self.walk(node["base"], owner)
            for k in ("on_true", "on_false", "fallback"):
                if isinstance(node.get(k), dict):
                    rec(node[k])
            for e in node.get("entries", []) or []:
                rec(e["model"])
            for c in node.get("cases", []) or []:
                rec(c["model"])

        rec(d["model"])

    def walk_blockstates(self) -> int:
        n = 0
        for name in sorted(self.jar_names):
            if not (name.startswith(f"assets/{NS}/blockstates/") and name.endswith(".json")):
                continue
            bs = json.loads(self.jar.read(name))
            owner = "blockstate:" + name.rsplit("/", 1)[1]
            if owner.startswith("blockstate:lootr_"):
                continue  # lootr:brushable loader variants are not declared by this port
            n += 1

            def vs(x):
                if isinstance(x, list):
                    for y in x:
                        vs(y)
                elif isinstance(x, dict) and "model" in x:
                    self.walk(x["model"], owner)

            for v in (bs.get("variants") or {}).values():
                vs(v)
            for mp in bs.get("multipart") or []:
                vs(mp["apply"])
        return n


def write_assets(tab_ids: list[str]) -> tuple[int, int]:
    ids = [i.split(":", 1)[1] for i in tab_ids]
    for sub in (ASSETS / NS / "items", ASSETS / NS / "models", ASSETS / "minecraft" / "atlases"):
        if sub.exists():
            shutil.rmtree(sub)
    models = clean_room_models()
    for k, v in models.items():
        _write(ASSETS / NS / "models" / f"{k}.json", v)
    res = Resolver(models)
    defs = special_defs()
    for i in ids:
        if i in defs:
            d = defs[i]
        elif i in BUCKET_MODELS:
            d = {"model": _m(BUCKET_MODELS[i])}
        elif i in CRUSHED:
            d = {"model": _m(f"{NS}:item/{i}")}
        elif res.jar_model(f"{NS}:item/{i}") is not None:
            d = {"model": _m(f"{NS}:item/{i}")}
        elif res.jar_model(f"{NS}:block/{i}") is not None:
            d = {"model": _m(f"{NS}:block/{i}")}
        else:
            raise SystemExit(f"{i}: no jar item/block model and no clean-room fallback")
        res.walk_def(d, i)
        _write(ASSETS / NS / "items" / f"{i}.json", d)
    res.walk_blockstates()
    if res.errors:
        raise SystemExit("asset resolution errors:\n  " + "\n  ".join(res.errors))
    _write(
        ASSETS / "minecraft" / "atlases" / "blocks.json",
        {"sources": [{"type": "single", "resource": t} for t in sorted(res.textures)]},
    )
    return len(ids), len(res.textures)
