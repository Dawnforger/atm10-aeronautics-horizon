#!/usr/bin/env python3
"""Verify a batch/wave of native mods together:
1. Installs their .hmod files into an isolated `atm10a-test` instance.
2. Runs `horizon-launcher native-build --instance atm10a-test --version nightly-2026-12-25-0342a42 --trust-native-code`.
3. Launches the compiled native horizon-client --headless --control for each mod's headless_spec.json.
4. Writes per-mod tests/headless_result.json and updates STATUS.json.
"""
import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import headless_test_runner as htr

ROOT = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
PORTS_DIR = ROOT / "ports"
DIST_DIR = ROOT / "dist"
LAUNCHER = Path("/home/dawn/Games/Horizon/horizon-launcher")
NIGHTLY = "nightly-2026-12-25-0342a42"
INSTANCES_JSON = Path.home() / ".local" / "share" / "horizon-launcher" / "instances.json"
INSTANCE_NAME = "atm10a-test"
INSTANCE_DIR = Path.home() / ".local" / "share" / "horizon" / "instances" / INSTANCE_NAME


def ensure_instance() -> None:
    (INSTANCE_DIR / "horizon-native-mods").mkdir(parents=True, exist_ok=True)
    (INSTANCE_DIR / "horizon-mods").mkdir(parents=True, exist_ok=True)
    if INSTANCES_JSON.exists():
        data = json.loads(INSTANCES_JSON.read_text(encoding="utf-8"))
    else:
        data = {"instances": {}}
    if INSTANCE_NAME not in data.get("instances", {}):
        data.setdefault("instances", {})[INSTANCE_NAME] = {
            "name": "ATM10A test",
            "version": NIGHTLY,
            "played_secs": 0,
            "last_played": int(time.time()),
        }
        INSTANCES_JSON.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def install_mods(port_ids: list[str], clean: bool = True) -> list[tuple[str, str]]:
    native_dir = INSTANCE_DIR / "horizon-native-mods"
    if clean and native_dir.exists():
        for f in native_dir.glob("*.hmod"):
            f.unlink()
    installed = []
    mod_lines = []
    for pid in port_ids:
        status_p = PORTS_DIR / pid / "STATUS.json"
        if not status_p.exists():
            continue
        st = json.loads(status_p.read_text(encoding="utf-8"))
        pkg_id = st.get("pkg_id", pid)
        hmod = DIST_DIR / f"{pkg_id}.hmod"
        if st.get("mode") == "native" and hmod.exists():
            shutil.copy2(hmod, native_dir / f"{pkg_id}.hmod")
            mod_lines.append(f"mod.{pkg_id}:true")
            installed.append((pid, pkg_id))
    (INSTANCE_DIR / "horizon-mods.txt").write_text("\n".join(mod_lines) + "\n", encoding="utf-8")
    return installed


def run_native_build() -> tuple[bool, str, Path | None]:
    env = os.environ.copy()
    env["PATH"] = f"/home/dawn/.local/share/horizon-launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin:{env.get('PATH', '')}"
    cmd = [
        str(LAUNCHER),
        "native-build",
        "--instance", INSTANCE_NAME,
        "--version", NIGHTLY,
        "--trust-native-code",
    ]
    res = subprocess.run(cmd, env=env, text=True, capture_output=True)
    combined = (res.stdout + "\n" + res.stderr).strip()
    if res.returncode != 0:
        return False, combined, None
    data = json.loads(INSTANCES_JSON.read_text(encoding="utf-8"))
    ver = data["instances"][INSTANCE_NAME]["version"]
    ver_dir = Path.home() / ".local" / "share" / "horizon-launcher" / "versions" / ver
    # Locate compiled client binary (check horizon-client or .local/horizon-client)
    client_bin = ver_dir / "horizon-client"
    if not client_bin.is_file():
        alt = ver_dir / ".local" / "horizon-client"
        if alt.is_file():
            client_bin = alt
    return client_bin.is_file(), combined, (client_bin if client_bin.is_file() else None)


def verify_one_headless(pid: str, client_bin: Path, ctl_bin: Path, res_dir: Path, is_content: bool) -> dict:
    port_dir = PORTS_DIR / pid
    spec_path = port_dir / "tests" / "headless_spec.json"
    out_path = port_dir / "tests" / "headless_result.json"
    status_path = port_dir / "STATUS.json"
    st = json.loads(status_path.read_text(encoding="utf-8"))
    pkg_id = st.get("pkg_id", pid)
    spec = json.loads(spec_path.read_text(encoding="utf-8"))
    dev_mods = [DIST_DIR / f"{pkg_id}.hmod"] if is_content else []
    report = htr.run_spec(
        client_bin,
        ctl_bin,
        res_dir,
        spec,
        dev_mods=dev_mods,
        game_dir=(None if is_content else INSTANCE_DIR),
        world_name=f"hl_{pkg_id}",
        wait_ready_timeout=90,
    )
    out_path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    st["headless"] = "pass" if report["ok"] else "fail"
    if report["ok"] and st.get("status") in ("built", "check_passed", "scaffolded"):
        st["status"] = "verified"
    status_path.write_text(json.dumps(st, indent=2) + "\n", encoding="utf-8")
    return {"port_id": pid, "ok": report["ok"], "elapsed_s": report["elapsed_s"], "steps": len(report["steps"]), "errors": report["log_errors"]}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("port_ids", nargs="+")
    ap.add_argument("--no-clean", action="store_true")
    ap.add_argument("--skip-build", action="store_true")
    ap.add_argument("--parallel", type=int, default=4)
    args = ap.parse_args()

    ensure_instance()
    content_ids = []
    native_ids = []
    for pid in args.port_ids:
        sp = PORTS_DIR / pid / "STATUS.json"
        if not sp.exists():
            continue
        st = json.loads(sp.read_text(encoding="utf-8"))
        if st.get("mode") == "content":
            content_ids.append(pid)
        else:
            native_ids.append(pid)

    results = {"content": [], "native_build": None, "native_headless": []}

    # 1. Test content mods concurrently on stock nightly
    if content_ids:
        base_res = htr.find_resources(htr.DEFAULT_CLIENT)
        with ThreadPoolExecutor(max_workers=args.parallel) as ex:
            futs = [ex.submit(verify_one_headless, pid, htr.DEFAULT_CLIENT, htr.DEFAULT_CTL, base_res, True) for pid in content_ids]
            for f in as_completed(futs):
                results["content"].append(f.result())

    # 2. Native build + headless verification
    if native_ids:
        installed = install_mods(native_ids, clean=not args.no_clean)
        if not args.skip_build:
            ok, log, client_bin = run_native_build()
            results["native_build"] = {"ok": ok, "installed": installed, "client": str(client_bin) if client_bin else None, "log_tail": log[-3000:]}
        else:
            data = json.loads(INSTANCES_JSON.read_text(encoding="utf-8"))
            ver = data["instances"][INSTANCE_NAME]["version"]
            client_bin = Path.home() / ".local" / "share" / "horizon-launcher" / "versions" / ver / "horizon-client"
            ok = client_bin.is_file()
            results["native_build"] = {"ok": ok, "installed": installed, "client": str(client_bin), "skipped": True}

        if ok and client_bin:
            ctl_bin = client_bin.parent / "horizon-ctl"
            if not ctl_bin.is_file():
                ctl_bin = htr.DEFAULT_CTL
            res_dir = htr.find_resources(client_bin)
            # Run sequentially on shared INSTANCE_DIR (so saves/mods stay clean)
            for pid, _ in installed:
                results["native_headless"].append(verify_one_headless(pid, client_bin, ctl_bin, res_dir, False))

    print(json.dumps(results, indent=2))
    nb_ok = (results["native_build"] is None) or results["native_build"]["ok"]
    c_ok = all(r["ok"] for r in results["content"])
    nh_ok = all(r["ok"] for r in results["native_headless"])
    raise SystemExit(0 if (nb_ok and c_ok and nh_ok) else 1)


if __name__ == "__main__":
    main()
