#!/usr/bin/env python3
"""One-command setup for the ATM10 Aeronautics -> Horizon 26.4.1 instance (301 mods).

Works on Linux, Windows, and macOS using Python stdlib only.

Examples:
  # Install into a new/existing Horizon instance and stage your local ATM10A jars:
  python3 setup_atm10a.py --stage-jars-from /path/to/ATM10A/minecraft/mods

  # Install into a specific Horizon instance directory:
  python3 setup_atm10a.py --instance-dir ~/.local/share/horizon/instances/atm10a-live \
      --stage-jars-from /path/to/ATM10A/minecraft/mods
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import shutil
import subprocess
import sys
import zipfile

ALLOWED_FILES = {"options.txt", "horizon-graphics.txt", "horizon-mods.txt"}
ALLOWED_DIRS = {"horizon-mods", "horizon-native-mods", "config", "resourcepacks"}


def default_horizon_home() -> pathlib.Path:
    if sys.platform == "win32":
        appdata = os.environ.get("APPDATA")
        return pathlib.Path(appdata) / "horizon" if appdata else pathlib.Path.home() / "AppData" / "Roaming" / "horizon"
    if sys.platform == "darwin":
        return pathlib.Path.home() / "Library" / "Application Support" / "horizon"
    xdg = os.environ.get("XDG_DATA_HOME")
    return (pathlib.Path(xdg) if xdg else pathlib.Path.home() / ".local" / "share") / "horizon"


def sha512_file(path: pathlib.Path) -> str:
    h = hashlib.sha512()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def try_create_instance(name: str, horizon_home: pathlib.Path) -> pathlib.Path:
    launcher = shutil.which("horizon-launcher")
    if launcher:
        try:
            res = subprocess.run(
                [launcher, "instance", "create", name, "--json"],
                capture_output=True,
                text=True,
                timeout=30,
            )
            if res.returncode == 0:
                data = json.loads(res.stdout)
                home = data.get("home") or data.get("game_dir")
                if home:
                    print(f"[OK] Created Horizon Launcher instance '{name}' at {home}")
                    return pathlib.Path(home)
        except Exception as exc:
            print(f"[NOTE] Could not auto-create via horizon-launcher ({exc}); falling back to folder path.")
    slug = "".join(c.lower() if c.isalnum() else "-" for c in name).strip("-") or "atm10a-live"
    while "--" in slug:
        slug = slug.replace("--", "-")
    return horizon_home / "instances" / slug


def extract_instance(zip_path: pathlib.Path, instance_dir: pathlib.Path) -> tuple[int, dict | None]:
    instance_dir.mkdir(parents=True, exist_ok=True)
    extracted = 0
    manifest = None
    with zipfile.ZipFile(zip_path) as zf:
        for info in zf.infolist():
            name = info.filename.replace("\\", "/")
            if name.endswith("/"):
                continue
            if name == "registry_mods_v0.2.0.json":
                manifest = json.loads(zf.read(info).decode("utf-8"))
                continue
            parts = pathlib.PurePosixPath(name).parts
            if not parts or any(p in ("..", "", ".") for p in parts):
                continue
            allowed = (len(parts) == 1 and parts[0] in ALLOWED_FILES) or (
                len(parts) >= 2 and parts[0] in ALLOWED_DIRS
            )
            if not allowed:
                continue
            dest = instance_dir.joinpath(*parts)
            dest.parent.mkdir(parents=True, exist_ok=True)
            with zf.open(info) as src, dest.open("wb") as out:
                shutil.copyfileobj(src, out)
            extracted += 1
    return extracted, manifest


def stage_jars(manifest: dict, src_dir: pathlib.Path, jars_dir: pathlib.Path) -> None:
    if not src_dir.is_dir():
        print(f"[ERROR] --stage-jars-from directory not found: {src_dir}", file=sys.stderr)
        return
    needed = {j["sha512"].lower(): j for j in manifest.get("required_jars", []) if j.get("sha512")}
    jars_dir.mkdir(parents=True, exist_ok=True)
    copied = already = 0
    found = set()
    for jar in sorted(src_dir.glob("*.jar")):
        sha = sha512_file(jar)
        if sha not in needed:
            continue
        found.add(sha)
        dest = jars_dir / f"{sha}.jar"
        if dest.exists():
            already += 1
        else:
            shutil.copy2(jar, dest)
            copied += 1
    missing = [info for sha, info in sorted(needed.items(), key=lambda kv: kv[1]["for_mod"]) if sha not in found]
    print(f"[JARS] Staged into {jars_dir}: {copied} copied, {already} already present, {len(missing)} missing")
    if missing:
        print("  Note: Modrinth-hosted jars can also be fetched automatically by Horizon Launcher.")
        for info in missing[:15]:
            print(f"    - {info['id']} {info['version']} (for {info['for_mod']})")
        if len(missing) > 15:
            print(f"    ... and {len(missing) - 15} more")


def main() -> int:
    here = pathlib.Path(__file__).resolve().parent
    default_zip = here / "atm10a-live-instance-v0.2.0.zip"

    parser = argparse.ArgumentParser(description="Install the ATM10A -> Horizon 26.4.1 instance zip")
    parser.add_argument("--zip", dest="zip_path", type=pathlib.Path, default=default_zip, help="Path to atm10a-live-instance-v0.2.0.zip")
    parser.add_argument("--name", default="ATM10A Live", help="Instance name if creating via horizon-launcher")
    parser.add_argument("--instance-dir", type=pathlib.Path, default=None, help="Target Horizon instance directory")
    parser.add_argument("--stage-jars-from", type=pathlib.Path, default=None, help="Path to ATM10A minecraft/mods/ to stage ARR_USE_JAR assets by SHA-512")
    parser.add_argument("--jars-dir", type=pathlib.Path, default=None, help="Destination Horizon jars/ cache directory")
    args = parser.parse_args()

    if not args.zip_path.is_file():
        print(f"[ERROR] Zip not found: {args.zip_path}", file=sys.stderr)
        return 1

    horizon_home = default_horizon_home()
    instance_dir = args.instance_dir or try_create_instance(args.name, horizon_home)
    jars_dir = args.jars_dir or (horizon_home / "jars")

    print(f"[EXTRACT] {args.zip_path.name} -> {instance_dir}")
    count, manifest = extract_instance(args.zip_path, instance_dir)
    print(f"[OK] Extracted {count} files (saves/logs/account files untouched).")

    if args.stage_jars_from is not None:
        if manifest is None:
            print("[WARN] Embedded registry_mods_v0.2.0.json not found in zip; cannot stage jars.")
        else:
            stage_jars(manifest, args.stage_jars_from, jars_dir)
    else:
        print(
            "\nTip: stage your local ATM10A jars (incl. create-1.21.1-6.0.10.jar) for ARR_USE_JAR visuals:\n"
            f"  python3 {pathlib.Path(__file__).name} --instance-dir \"{instance_dir}\" "
            "--stage-jars-from /path/to/ATM10A/minecraft/mods"
        )

    print(
        "\nNext steps:\n"
        f"  1. Open Horizon Launcher and ensure an instance points to: {instance_dir}\n"
        "  2. Pin it to Nightly 2026-12-25 (0342a42) and click Play (first launch builds the native mods).\n"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
