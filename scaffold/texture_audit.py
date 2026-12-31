#!/usr/bin/env python3
"""Static texture, blockstate, model, MC 26.4.1 items/*.json, lang, and ARR leak auditor.

Usage:
  python3 scaffold/texture_audit.py <port_id...>
  python3 scaffold/texture_audit.py --all
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
import tomllib
import zipfile
from pathlib import Path
from typing import Any

ROOT = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
PORTS_DIR = ROOT / "ports"
DIST_DIR = ROOT / "dist"
INVENTORY_PATH = ROOT / "manifest" / "atm10a_inventory.json"
JARS_DIR = Path.home() / ".local" / "share" / "horizon" / "jars"

VANILLA_FURNACE_LIKE = {
    "minecraft:furnace",
    "minecraft:blast_furnace",
    "minecraft:smoker",
    "minecraft:barrel",
}

VANILLA_MACHINE_TEMPLATES = VANILLA_FURNACE_LIKE | {
    "minecraft:chest",
    "minecraft:trapped_chest",
    "minecraft:ender_chest",
    "minecraft:dispenser",
    "minecraft:dropper",
    "minecraft:hopper",
    "minecraft:observer",
    "minecraft:piston",
    "minecraft:sticky_piston",
    "minecraft:crafting_table",
    "minecraft:smithing_table",
    "minecraft:fletching_table",
    "minecraft:cartography_table",
    "minecraft:loom",
    "minecraft:stonecutter",
    "minecraft:grindstone",
    "minecraft:lectern",
    "minecraft:enchanting_table",
    "minecraft:beacon",
    "minecraft:brewing_stand",
    "minecraft:cauldron",
    "minecraft:composter",
    "minecraft:chiseled_bookshelf",
    "minecraft:beehive",
    "minecraft:bee_nest",
    "minecraft:jukebox",
    "minecraft:note_block",
    "minecraft:spawner",
}

UNSUPPORTED_LOADERS_PREFIXES = (
    "neoforge:",
    "forge:",
    "ctm:",
    "connectedtexturesmod:",
    "athena:",
    "continuity:",
    "architectury:",
    "fabric:",
    "loader:",
)

SUPPORTED_LOADERS = ("minecraft:", "builtin:", "fusion:model")


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def split_id(ref: str, default_ns: str = "minecraft") -> tuple[str, str]:
    s = ref.strip()
    if ":" in s:
        ns, path = s.split(":", 1)
        return ns, path
    return default_ns, s


def iter_item_model_refs(node: Any) -> list[str]:
    """Recursively collect model references from MC 26.4.1 assets/<ns>/items/*.json."""
    refs: list[str] = []
    if isinstance(node, dict):
        t = node.get("type", "")
        if t in ("minecraft:model", "model") and isinstance(node.get("model"), str):
            refs.append(node["model"])
        elif isinstance(node.get("model"), str) and not isinstance(node.get("model"), dict):
            # Fallback if type omitted
            if t in ("", "minecraft:special", "special"):
                refs.append(node["model"])
        for key in ("model", "on_true", "on_false", "fallback", "base"):
            val = node.get(key)
            if isinstance(val, dict):
                refs.extend(iter_item_model_refs(val))
        for list_key in ("models", "cases", "entries"):
            val = node.get(list_key)
            if isinstance(val, list):
                for entry in val:
                    refs.extend(iter_item_model_refs(entry))
    elif isinstance(node, list):
        for entry in node:
            refs.extend(iter_item_model_refs(entry))
    return refs


def iter_blockstate_models(bs_json: dict[str, Any]) -> list[str]:
    models: list[str] = []
    variants = bs_json.get("variants")
    if isinstance(variants, dict):
        for v in variants.values():
            items = v if isinstance(v, list) else [v]
            for it in items:
                if isinstance(it, dict) and isinstance(it.get("model"), str):
                    models.append(it["model"])
    multipart = bs_json.get("multipart")
    if isinstance(multipart, list):
        for part in multipart:
            if not isinstance(part, dict):
                continue
            app = part.get("apply")
            items = app if isinstance(app, list) else [app]
            for it in items:
                if isinstance(it, dict) and isinstance(it.get("model"), str):
                    models.append(it["model"])
    return sorted(set(models))


def load_inventory_map() -> dict[str, dict[str, Any]]:
    inv = json.loads(INVENTORY_PATH.read_text(encoding="utf-8"))
    out: dict[str, dict[str, Any]] = {}
    for entry in inv.get("mods", []):
        if entry.get("category") == "to_port" and entry.get("port_id"):
            out[entry["port_id"]] = entry
    return out


class AssetVFS:
    """Virtual overlay of mod assets + verified [[jar]] take prefixes."""

    def __init__(self, mod_dir: Path, toml_data: dict[str, Any], upstream_jar: Path | None):
        self.mod_dir = mod_dir
        self.upstream_jar = upstream_jar
        self.jar_zips: list[tuple[str, zipfile.ZipFile, list[str]]] = []
        self.jar_errors: list[str] = []
        self.jar_entries_map: dict[str, tuple[zipfile.ZipFile, str]] = {}
        self.mod_assets_root = mod_dir / "assets"
        self.declared_jar_takes: list[str] = []

        for j in toml_data.get("jar", []) or []:
            jid = str(j.get("id", ""))
            sha512 = str(j.get("sha512", "")).lower()
            takes = [str(t).rstrip("/") for t in (j.get("take") or [])]
            self.declared_jar_takes.extend(takes)
            staged = JARS_DIR / f"{sha512}.jar" if sha512 else None
            chosen: Path | None = None
            if staged and staged.is_file():
                chosen = staged
            elif upstream_jar and upstream_jar.is_file():
                h = hashlib.sha512(upstream_jar.read_bytes()).hexdigest().lower()
                if not sha512 or h == sha512:
                    chosen = upstream_jar
                else:
                    self.jar_errors.append(f"jar {jid} sha512 mismatch vs {upstream_jar.name} and not staged at {staged}")
            else:
                self.jar_errors.append(f"jar {jid} not staged at {staged}")
            if chosen is not None:
                try:
                    zf = zipfile.ZipFile(chosen, "r")
                    self.jar_zips.append((jid, zf, takes))
                    for name in zf.namelist():
                        if name.endswith("/"):
                            continue
                        if any(name == t or name.startswith(t + "/") for t in takes):
                            self.jar_entries_map.setdefault(name, (zf, name))
                except Exception as exc:
                    self.jar_errors.append(f"jar {jid} open error: {exc}")

    def close(self) -> None:
        for _, zf, _ in self.jar_zips:
            zf.close()

    def exists(self, rel_path: str) -> bool:
        p = self.mod_dir / rel_path
        if p.is_file():
            return True
        return rel_path in self.jar_entries_map

    def read_bytes(self, rel_path: str) -> bytes | None:
        p = self.mod_dir / rel_path
        if p.is_file():
            return p.read_bytes()
        hit = self.jar_entries_map.get(rel_path)
        if hit:
            zf, name = hit
            return zf.read(name)
        return None

    def read_json(self, rel_path: str) -> tuple[Any | None, str | None]:
        raw = self.read_bytes(rel_path)
        if raw is None:
            return None, "missing"
        try:
            return json.loads(raw.decode("utf-8", errors="replace")), None
        except Exception as exc:
            return None, f"invalid_json: {exc}"

    def source_of(self, rel_path: str) -> str:
        if (self.mod_dir / rel_path).is_file():
            return "mod"
        if rel_path in self.jar_entries_map:
            return "jar"
        return "missing"

    def list_mod_assets(self) -> list[str]:
        if not self.mod_assets_root.is_dir():
            return []
        out = []
        for p in self.mod_assets_root.rglob("*"):
            if p.is_file():
                out.append(p.relative_to(self.mod_dir).as_posix())
        return sorted(out)

    def all_lang_keys(self, namespaces: set[str]) -> tuple[dict[str, str], list[str]]:
        merged: dict[str, str] = {}
        sources: list[str] = []
        # Jar lang first, mod lang overrides
        for ns in sorted(namespaces):
            rel = f"assets/{ns}/lang/en_us.json"
            if rel in self.jar_entries_map:
                data, err = self.read_json(rel)
                if isinstance(data, dict) and err is None:
                    merged.update({str(k): str(v) for k, v in data.items()})
                    sources.append(f"jar:{rel}")
            if (self.mod_dir / rel).is_file():
                try:
                    data = json.loads((self.mod_dir / rel).read_text(encoding="utf-8", errors="replace"))
                    if isinstance(data, dict):
                        merged.update({str(k): str(v) for k, v in data.items()})
                        sources.append(f"mod:{rel}")
                except Exception:
                    pass
        return merged, sources


def audit_model_chain(
    vfs: AssetVFS,
    model_ref: str,
    default_ns: str,
    seen: set[str] | None = None,
) -> dict[str, Any]:
    """Follow parent chain of a model JSON; detect missing parents, custom loaders, missing textures."""
    seen = seen if seen is not None else set()
    res: dict[str, Any] = {
        "missing_models": [],
        "custom_loaders": [],
        "missing_textures": [],
        "invalid_json": [],
    }
    ns, path = split_id(model_ref, "minecraft")
    if ns == "minecraft" or path.startswith("builtin/"):
        return res
    key = f"{ns}:{path}"
    if key in seen:
        return res
    seen.add(key)

    rel = f"assets/{ns}/models/{path}.json"
    data, err = vfs.read_json(rel)
    if err == "missing":
        res["missing_models"].append(key)
        return res
    if err is not None or not isinstance(data, dict):
        res["invalid_json"].append(f"{rel}: {err}")
        return res

    loader = data.get("loader")
    if isinstance(loader, str) and loader:
        l_low = loader.lower()
        if any(l_low.startswith(p) for p in UNSUPPORTED_LOADERS_PREFIXES) or not l_low.startswith(SUPPORTED_LOADERS):
            res["custom_loaders"].append({"model": key, "loader": loader})

    # Collect textures across chain (child overrides parent)
    textures: dict[str, str] = {}
    parent = data.get("parent")
    if isinstance(parent, str) and parent:
        p_res = audit_model_chain(vfs, parent, "minecraft", seen)
        for k in ("missing_models", "custom_loaders", "missing_textures", "invalid_json"):
            res[k].extend(p_res[k])
    raw_tex = data.get("textures")
    if isinstance(raw_tex, dict):
        for tk, tv in raw_tex.items():
            if isinstance(tv, str):
                textures[tk] = tv

    # Resolve concrete textures (skip pure #var aliases; verify non-minecraft PNGs exist)
    for tk, tv in textures.items():
        cur = tv.strip()
        if not cur or cur.startswith("#"):
            continue
        tns, tpath = split_id(cur, "minecraft")
        if tns == "minecraft":
            continue
        trel = f"assets/{tns}/textures/{tpath}.png"
        if not vfs.exists(trel):
            res["missing_textures"].append({"model": key, "key": tk, "texture": f"{tns}:{tpath}"})

    # For composite/layered loaders that nest sub-models (e.g. neoforge:composite)
    children = data.get("children")
    if isinstance(children, dict):
        for sub in children.values():
            if isinstance(sub, dict) and isinstance(sub.get("loader"), str):
                res["custom_loaders"].append({"model": key, "loader": sub["loader"]})
    return res


def check_arr_leaks(mod_dir: Path, asset_policy: str, upstream_jar: Path | None) -> list[dict[str, str]]:
    if asset_policy not in ("ARR_USE_JAR", "CLEAN_ROOM_ORIGINAL") or upstream_jar is None or not upstream_jar.is_file():
        return []
    assets_root = mod_dir / "assets"
    if not assets_root.is_dir():
        return []
    leaks: list[dict[str, str]] = []
    with zipfile.ZipFile(upstream_jar, "r") as zf:
        jar_names = set(zf.namelist())
        jar_hashes: dict[str, str] = {}
        for p in sorted(assets_root.rglob("*")):
            if not p.is_file():
                continue
            rel = p.relative_to(mod_dir).as_posix()
            if rel in jar_names:
                mh = sha256_bytes(p.read_bytes())
                jh = jar_hashes.get(rel)
                if jh is None:
                    jh = sha256_bytes(zf.read(rel))
                    jar_hashes[rel] = jh
                if mh == jh:
                    leaks.append({"path": rel, "sha256": mh})
    return leaks


def audit_port(port_id: str, inv_entry: dict[str, Any] | None) -> dict[str, Any]:
    port_dir = PORTS_DIR / port_id
    mod_dir = port_dir / "mod"
    toml_path = mod_dir / "horizon-mod.toml"
    status_path = port_dir / "STATUS.json"
    st = json.loads(status_path.read_text(encoding="utf-8")) if status_path.is_file() else {}
    toml_data = tomllib.loads(toml_path.read_text(encoding="utf-8")) if toml_path.is_file() else {}

    asset_policy = str(st.get("asset_policy") or (inv_entry or {}).get("asset_policy") or "UNKNOWN")
    jar_path_str = (inv_entry or {}).get("jar_path")
    upstream_jar = Path(jar_path_str) if jar_path_str else None
    pkg_id = str(st.get("pkg_id") or toml_data.get("id") or port_id)

    namespaces: set[str] = {pkg_id}
    for ns in toml_data.get("namespaces") or []:
        namespaces.add(str(ns))
    if (mod_dir / "data").is_dir():
        for d in (mod_dir / "data").iterdir():
            if d.is_dir() and d.name != "minecraft":
                namespaces.add(d.name)
    if (mod_dir / "assets").is_dir():
        for d in (mod_dir / "assets").iterdir():
            if d.is_dir() and d.name != "minecraft":
                namespaces.add(d.name)

    vfs = AssetVFS(mod_dir, toml_data, upstream_jar)
    try:
        # 1. Declared blocks
        blocks_total = 0
        blockstates_present = 0
        missing_blockstates: list[str] = []
        furnace_templates: list[str] = []
        machine_templates: list[dict[str, str]] = []
        block_models_missing: list[str] = []
        block_custom_loaders: list[dict[str, str]] = []
        block_missing_textures: list[dict[str, str]] = []
        block_invalid_json: list[str] = []
        block_items_expected: list[tuple[str, str]] = []
        template_fallback_risk: list[str] = []

        data_root = mod_dir / "data"
        if data_root.is_dir():
            for p in sorted(data_root.glob("*/horizon/block/*.json")):
                ns = p.parts[-4]
                bid = p.stem
                full_id = f"{ns}:{bid}"
                blocks_total += 1
                try:
                    bdef = json.loads(p.read_text(encoding="utf-8", errors="replace"))
                except Exception as exc:
                    block_invalid_json.append(f"{full_id}: {exc}")
                    continue

                if bdef.get("item", True) is not False:
                    block_items_expected.append((ns, bid))

                tmpl = str(bdef.get("template") or "")
                bs_rel = f"assets/{ns}/blockstates/{bid}.json"
                has_bs = vfs.exists(bs_rel)
                if has_bs:
                    blockstates_present += 1
                else:
                    missing_blockstates.append(full_id)

                if tmpl in VANILLA_FURNACE_LIKE:
                    furnace_templates.append(f"{full_id} -> {tmpl}")
                if tmpl in VANILLA_MACHINE_TEMPLATES:
                    machine_templates.append({"block": full_id, "template": tmpl, "has_blockstate": str(has_bs)})

                if not has_bs:
                    if tmpl:
                        template_fallback_risk.append(f"{full_id} (no blockstate, uses {tmpl})")
                    continue

                bs_json, bs_err = vfs.read_json(bs_rel)
                if bs_err or not isinstance(bs_json, dict):
                    block_invalid_json.append(f"{bs_rel}: {bs_err}")
                    continue

                # Check if furnace template uses facing/lit properties absent from blockstate
                if tmpl in VANILLA_FURNACE_LIKE:
                    vkeys = list((bs_json.get("variants") or {}).keys())
                    has_lit = any("lit=" in vk for vk in vkeys)
                    has_facing = any("facing=" in vk for vk in vkeys)
                    if not (has_lit or has_facing) and "multipart" not in bs_json:
                        template_fallback_risk.append(f"{full_id} ({tmpl} properties lit/facing missing from blockstate variants)")

                model_refs = iter_blockstate_models(bs_json)
                if not model_refs:
                    block_models_missing.append(f"{full_id}: empty blockstate")
                    continue
                for mref in model_refs:
                    mres = audit_model_chain(vfs, mref, ns)
                    block_models_missing.extend(mres["missing_models"])
                    block_custom_loaders.extend(mres["custom_loaders"])
                    block_missing_textures.extend(mres["missing_textures"])
                    block_invalid_json.extend(mres["invalid_json"])

        # 2. Standalone items + block-items (MC 26.4.1 items/*.json)
        items_expected: list[tuple[str, str, str]] = [(ns, bid, "block_item") for ns, bid in block_items_expected]
        if data_root.is_dir():
            for p in sorted(data_root.glob("*/horizon/item/*.json")):
                items_expected.append((p.parts[-4], p.stem, "item"))

        items_total = len(items_expected)
        item_defs_present = 0
        missing_item_defs: list[str] = []
        item_models_missing: list[str] = []
        item_custom_loaders: list[dict[str, str]] = []
        item_missing_textures: list[dict[str, str]] = []
        item_invalid_json: list[str] = []

        for ns, iid, kind in items_expected:
            full_id = f"{ns}:{iid}"
            irel = f"assets/{ns}/items/{iid}.json"
            if not vfs.exists(irel):
                missing_item_defs.append(full_id)
                continue
            item_defs_present += 1
            idef, ierr = vfs.read_json(irel)
            if ierr or not isinstance(idef, dict):
                item_invalid_json.append(f"{irel}: {ierr}")
                continue
            mrefs = sorted(set(iter_item_model_refs(idef.get("model"))))
            if not mrefs:
                # Special models or empty
                mobj = idef.get("model")
                if not (isinstance(mobj, dict) and mobj.get("type") in ("minecraft:special", "special", "minecraft:empty", "empty")):
                    item_models_missing.append(f"{full_id}: no model ref in {irel}")
                continue
            for mref in mrefs:
                mres = audit_model_chain(vfs, mref, ns)
                item_models_missing.extend(mres["missing_models"])
                item_custom_loaders.extend(mres["custom_loaders"])
                item_missing_textures.extend(mres["missing_textures"])
                item_invalid_json.extend(mres["invalid_json"])

        # Dedupe lists
        block_models_missing = sorted(set(block_models_missing))
        item_models_missing = sorted(set(item_models_missing))

        # Dedupe dicts by json repr
        def dedupe_dicts(seq: list[dict[str, str]]) -> list[dict[str, str]]:
            seen_s: set[str] = set()
            out_d: list[dict[str, str]] = []
            for d in seq:
                k = json.dumps(d, sort_keys=True)
                if k not in seen_s:
                    seen_s.add(k)
                    out_d.append(d)
            return out_d

        block_custom_loaders = dedupe_dicts(block_custom_loaders)
        block_missing_textures = dedupe_dicts(block_missing_textures)
        item_custom_loaders = dedupe_dicts(item_custom_loaders)
        item_missing_textures = dedupe_dicts(item_missing_textures)

        # 3. Upstream jar custom loader scan (informational — even for unreferenced models)
        upstream_custom_loader_count = 0
        upstream_custom_loader_samples: list[dict[str, str]] = []
        if upstream_jar and upstream_jar.is_file():
            try:
                with zipfile.ZipFile(upstream_jar, "r") as zf:
                    for name in zf.namelist():
                        if name.startswith("assets/") and "/models/" in name and name.endswith(".json"):
                            try:
                                mj = json.loads(zf.read(name).decode("utf-8", errors="ignore"))
                            except Exception:
                                continue
                            if isinstance(mj, dict) and isinstance(mj.get("loader"), str):
                                ld = mj["loader"]
                                if not ld.lower().startswith(SUPPORTED_LOADERS):
                                    upstream_custom_loader_count += 1
                                    if len(upstream_custom_loader_samples) < 12:
                                        upstream_custom_loader_samples.append({"path": name, "loader": ld})
            except Exception:
                pass

        # 4. Lang & creative tab titles
        lang_map, lang_sources = vfs.all_lang_keys(namespaces)
        creative_tabs_total = 0
        raw_creative_tab_titles: list[str] = []
        if data_root.is_dir():
            for p in sorted(data_root.glob("*/horizon/creative_tab/*.json")):
                creative_tabs_total += 1
                try:
                    tdef = json.loads(p.read_text(encoding="utf-8", errors="replace"))
                except Exception:
                    raw_creative_tab_titles.append(f"{p.stem}: invalid json")
                    continue
                title = tdef.get("title")
                if isinstance(title, str):
                    if title.startswith(("itemGroup.", "block.", "item.", "creativetab.")):
                        if title not in lang_map:
                            raw_creative_tab_titles.append(f"{p.stem}: unresolved key {title}")
                elif isinstance(title, dict) and isinstance(title.get("translate"), str):
                    tk = title["translate"]
                    if tk not in lang_map:
                        raw_creative_tab_titles.append(f"{p.stem}: unresolved translate {tk}")

        lang_missing_blocks = 0
        lang_missing_items = 0
        for ns, bid in block_items_expected:
            if f"block.{ns}.{bid}" not in lang_map:
                lang_missing_blocks += 1
        for ns, iid, kind in items_expected:
            if kind == "item" and f"item.{ns}.{iid}" not in lang_map:
                lang_missing_items += 1

        # 5. ARR byte-identical leak check
        arr_leaks = check_arr_leaks(mod_dir, asset_policy, upstream_jar)

        # 6. Compute honest texture_score_pct
        applicable = (blocks_total > 0) or (items_total > 0) or (creative_tabs_total > 0)
        if not applicable:
            texture_score_pct = 100
        else:
            # Blockstates (25)
            bs_score = (blockstates_present / blocks_total) if blocks_total > 0 else 1.0
            # Block models/textures/loaders (25)
            if blocks_total > 0:
                b_bad = min(
                    blocks_total,
                    len(block_models_missing) + len(block_custom_loaders) + len(block_missing_textures) + len(block_invalid_json),
                )
                bm_score = max(0.0, 1.0 - (b_bad / blocks_total))
            else:
                bm_score = 1.0
            # Template/furnace fallback cleanliness (15)
            if blocks_total > 0:
                fb_bad = min(blocks_total, len(template_fallback_risk) + (0 if not furnace_templates else sum(1 for ft in furnace_templates if ft.split(" -> ")[0] in missing_blockstates)))
                tmpl_score = max(0.0, 1.0 - (fb_bad / blocks_total))
                # Extra small penalty if furnace templates exist even with blockstate (needs visual check)
                if furnace_templates and tmpl_score > 0.85:
                    tmpl_score = min(tmpl_score, 1.0 - min(0.15, len(furnace_templates) / max(1, blocks_total)))
            else:
                tmpl_score = 1.0
            # Item defs + item models/textures/loaders (25)
            if items_total > 0:
                idef_cov = item_defs_present / items_total
                i_bad = min(
                    items_total,
                    len(item_models_missing) + len(item_custom_loaders) + len(item_missing_textures) + len(item_invalid_json),
                )
                im_cov = max(0.0, 1.0 - (i_bad / items_total))
                it_score = 0.55 * idef_cov + 0.45 * im_cov
            else:
                it_score = 1.0
            # Lang & creative tab titles (10)
            lang_denom = max(1, creative_tabs_total + items_total)
            lang_miss = len(raw_creative_tab_titles) + lang_missing_blocks + lang_missing_items
            lang_score = max(0.0, 1.0 - min(1.0, lang_miss / lang_denom))
            if raw_creative_tab_titles:
                lang_score = min(lang_score, 0.5)

            texture_score_pct = round(100 * (0.25 * bs_score + 0.25 * bm_score + 0.15 * tmpl_score + 0.25 * it_score + 0.10 * lang_score))

        # Strict ok flag
        ok = (
            len(arr_leaks) == 0
            and len(vfs.jar_errors) == 0
            and len(missing_blockstates) == 0
            and len(missing_item_defs) == 0
            and len(block_models_missing) == 0
            and len(item_models_missing) == 0
            and len(block_missing_textures) == 0
            and len(item_missing_textures) == 0
            and len(block_custom_loaders) == 0
            and len(item_custom_loaders) == 0
            and len(raw_creative_tab_titles) == 0
            and len(template_fallback_risk) == 0
            and len(block_invalid_json) == 0
            and len(item_invalid_json) == 0
        )

        report = {
            "port_id": port_id,
            "pkg_id": pkg_id,
            "asset_policy": asset_policy,
            "applicable": applicable,
            "texture_score_pct": texture_score_pct,
            "ok": ok,
            "namespaces": sorted(namespaces),
            "jar_errors": vfs.jar_errors,
            "mod_asset_file_count": len(vfs.list_mod_assets()),
            "blocks": {
                "total": blocks_total,
                "blockstates_present": blockstates_present,
                "missing_blockstates": missing_blockstates[:100],
                "missing_blockstates_count": len(missing_blockstates),
                "furnace_templates": furnace_templates[:50],
                "furnace_templates_count": len(furnace_templates),
                "machine_templates_count": len(machine_templates),
                "template_fallback_risk": template_fallback_risk[:50],
                "template_fallback_risk_count": len(template_fallback_risk),
                "missing_models": block_models_missing[:100],
                "missing_models_count": len(block_models_missing),
                "custom_loaders": block_custom_loaders[:50],
                "custom_loaders_count": len(block_custom_loaders),
                "missing_textures": block_missing_textures[:100],
                "missing_textures_count": len(block_missing_textures),
                "invalid_json": block_invalid_json[:50],
            },
            "items": {
                "total": items_total,
                "item_defs_present": item_defs_present,
                "missing_item_defs": missing_item_defs[:100],
                "missing_item_defs_count": len(missing_item_defs),
                "missing_models": item_models_missing[:100],
                "missing_models_count": len(item_models_missing),
                "custom_loaders": item_custom_loaders[:50],
                "custom_loaders_count": len(item_custom_loaders),
                "missing_textures": item_missing_textures[:100],
                "missing_textures_count": len(item_missing_textures),
                "invalid_json": item_invalid_json[:50],
            },
            "upstream_custom_loaders": {
                "count": upstream_custom_loader_count,
                "samples": upstream_custom_loader_samples,
            },
            "lang": {
                "sources": lang_sources,
                "creative_tabs_total": creative_tabs_total,
                "raw_creative_tab_titles": raw_creative_tab_titles,
                "missing_block_keys": lang_missing_blocks,
                "missing_item_keys": lang_missing_items,
            },
            "arr_leaks": {
                "count": len(arr_leaks),
                "files": arr_leaks[:50],
            },
        }
        out_path = port_dir / "tests" / "texture_audit.json"
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        return report
    finally:
        vfs.close()


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("port_ids", nargs="*")
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--summary-only", action="store_true")
    args = ap.parse_args()

    inv_map = load_inventory_map()
    targets = sorted(inv_map.keys()) if args.all else args.port_ids
    if not targets:
        ap.error("specify port_id(s) or --all")

    results = []
    for pid in targets:
        if not (PORTS_DIR / pid).is_dir():
            print(f"MISSING port dir: {pid}", file=sys.stderr)
            continue
        r = audit_port(pid, inv_map.get(pid))
        results.append(r)
        if args.summary_only:
            continue
        print(
            f"{pid:36s} tex={r['texture_score_pct']:3d}% ok={str(r['ok']):5s} "
            f"blk={r['blocks']['blockstates_present']}/{r['blocks']['total']} "
            f"itm={r['items']['item_defs_present']}/{r['items']['total']} "
            f"furn={r['blocks']['furnace_templates_count']} "
            f"fb={r['blocks']['template_fallback_risk_count']} "
            f"ldr={r['blocks']['custom_loaders_count'] + r['items']['custom_loaders_count']}(up:{r['upstream_custom_loaders']['count']}) "
            f"mtex={r['blocks']['missing_textures_count'] + r['items']['missing_textures_count']} "
            f"arr={r['arr_leaks']['count']}"
        )

    if args.all or len(results) > 1:
        ok_cnt = sum(1 for r in results if r["ok"])
        leak_cnt = sum(1 for r in results if r["arr_leaks"]["count"] > 0)
        mean_tex = sum(r["texture_score_pct"] for r in results) / max(1, len(results))
        print(f"\nSUMMARY: {len(results)} audited | ok={ok_cnt} | arr_leak_mods={leak_cnt} | mean_tex={mean_tex:.1f}%")


if __name__ == "__main__":
    main()
