#!/usr/bin/env python3
"""Open batched 3-mod PRs against horizon-rust/horizon-mods from Dawnforger/horizon-mods.

Reads manifest/registry_batches.json and copies each batch's mods/<id>.toml +
icons/<id>.png from --stage-dir onto a fresh branch off upstream/main.
Idempotent/resumable via manifest/registry_submission_prs.json.
"""
from __future__ import annotations

import argparse
import json
import pathlib
import shutil
import subprocess
import sys
import time

REPO = pathlib.Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
HMS = pathlib.Path("/home/dawn/Documents/Claude/horizon-mods-submit")
BATCHES_PATH = REPO / "manifest" / "registry_batches.json"
PRS_LOG_PATH = REPO / "manifest" / "registry_submission_prs.json"
RECEIPT_URL = "https://github.com/Dawnforger/atm10-aeronautics-horizon/releases/download/v0.5.0-registry/build-receipt-v0.5.0.md"


def run(cmd: list[str], cwd: pathlib.Path | None = None, check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=cwd, check=check, capture_output=True, text=True)


def parse_range(spec: str, max_batch: int) -> list[int]:
    out: set[int] = set()
    for part in spec.split(","):
        part = part.strip()
        if not part:
            continue
        if "-" in part:
            a, b = part.split("-", 1)
            out.update(range(int(a), int(b) + 1))
        else:
            out.add(int(part))
    return sorted(x for x in out if 1 <= x <= max_batch)


def build_pr_body(batch: dict) -> str:
    mods = batch["mods"]
    lines = [
        "🤖 Agent: for Dawnforger.",
        "",
        f"Adds **{len(mods)}** ATM10 Aeronautics Horizon port(s) (batch `{batch['batch']}` of `58`) for Minecraft `26.4.1`:",
        "",
    ]
    for m in mods:
        kind_note = "native-mod" if m["kind"] == "native-mod" else "content-only mod"
        if m["is_cleanroom"]:
            prov = (
                f"clean-room rewrite inspired by [{m['name']}]({m['upstream_url']}) — "
                f"original Rust code & procedural art, zero upstream files copied"
            )
        else:
            prov = (
                f"unofficial port of [{m['name']}]({m['upstream_url']}) (`{m['license']}`), "
                f"upstream attribution + LICENSE/NOTICE preserved"
            )
        lines.append(
            f"- **`{m['pkg_id']}` `{m['version']}`** (`{kind_note}`, `{m['license']}`, ~{m['parity_pct']}% parity) — {prov}"
        )
        lines.append(f"  - Package: {m['release_url']}")
        lines.append(f"  - SHA-256: `{m['sha256']}`")

    lines += [
        "",
        "## Exact-SDK Build & Verification Proof",
        f"- **Build receipt (all 173 packages, `native-mods.json`, boot log):** {RECEIPT_URL}",
        "- **Pinned build:** Minecraft `26.4.1`, Horizon SDK `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (Nightly 2026-12-25), `horizon-mixins` `4b21053b491513f3991272cca1898e39889de06c`",
        "- **Full-pack live build:** `horizon-launcher native-build` compiled `native-0342a42-31e1ade109fa` (271 active native mods, 45 s) and booted headless to world spawn (`14824` block sprites at 32 px, `live features ready in 1.18s`, `0` panics/overflows)",
        "- **Checks passed locally:** `cargo-horizon-mod check` (`66610a21`), `cargo-horizon-mod registry review`, `cargo-horizon-mod registry check` (`0` errors), and `scripts/texture_review.py` (`0` Minecraft texture matches)",
        "- **Standalone:** Zero `[[jar]]` downloads required; zero ARR or Mojang assets included.",
        "",
        "## Checklist",
        "- [x] I made this or have the right to publish it under the named SPDX license; ports credit and link the original (or are clean-room rewrites with original code and art).",
        "- [x] Contains no code, assets, or data from Minecraft, Mojang, or Microsoft, and nothing harmful.",
        "- [x] I accept [MOD-POLICY.md](https://github.com/horizon-rust/horizon-mods/blob/main/MOD-POLICY.md).",
        "- [x] The `source` link contains the code these files were built from (`https://github.com/Dawnforger/atm10-aeronautics-horizon`).",
        "- [x] `cargo-horizon-mod check` and `scripts/texture_review.py` pass for every package in this PR.",
    ]
    return "\n".join(lines) + "\n"


def check_staging_count() -> int:
    r = run(["gh", "api", "repos/horizon-rust/horizon-mods/releases/tags/staging", "--jq", ".assets | length"], check=False)
    if r.returncode != 0:
        return -1
    return int(r.stdout.strip() or "0")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--batches", required=True, help="e.g. 1-1 or 2-58")
    ap.add_argument("--stage-dir", default="/tmp/atm10a-reg-stage")
    ap.add_argument("--delay", type=float, default=4.0, help="Seconds between PR creations")
    args = ap.parse_args()

    stage = pathlib.Path(args.stage_dir)
    data = json.loads(BATCHES_PATH.read_text())
    selected = parse_range(args.batches, data["total_batches"])

    prs_log: dict[str, dict] = {}
    if PRS_LOG_PATH.exists():
        prs_log = json.loads(PRS_LOG_PATH.read_text())

    # Refresh upstream/main once
    run(["git", "fetch", "upstream", "main", "--depth=1"], cwd=HMS)

    for bnum in selected:
        key = str(bnum)
        if key in prs_log and prs_log[key].get("url"):
            print(f"[batch {bnum:02d}] already submitted: {prs_log[key]['url']}")
            continue

        if bnum > 1 and (bnum % 15 == 0):
            cnt = check_staging_count()
            print(f"[safety check] staging assets count = {cnt}")
            if cnt >= 880:
                print(f"STOPPING: staging release at {cnt} assets (>= 880 limit)!")
                sys.exit(2)

        batch = data["batches"][bnum - 1]
        branch = batch["branch"]
        mods = batch["mods"]

        # Create clean branch off upstream/main
        run(["git", "checkout", "-q", "-B", branch, "upstream/main"], cwd=HMS)
        for m in mods:
            pid = m["pkg_id"]
            shutil.copy2(stage / "mods" / f"{pid}.toml", HMS / "mods" / f"{pid}.toml")
            shutil.copy2(stage / "icons" / f"{pid}.png", HMS / "icons" / f"{pid}.png")

        run(["git", "add", "mods", "icons"], cwd=HMS)
        names = ", ".join(m["name"] for m in mods)
        ver_set = sorted({m["version"] for m in mods})
        ver_label = ver_set[0] if len(ver_set) == 1 else "alpha"
        title = f"Add {names} {ver_label}"
        if len(title) > 120:
            title = f"Add ATM10A batch {bnum:02d}: " + ", ".join(m["pkg_id"] for m in mods)

        run(["git", "commit", "-q", "-m", title], cwd=HMS)
        run(["git", "push", "-f", "origin", branch], cwd=HMS)

        body = build_pr_body(batch)
        body_file = pathlib.Path(f"/tmp/atm10a-pr-body-{bnum:02d}.md")
        body_file.write_text(body)

        r = run([
            "gh", "pr", "create",
            "-R", "horizon-rust/horizon-mods",
            "--head", f"Dawnforger:{branch}",
            "--base", "main",
            "--title", title,
            "--body-file", str(body_file),
        ], cwd=HMS, check=False)
        if r.returncode != 0:
            print(f"[batch {bnum:02d}] FAILED gh pr create: {r.stderr.strip()}")
            sys.exit(1)

        url = r.stdout.strip().splitlines()[-1].strip()
        pr_num = int(url.rstrip("/").split("/")[-1])
        prs_log[key] = {
            "batch": bnum,
            "branch": branch,
            "pr": pr_num,
            "url": url,
            "title": title,
            "mods": [m["pkg_id"] for m in mods],
        }
        PRS_LOG_PATH.write_text(json.dumps(prs_log, indent=2, sort_keys=True) + "\n")
        print(f"[batch {bnum:02d}/{data['total_batches']}] OPENED PR #{pr_num}: {url} ({', '.join(m['pkg_id'] for m in mods)})")

        if bnum != selected[-1] and args.delay > 0:
            time.sleep(args.delay)

    run(["git", "checkout", "-q", "main"], cwd=HMS)
    print(f"Done. Total recorded PRs: {len(prs_log)}")


if __name__ == "__main__":
    main()
