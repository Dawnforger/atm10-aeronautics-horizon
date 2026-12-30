#!/usr/bin/env python3
"""Download and verify ATM10A companion Horizon registry mods (and stage local ATM10A jars).

Stdlib-only helper for setting up the full 301-mod `atm10a-live` instance on another PC:
  python3 install_registry_mods.py --instance-dir ~/.local/share/horizon/instances/atm10a-live \
      [--manifest registry_mods_v0.2.0.json] \
      [--stage-jars-from /path/to/ATM10A/minecraft/mods] \
      [--jars-dir ~/.local/share/horizon/jars]
"""

from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import shutil
import sys
import urllib.error
import urllib.request


def sha256_file(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def sha512_file(path: pathlib.Path) -> str:
    h = hashlib.sha512()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def download_file(url: str, dest: pathlib.Path) -> None:
    tmp = dest.with_suffix(dest.suffix + ".tmp")
    req = urllib.request.Request(url, headers={"User-Agent": "atm10a-horizon-installer/0.2"})
    with urllib.request.urlopen(req, timeout=60) as resp, tmp.open("wb") as out:
        shutil.copyfileobj(resp, out)
    tmp.replace(dest)


def install_registry_mods(manifest: dict, instance_dir: pathlib.Path, dry_run: bool = False) -> tuple[int, int, int]:
    mods = manifest.get("registry_mods", [])
    skipped = downloaded = failed = 0
    for m in mods:
        target_dir = instance_dir / m["target_dir"]
        dest = target_dir / m["filename"]
        expected = m.get("sha256", "").lower()
        if dest.exists() and expected and sha256_file(dest) == expected:
            skipped += 1
            continue
        url = m.get("url")
        if not url:
            print(f"[MISSING URL] {m['id']} ({m['filename']})")
            failed += 1
            continue
        if dry_run:
            print(f"[DRY-RUN] would download {m['id']} v{m['version']} -> {dest}")
            downloaded += 1
            continue
        target_dir.mkdir(parents=True, exist_ok=True)
        try:
            print(f"[GET] {m['id']} v{m['version']} -> {m['target_dir']}/{m['filename']}")
            download_file(url, dest)
            actual = sha256_file(dest)
            if expected and actual != expected:
                print(f"[HASH MISMATCH] {m['filename']}: expected {expected[:16]}... got {actual[:16]}...")
                dest.unlink(missing_ok=True)
                failed += 1
                continue
            downloaded += 1
        except (urllib.error.URLError, TimeoutError, OSError) as exc:
            print(f"[ERROR] {m['id']}: {exc}")
            failed += 1
    return skipped, downloaded, failed


def stage_jars(manifest: dict, src_dir: pathlib.Path, jars_dir: pathlib.Path, dry_run: bool = False) -> None:
    needed = {j["sha512"].lower(): j for j in manifest.get("required_jars", []) if j.get("sha512")}
    if not src_dir.is_dir():
        print(f"[ERROR] --stage-jars-from directory does not exist: {src_dir}", file=sys.stderr)
        return
    if not dry_run:
        jars_dir.mkdir(parents=True, exist_ok=True)
    matched = already = 0
    found_shas = set()
    for jar in sorted(src_dir.glob("*.jar")):
        sha = sha512_file(jar)
        if sha not in needed:
            continue
        found_shas.add(sha)
        dest = jars_dir / f"{sha}.jar"
        if dest.exists():
            already += 1
            continue
        if dry_run:
            print(f"[DRY-RUN] would stage {jar.name} -> {dest.name}")
        else:
            shutil.copy2(jar, dest)
            print(f"[STAGE] {jar.name} -> {dest.name}")
        matched += 1
    missing = [info for sha, info in sorted(needed.items(), key=lambda kv: kv[1]["for_mod"]) if sha not in found_shas]
    print(f"Jars staged: {matched} copied, {already} already present, {len(missing)} not found in {src_dir}")
    if missing:
        print("Missing jars (fetch via Modrinth in Horizon Launcher or copy from your ATM10A mods/ folder):")
        for info in missing[:25]:
            print(f"  - {info['id']} {info['version']} (for {info['for_mod']})")
        if len(missing) > 25:
            print(f"  ... and {len(missing) - 25} more")


def main() -> int:
    default_manifest = pathlib.Path(__file__).resolve().parent / "registry_mods_v0.2.0.json"
    if not default_manifest.exists():
        default_manifest = pathlib.Path(__file__).resolve().parent.parent / "manifest" / "registry_mods_v0.2.0.json"

    parser = argparse.ArgumentParser(description="Install ATM10A companion Horizon registry mods")
    parser.add_argument(
        "--instance-dir",
        type=pathlib.Path,
        required=True,
        help="Path to Horizon instance dir (e.g. ~/.local/share/horizon/instances/atm10a-live)",
    )
    parser.add_argument(
        "--manifest",
        type=pathlib.Path,
        default=default_manifest,
        help="Path to registry_mods_v0.2.0.json",
    )
    parser.add_argument(
        "--stage-jars-from",
        type=pathlib.Path,
        default=None,
        help="Optional path to an existing ATM10A Minecraft mods/ folder to stage required [[jar]] files by SHA-512",
    )
    parser.add_argument(
        "--jars-dir",
        type=pathlib.Path,
        default=pathlib.Path.home() / ".local" / "share" / "horizon" / "jars",
        help="Destination Horizon jar cache directory",
    )
    parser.add_argument("--dry-run", action="store_true", help="Print actions without downloading or copying")
    args = parser.parse_args()

    manifest = json.loads(args.manifest.read_text(encoding="utf-8"))
    skipped, downloaded, failed = install_registry_mods(manifest, args.instance_dir, dry_run=args.dry_run)
    print(f"Registry mods: {downloaded} downloaded, {skipped} already up-to-date, {failed} failed")

    optional = manifest.get("local_optional", [])
    if optional:
        print("Optional local mod(s) not downloaded automatically:")
        for opt in optional:
            print(f"  - {opt['id']} ({opt['version']}): {opt['source']}")

    if args.stage_jars_from is not None:
        stage_jars(manifest, args.stage_jars_from, args.jars_dir, dry_run=args.dry_run)
    else:
        print(
            f"\nTip: to stage local ARR_USE_JAR assets ({manifest.get('required_jar_sha512_count', 0)} jars, "
            "incl. create-1.21.1-6.0.10.jar), re-run with:\n"
            "  --stage-jars-from /path/to/ATM10A/minecraft/mods"
        )
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
