#!/usr/bin/env python3
"""Headless AI test runner for Horizon using --headless --control + horizon-ctl.

Works concurrently: every run gets an isolated --game-dir, --home, and unique Unix socket.

Examples:
  # Smoke test stock Horizon 0342a42
  python3 scaffold/headless_test_runner.py --smoke

  # Test a content mod .hmod directly on stock Horizon
  python3 scaffold/headless_test_runner.py --dev-mod dist/nullscape.hmod --spec ports/nullscape/tests/headless_spec.json --out ports/nullscape/tests/headless_result.json

  # Test native mod(s) using a compiled native horizon-client
  python3 scaffold/headless_test_runner.py --client /path/to/native/horizon-client --game-dir /path/to/atm10a-test --spec ports/foo/tests/headless_spec.json --out ports/foo/tests/headless_result.json
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
import time
from pathlib import Path

BASE_VERSION_DIR = Path("/home/dawn/.local/share/horizon-launcher/versions/nightly-2026-12-25-0342a42")
DEFAULT_CLIENT = BASE_VERSION_DIR / "horizon-client"
DEFAULT_CTL = BASE_VERSION_DIR / "horizon-ctl"
DEFAULT_RESOURCES = BASE_VERSION_DIR / ".local" / "horizon-client" / "26.4.1"
FALLBACK_RESOURCES = BASE_VERSION_DIR / ".local"


def find_resources(client_path: Path) -> Path:
    # Check client's own version dir first, then base nightly
    for base in (client_path.parent, BASE_VERSION_DIR):
        for rel in (
            Path(".local") / "horizon-client" / "26.4.1",
            Path(".local") / "horizon-client",
            Path(".local"),
        ):
            cand = base / rel
            if (cand / "horizon-resources.json").is_file():
                return cand
    return DEFAULT_RESOURCES


def ctl_call(ctl_bin: Path, sock: Path, args: list[str], timeout: int = 30) -> tuple[int, str, dict | None]:
    cmd = [str(ctl_bin), "--socket", str(sock), "--timeout", str(timeout)] + args
    try:
        res = subprocess.run(cmd, text=True, capture_output=True, timeout=timeout + 10)
    except subprocess.TimeoutExpired:
        return 124, "timeout", None
    raw = (res.stdout or res.stderr).strip()
    parsed = None
    if raw:
        try:
            parsed = json.loads(raw)
        except Exception:
            pass
    return res.returncode, raw, parsed


def wait_for_socket(sock: Path, proc: subprocess.Popen, timeout: float = 45.0) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        if sock.exists():
            return True
        if proc.poll() is not None:
            return False
        time.sleep(0.25)
    return False


def run_spec(
    client_bin: Path,
    ctl_bin: Path,
    resources_dir: Path,
    spec: dict,
    *,
    dev_mods: list[Path] | None = None,
    game_dir: Path | None = None,
    world_name: str = "headless_test",
    wait_ready_timeout: int = 120,
) -> dict:
    temp_root = Path(tempfile.mkdtemp(prefix=f"hzn-hl-{spec.get('mod_id','smoke')}-"))
    own_game_dir = game_dir is None
    eff_game_dir = game_dir or (temp_root / "game")
    eff_home = temp_root / "home"
    eff_game_dir.mkdir(parents=True, exist_ok=True)
    eff_home.mkdir(parents=True, exist_ok=True)
    sock = Path(f"/tmp/hzn-hl-{spec.get('mod_id','smoke')}-{os.getpid()}-{int(time.time()*1000)%100000}.sock")
    log_path = temp_root / "client.log"

    # Also copy staged jars if any exist in default horizon home
    default_jars = Path.home() / ".local" / "share" / "horizon" / "jars"
    if default_jars.is_dir() and not (eff_home / "jars").exists():
        (eff_home / "jars").symlink_to(default_jars)

    # Clean previous test world inside isolated temp runs (or stale hl_* worlds) so missing-mod prompts never block wait-ready.
    if world_name.startswith("hl_") or own_game_dir:
        stale_world = eff_game_dir / "saves" / world_name
        if stale_world.exists():
            shutil.rmtree(stale_world, ignore_errors=True)

    cmd = [
        str(client_bin),
        "--headless",
        "--control",
        "--control-socket", str(sock),
        "--resources", str(resources_dir),
        "--game-dir", str(eff_game_dir),
        "--home", str(eff_home),
        "--world", world_name,
        "--seed", "42",
        "--creative",
        "--test-terrain",
        "--no-pause",
        "--render-distance", "4",
        "--no-experimental-warning",
    ]
    for dm in (dev_mods or []):
        cmd.extend(["--dev-mod", str(dm)])

    report = {
        "mod_id": spec.get("mod_id", "smoke"),
        "client": str(client_bin),
        "resources": str(resources_dir),
        "dev_mods": [str(d) for d in (dev_mods or [])],
        "ok": False,
        "steps": [],
        "log_errors": [],
        "log_tail": "",
        "elapsed_s": 0.0,
    }
    t0 = time.time()
    proc = None
    try:
        with log_path.open("w") as lf:
            proc = subprocess.Popen(cmd, stdout=lf, stderr=subprocess.STDOUT, cwd=str(eff_game_dir))

        if not wait_for_socket(sock, proc, timeout=45.0):
            report["steps"].append({"step": "socket_start", "ok": False, "detail": f"socket never appeared; exit={proc.poll()}"})
            return report

        rc, raw, parsed = ctl_call(ctl_bin, sock, ["wait-ready"], timeout=wait_ready_timeout)
        ok_ready = (rc == 0)
        report["steps"].append({"step": "wait-ready", "ok": ok_ready, "detail": raw[:400]})
        if not ok_ready:
            return report

        # Execute declarative steps
        def _parse_pos(step: dict) -> list[str] | None:
            for key in ("pos", "coords"):
                val = step.get(key)
                if isinstance(val, list) and len(val) == 3:
                    return [str(val[0]), str(val[1]), str(val[2])]
            if all(k in step for k in ("x", "y", "z")):
                return [str(step["x"]), str(step["y"]), str(step["z"])]
            return None

        seen_messages: list[str] = []
        for idx, st in enumerate(spec.get("steps") or []):
            action = st.get("action")
            step_ok = False
            detail = ""
            try:
                if action == "command":
                    rc, raw, parsed = ctl_call(ctl_bin, sock, ["command", st["cmd"]], timeout=30)
                    step_ok = (rc == 0)
                    if isinstance(parsed, dict):
                        for line in (parsed.get("chat") or []):
                            seen_messages.append(str(line))
                        if parsed.get("message"):
                            seen_messages.append(str(parsed["message"]))
                    detail = raw[:300]
                elif action == "wait":
                    time.sleep(float(st.get("seconds", 1.0)))
                    step_ok = True
                    detail = f"slept {st.get('seconds', 1.0)}s"
                elif action == "assert_message":
                    needle = st["contains"]
                    step_ok = False
                    rc = 1
                    raw = ""
                    for _attempt in range(8):
                        rc, raw, parsed = ctl_call(ctl_bin, sock, ["messages"], timeout=20)
                        if isinstance(parsed, dict):
                            for line in (parsed.get("chat") or []):
                                seen_messages.append(str(line))
                            if parsed.get("actionbar"):
                                seen_messages.append(str(parsed["actionbar"]))
                        haystack = "\n".join(seen_messages) + "\n" + raw
                        if rc == 0 and needle.lower() in haystack.lower():
                            step_ok = True
                            break
                        time.sleep(0.25)
                    detail = f"needle={needle!r} matched={step_ok} seen={seen_messages[-5:]}"
                elif action == "assert_inventory":
                    item = st["item"]
                    min_cnt = int(st.get("min", 1))
                    cnt = 0
                    raw = ""
                    rc = 1
                    for _attempt in range(8):
                        rc, raw, parsed = ctl_call(ctl_bin, sock, ["inventory"], timeout=20)
                        cnt = 0
                        if isinstance(parsed, dict):
                            counts = parsed.get("counts") or {}
                            cnt = int(counts.get(item, 0))
                            if cnt == 0:
                                for key in ("hotbar", "main", "items", "armor", "offhand"):
                                    for slot in (parsed.get(key) or []):
                                        if isinstance(slot, dict) and (slot.get("id") == item or slot.get("item") == item):
                                            cnt += int(slot.get("count", 1))
                        if rc == 0 and cnt >= min_cnt:
                            break
                        time.sleep(0.25)
                    step_ok = (rc == 0) and (cnt >= min_cnt)
                    detail = f"{item} count={cnt} (need>={min_cnt}) raw={raw[:200]}"
                elif action == "assert_block":
                    pos = _parse_pos(st)
                    if pos is None:
                        step_ok = False
                        detail = f"malformed assert_block pos in step: {st!r}"
                    else:
                        expect = st.get("contains") or st.get("block") or st.get("state") or st.get("is") or ""
                        step_ok = False
                        raw = ""
                        for _attempt in range(6):
                            rc, raw, _ = ctl_call(ctl_bin, sock, ["block"] + pos, timeout=20)
                            if rc == 0 and expect.lower() in raw.lower():
                                step_ok = True
                                break
                            time.sleep(0.25)
                        detail = raw[:300]
                elif action == "interact":
                    pos = _parse_pos(st)
                    if pos is None:
                        step_ok = False
                        detail = f"malformed interact pos in step: {st!r}"
                    else:
                        rc, raw, _ = ctl_call(ctl_bin, sock, ["interact"] + pos, timeout=20)
                        step_ok = (rc == 0)
                        detail = raw[:300]
                elif action == "raw":
                    rc, raw, _ = ctl_call(ctl_bin, sock, st["args"], timeout=30)
                    step_ok = (rc == 0)
                    if "contains" in st:
                        step_ok = step_ok and (st["contains"].lower() in raw.lower())
                    detail = raw[:300]
                else:
                    detail = f"unknown action: {action}"
            except Exception as exc:
                step_ok = False
                detail = f"step error: {type(exc).__name__}: {exc}"
            report["steps"].append({"step": f"{idx}:{action}", "ok": step_ok, "detail": detail})

        # Clean quit
        ctl_call(ctl_bin, sock, ["quit"], timeout=15)
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.terminate()
            proc.wait(timeout=5)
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
            log_text = log_path.read_text(encoding="utf-8", errors="replace")
            report["log_tail"] = "\n".join(log_text.splitlines()[-40:])
            for pat in (spec.get("forbidden_log_patterns") or []):
                for line in log_text.splitlines():
                    if re.search(pat, line, re.I):
                        report["log_errors"].append(line[:250])
        report["elapsed_s"] = round(time.time() - t0, 2)
        report["ok"] = (
            all(s["ok"] for s in report["steps"])
            and len(report["steps"]) > 0
            and not report["log_errors"]
        )
        shutil.rmtree(temp_root, ignore_errors=True)
    return report


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--smoke", action="store_true")
    ap.add_argument("--client", type=Path, default=DEFAULT_CLIENT)
    ap.add_argument("--ctl", type=Path, default=DEFAULT_CTL)
    ap.add_argument("--resources", type=Path, default=None)
    ap.add_argument("--dev-mod", type=Path, action="append", default=[])
    ap.add_argument("--game-dir", type=Path, default=None)
    ap.add_argument("--spec", type=Path, default=None)
    ap.add_argument("--out", type=Path, default=None)
    ap.add_argument("--world", default="headless_test")
    ap.add_argument("--timeout", type=int, default=120)
    args = ap.parse_args()

    res_dir = args.resources or find_resources(args.client)
    if args.smoke:
        spec = {
            "mod_id": "smoke",
            "steps": [
                {"action": "raw", "args": ["hello"], "contains": "protocol"},
                {"action": "command", "cmd": "say horizon_headless_smoke_ok"},
                {"action": "assert_message", "contains": "horizon_headless_smoke_ok"},
            ],
            "forbidden_log_patterns": ["panicked at"],
        }
    elif args.spec:
        spec = json.loads(args.spec.read_text(encoding="utf-8"))
    else:
        raise SystemExit("Pass --smoke or --spec PATH")

    report = run_spec(
        args.client,
        args.ctl,
        res_dir,
        spec,
        dev_mods=args.dev_mod,
        game_dir=args.game_dir,
        world_name=args.world,
        wait_ready_timeout=args.timeout,
    )
    txt = json.dumps(report, indent=2)
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(txt + "\n", encoding="utf-8")
    print(txt)
    raise SystemExit(0 if report["ok"] else 1)


if __name__ == "__main__":
    main()
