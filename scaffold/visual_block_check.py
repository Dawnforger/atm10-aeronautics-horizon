#!/usr/bin/env python3
"""Visual block & texture check for a Horizon mod using GUI mode + horizon-ctl screenshot.

Places up to 12 representative declared blocks (prioritizing furnace/template/custom-loader
blocks) on a lit platform, sets a clean 3/4 view-only camera pose, captures a PNG screenshot,
and scans the client log for missing texture/model warnings.

Usage:
  python3 scaffold/visual_block_check.py <port_id> --out <png_path> [--client <bin>] [--game-dir <dir>] [--dev-mod <hmod>] [--json-out <path>]
"""
from __future__ import annotations

import argparse
import json
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
PORTS_DIR = ROOT / "ports"
DIST_DIR = ROOT / "dist"
BASE_VER = Path("/home/dawn/.local/share/horizon-launcher/versions/nightly-2026-12-25-0342a42")
DEFAULT_CLIENT = BASE_VER / "horizon-client"
DEFAULT_CTL = BASE_VER / "horizon-ctl"
DEFAULT_RES = BASE_VER / ".local" / "horizon-client" / "26.4.1"
INSTANCES_JSON = Path.home() / ".local" / "share" / "horizon-launcher" / "instances.json"
DEFAULT_GAME_DIR = Path.home() / ".local" / "share" / "horizon" / "instances" / "atm10a-test"

LOG_WARN_PATTERNS = [
    r"using the missing texture",
    r"missing block model",
    r"missing item model",
    r"block models? incomplete",
    r"unable to load model",
    r"failed to load texture",
    r"missing texture",
    r"unknown block",
    r"error loading",
]


def find_built_test_client() -> Path:
    if INSTANCES_JSON.is_file():
        data = json.loads(INSTANCES_JSON.read_text(encoding="utf-8"))
        inst = (data.get("instances") or {}).get("atm10a-test")
        if inst and inst.get("version"):
            cand = Path.home() / ".local" / "share" / "horizon-launcher" / "versions" / inst["version"] / "horizon-client"
            if cand.is_file():
                return cand
    return DEFAULT_CLIENT


def pick_blocks(port_id: str, max_blocks: int = 12) -> list[str]:
    mod_dir = PORTS_DIR / port_id / "mod"
    audit_path = PORTS_DIR / port_id / "tests" / "texture_audit.json"
    priority: list[str] = []
    if audit_path.is_file():
        au = json.loads(audit_path.read_text(encoding="utf-8"))
        for ft in au.get("blocks", {}).get("furnace_templates", []):
            priority.append(ft.split(" -> ")[0].strip())
        for fb in au.get("blocks", {}).get("template_fallback_risk", []):
            priority.append(fb.split(" ")[0].strip())
        for mb in au.get("blocks", {}).get("missing_blockstates", []):
            priority.append(mb.strip())

    all_blocks: list[str] = []
    data_dir = mod_dir / "data"
    if data_dir.is_dir():
        for p in sorted(data_dir.glob("*/horizon/block/*.json")):
            all_blocks.append(f"{p.parts[-4]}:{p.stem}")

    chosen: list[str] = []
    for b in priority + all_blocks:
        if b in all_blocks and b not in chosen:
            chosen.append(b)
        if len(chosen) >= max_blocks:
            break
    return chosen


def ctl(ctl_bin: Path, sock: Path, args: list[str], timeout: int = 25) -> tuple[int, str]:
    try:
        res = subprocess.run(
            [str(ctl_bin), "--socket", str(sock), "--timeout", str(timeout)] + args,
            text=True,
            capture_output=True,
            timeout=timeout + 10,
        )
        return res.returncode, (res.stdout or res.stderr).strip()
    except subprocess.TimeoutExpired:
        return 124, "timeout"


def wait_for_socket(sock: Path, proc: subprocess.Popen, timeout: float = 45.0) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        if sock.exists():
            return True
        if proc.poll() is not None:
            return False
        time.sleep(0.25)
    return False


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("port_id")
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--json-out", type=Path, default=None)
    ap.add_argument("--client", type=Path, default=None)
    ap.add_argument("--game-dir", type=Path, default=None)
    ap.add_argument("--dev-mod", type=Path, action="append", default=[])
    ap.add_argument("--blocks", nargs="*", default=None)
    ap.add_argument("--width", type=int, default=800)
    ap.add_argument("--height", type=int, default=600)
    ap.add_argument("--wait-ready", type=int, default=90)
    args = ap.parse_args()

    port_id = args.port_id
    st_path = PORTS_DIR / port_id / "STATUS.json"
    st = json.loads(st_path.read_text(encoding="utf-8")) if st_path.is_file() else {}
    pkg_id = st.get("pkg_id", port_id)
    mode = st.get("mode", "native")

    blocks = args.blocks if args.blocks is not None else pick_blocks(port_id, 12)
    args.out.parent.mkdir(parents=True, exist_ok=True)

    client_bin = args.client or (DEFAULT_CLIENT if (mode == "content" or args.dev_mod) else find_built_test_client())
    ctl_bin = client_bin.parent / "horizon-ctl"
    if not ctl_bin.is_file():
        ctl_bin = DEFAULT_CTL

    res_dir = DEFAULT_RES
    for cand in (
        client_bin.parent / ".local" / "horizon-client" / "26.4.1",
        BASE_VER / ".local" / "horizon-client" / "26.4.1",
    ):
        if (cand / "horizon-resources.json").is_file():
            res_dir = cand
            break

    temp_root = Path(tempfile.mkdtemp(prefix=f"hzn-vis-{pkg_id}-"))
    own_game_dir = (mode == "content" and args.game_dir is None)
    game_dir = args.game_dir or (temp_root / "game" if own_game_dir else DEFAULT_GAME_DIR)
    eff_home = temp_root / "home"
    game_dir.mkdir(parents=True, exist_ok=True)
    eff_home.mkdir(parents=True, exist_ok=True)

    default_jars = Path.home() / ".local" / "share" / "horizon" / "jars"
    if default_jars.is_dir() and not (eff_home / "jars").exists():
        (eff_home / "jars").symlink_to(default_jars)

    world_name = f"hl_vis_{pkg_id}"
    stale_world = game_dir / "saves" / world_name
    if stale_world.exists():
        shutil.rmtree(stale_world, ignore_errors=True)

    dev_mods = list(args.dev_mod)
    if mode == "content" and not dev_mods:
        hmod = DIST_DIR / f"{pkg_id}.hmod"
        if hmod.is_file():
            dev_mods.append(hmod)

    # Copy working graphics config if present (avoids amdgpu RADV issues on some configs)
    gfx_src = Path.home() / ".local" / "share" / "horizon" / "instances" / "atm10a-live" / "horizon-graphics.txt"
    gfx_dst = game_dir / "horizon-graphics.txt"
    if gfx_src.is_file() and not gfx_dst.is_file():
        shutil.copy2(gfx_src, gfx_dst)

    sock = Path(f"/tmp/hzn-vis-{pkg_id}-{os.getpid()}.sock")
    log_path = temp_root / "client.log"

    env = os.environ.copy()
    env.setdefault("DISPLAY", ":0")
    env.setdefault("WAYLAND_DISPLAY", "wayland-1")
    env.setdefault("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}")

    cmd = [
        str(client_bin),
        "--control",
        "--control-socket", str(sock),
        "--resources", str(res_dir),
        "--game-dir", str(game_dir),
        "--home", str(eff_home),
        "--world", world_name,
        "--seed", "42",
        "--width", str(args.width),
        "--height", str(args.height),
        "--creative",
        "--test-terrain",
        "--no-pause",
        "--no-experimental-warning",
    ]
    for dm in dev_mods:
        cmd.extend(["--dev-mod", str(dm)])

    report = {
        "port_id": port_id,
        "client": str(client_bin),
        "blocks_placed": [],
        "screenshot": str(args.out),
        "ok": False,
        "texture_warnings": [],
        "error": None,
    }

    proc = None
    try:
        with log_path.open("w") as lf:
            proc = subprocess.Popen(cmd, stdout=lf, stderr=subprocess.STDOUT, cwd=str(game_dir), env=env)

        if not wait_for_socket(sock, proc, timeout=45.0):
            report["error"] = f"socket never appeared; exit={proc.poll()}"
            raise RuntimeError(report["error"])

        rc, raw = ctl(ctl_bin, sock, ["wait-ready"], timeout=args.wait_ready)
        if rc != 0:
            report["error"] = f"wait-ready failed: {raw[:300]}"
            raise RuntimeError(report["error"])

        # Daytime, clear weather, flat stone platform + row of placed blocks
        ctl(ctl_bin, sock, ["command", "time set 6000"])
        ctl(ctl_bin, sock, ["command", "weather clear"])
        n = len(blocks)
        if n > 0:
            cols = min(6, n)
            rows = math.ceil(n / cols)
            x_min, x_max = -2, cols * 2
            z_min, z_max = -2, rows * 2
            ctl(ctl_bin, sock, ["command", f"fill {x_min} 79 {z_min} {x_max} 79 {z_max} minecraft:smooth_stone"])
            ctl(ctl_bin, sock, ["command", f"fill {x_min} 80 {z_min} {x_max} 84 {z_max} minecraft:air"])
            placed = []
            for idx, bid in enumerate(blocks):
                c = idx % cols
                r = idx // cols
                bx = c * 2
                bz = r * 2
                prc, praw = ctl(ctl_bin, sock, ["command", f"setblock {bx} 80 {bz} {bid}"])
                placed.append({"block": bid, "pos": [bx, 80, bz], "ok": prc == 0, "reply": praw[:120]})
            report["blocks_placed"] = placed

            # Position camera at clean 3/4 angle looking at center of grid
            cx = (cols - 1) * 1.0
            cz = (rows - 1) * 1.0
            cam_x = cx + 2.5
            cam_y = 82.8 + rows * 0.9
            cam_z = cz + 5.2 + max(cols, rows) * 0.8
            dx = cx - cam_x
            dy = 80.5 - cam_y
            dz = cz - cam_z
            yaw = math.degrees(math.atan2(-dx, dz))
            horiz = math.hypot(dx, dz)
            pitch = -math.degrees(math.atan2(dy, horiz))
            ctl(ctl_bin, sock, ["tp", f"{cx:.1f}", "82", f"{cam_z + 2.0:.1f}"])
            ctl(ctl_bin, sock, ["camera", "pose", f"{cam_x:.2f}", f"{cam_y:.2f}", f"{cam_z:.2f}", f"{yaw:.1f}", f"{pitch:.1f}", "--fov", "55"])
        else:
            ctl(ctl_bin, sock, ["tp", "0", "82", "0"])
            ctl(ctl_bin, sock, ["camera", "pose", "4", "84", "6", "145", "-20", "--fov", "60"])

        time.sleep(1.5)
        src_rc, src_raw = ctl(ctl_bin, sock, ["screenshot", str(args.out)], timeout=30)
        if src_rc != 0 or not args.out.is_file():
            report["error"] = f"screenshot failed: rc={src_rc} raw={src_raw[:300]}"
        else:
            report["ok"] = True

        ctl(ctl_bin, sock, ["quit"], timeout=15)
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.terminate()
            proc.wait(timeout=5)
    except Exception as exc:
        if not report["error"]:
            report["error"] = str(exc)
    finally:
        if proc is not None and proc.poll() is None:
            proc.kill()
            try:
                proc.wait(timeout=5)
            except Exception:
                pass
        if sock.exists():
            try:
                sock.unlink()
            except Exception:
                pass
        if log_path.exists():
            text = log_path.read_text(encoding="utf-8", errors="replace")
            rx = re.compile("|".join(LOG_WARN_PATTERNS), re.I)
            warns = [line[:240] for line in text.splitlines() if rx.search(line)]
            report["texture_warnings"] = warns[:80]
            if not report["ok"] and not report["error"]:
                report["error"] = "\n".join(text.splitlines()[-20:])
        # Remove temporary visual world
        vis_world = game_dir / "saves" / world_name
        if vis_world.exists():
            shutil.rmtree(vis_world, ignore_errors=True)
        shutil.rmtree(temp_root, ignore_errors=True)

    if args.json_out:
        args.json_out.parent.mkdir(parents=True, exist_ok=True)
        args.json_out.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")

    print(json.dumps(report, indent=2))
    raise SystemExit(0 if report["ok"] else 1)


if __name__ == "__main__":
    main()
