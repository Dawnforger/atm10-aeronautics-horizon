#!/usr/bin/env python3
"""Build the official Horizon .hpack modpack for ATM10 Aeronautics.

Packages:
  - horizon-modpack.toml (format = 1, listing all enabled registry + our 173 ports by id/version/sha256)
  - overrides/resourcepacks/atm10a_26_4_1_registry_item_models.zip (clean-room compat pack)
  - overrides/options.txt (minimal clean defaults enabling the compat resource pack)
"""
from __future__ import annotations

import hashlib
import json
import pathlib
import subprocess
import tomllib
import zipfile

REPO = pathlib.Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
LIVE = pathlib.Path("/home/dawn/.local/share/horizon/instances/atm10a-live")
DIST = REPO / "dist"
PACK_ID = "horizon_skybound"
PACK_NAME = "Horizon Skybound"
PACK_VER = "0.5.0-alpha.2"
GAME_VER = "26.4.1"
COMPAT_RP = "atm10a_26_4_1_registry_item_models.zip"
EXCLUDED_IDS = {
    "refined_storage_horizon",  # 2.1.7 & 2.1.9 fail Registrar::block_container Wasm layout on all 26.4.1 nightlies
}


def main() -> None:
    batches = json.loads((REPO / "manifest" / "registry_batches.json").read_text())
    our_by_id = {}
    for b in batches["batches"]:
        for m in b["mods"]:
            our_by_id[m["pkg_id"]] = (m["version"], m["sha256"])

    idx = json.loads(subprocess.check_output([
        "curl", "-fsSL", "https://horizon-rust.github.io/horizon-mods/index.json"
    ]))
    reg_by_id = {e["id"]: e for e in idx["projects"]}
    revoked_ids = {
        (r.get("id") or r.get("project")) if isinstance(r, dict) else str(r)
        for r in (idx.get("revoked") or [])
    }

    # Enabled mods from atm10a-live/horizon-mods.txt
    enabled: dict[str, bool] = {}
    for line in (LIVE / "horizon-mods.txt").read_text().splitlines():
        line = line.strip()
        if line.startswith("mod.") and ":" in line:
            k, v = line[4:].split(":", 1)
            enabled[k] = v.strip() == "true"

    mods_list: list[tuple[str, str, str]] = []
    ours_included = 0
    registry_included = 0
    skipped = []
    for folder in ["horizon-native-mods", "horizon-mods"]:
        d = LIVE / folder
        if not d.exists():
            continue
        for f in sorted(d.glob("*.hmod")):
            mid = f.stem
            if not enabled.get(mid, True):
                skipped.append((mid, "disabled"))
                continue
            if mid in EXCLUDED_IDS:
                skipped.append((mid, "excluded_incompatible"))
                continue
            if mid in revoked_ids:
                skipped.append((mid, "revoked"))
                continue
            e = reg_by_id.get(mid)
            if not e:
                skipped.append((mid, "not_in_registry"))
                continue
            versions = e.get("versions") or []
            if not versions:
                skipped.append((mid, "no_versions_in_registry"))
                continue
            v0 = versions[0]
            rver = v0["version"]
            rsha = (v0.get("file") or {})["sha256"]
            if mid in our_by_id:
                bver, bsha = our_by_id[mid]
                if (bver, bsha) != (rver, rsha):
                    raise ValueError(
                        f"SHA/version mismatch for {mid}: batches=({bver}, {bsha}) vs index=({rver}, {rsha})"
                    )
                mods_list.append((mid, rver, rsha))
                ours_included += 1
            elif "Dawnforger" in (e.get("owners") or []):
                mods_list.append((mid, rver, rsha))
                ours_included += 1
            else:
                mods_list.append((mid, rver, rsha))
                registry_included += 1

    mods_list.sort(key=lambda x: x[0])

    # Build horizon-modpack.toml
    lines = [
        "format = 1",
        f'id = "{PACK_ID}"',
        f'name = "{PACK_NAME}"',
        f'version = "{PACK_VER}"',
        f'description = "Independent {len(mods_list)}-mod skyship, tech, magic, and exploration modpack for Horizon {GAME_VER}: {ours_included} standalone Horizon ports + {registry_included} registry mods. Inspired by All the Mods 10: Aeronautics; not affiliated with AllTheMods LLC or Mojang/Microsoft."',
        'authors = ["Dawnforger"]',
        f'game = "{GAME_VER}"',
        "",
    ]
    for mid, ver, sha in mods_list:
        lines += [
            "[[mods]]",
            f'id = "{mid}"',
            f'version = "{ver}"',
            f'sha256 = "{sha}"',
            "on = true",
            "",
        ]
    manifest_text = "\n".join(lines)
    tomllib.loads(manifest_text)

    out_hpack = DIST / f"{PACK_ID}-{PACK_VER}.hpack"
    rp_path = DIST / COMPAT_RP
    if not rp_path.exists():
        rp_path = LIVE / "resourcepacks" / COMPAT_RP
    if not rp_path.exists():
        raise FileNotFoundError(f"Missing compat resource pack: {COMPAT_RP}")

    options_txt = (
        f'resourcePacks:["vanilla","file/{COMPAT_RP}"]\n'
        "incompatibleResourcePacks:[]\n"
    )

    with zipfile.ZipFile(out_hpack, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        zf.writestr("horizon-modpack.toml", manifest_text)
        zf.write(rp_path, arcname=f"overrides/resourcepacks/{COMPAT_RP}")
        zf.writestr("overrides/options.txt", options_txt)

    hsha = hashlib.sha256(out_hpack.read_bytes()).hexdigest()
    print(f"Built {out_hpack} ({out_hpack.stat().st_size} bytes, SHA-256 {hsha})")
    print(f"Included mods: {len(mods_list)} (ours={ours_included}, registry={registry_included})")
    print(f"Skipped ({len(skipped)}): {skipped}")

    # Write summary JSON for PR generation
    (REPO / "manifest" / "hpack_info.json").write_text(json.dumps({
        "id": PACK_ID,
        "name": PACK_NAME,
        "version": PACK_VER,
        "game": GAME_VER,
        "file": out_hpack.name,
        "path": str(out_hpack),
        "size": out_hpack.stat().st_size,
        "sha256": hsha,
        "mods_total": len(mods_list),
        "mods_ours": ours_included,
        "mods_registry": registry_included,
        "excluded": sorted(EXCLUDED_IDS),
        "skipped": skipped,
    }, indent=2) + "\n")


if __name__ == "__main__":
    main()
