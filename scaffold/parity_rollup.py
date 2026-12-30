#!/usr/bin/env python3
"""Roll up per-mod verified parity %, texture %, per-wave stats, and combined overall parity %.

Reads:
  - manifest/atm10a_inventory.json (exact wave ordering)
  - ports/<id>/STATUS.json
  - ports/<id>/tests/texture_audit.json
  - ports/<id>/tests/headless_result.json
  - ports/<id>/PARITY_VERIFICATION.json (written ONLY by @verifier)

Writes:
  - manifest/PARITY_REPORT.md
  - manifest/PORTING_BOARD.md
"""
from __future__ import annotations

import json
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

ROOT = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
PORTS_DIR = ROOT / "ports"
MANIFEST_DIR = ROOT / "manifest"
INVENTORY_PATH = MANIFEST_DIR / "atm10a_inventory.json"
PARITY_REPORT_PATH = MANIFEST_DIR / "PARITY_REPORT.md"
PORTING_BOARD_PATH = MANIFEST_DIR / "PORTING_BOARD.md"

WAVE_TITLES = {
    1: "Content, Data-Driven & Micro Mods",
    2: "Small/Medium Utility & Gameplay Mods",
    3: "Tech, AE2, RS, Mekanism & Automation Addons",
    4: "Magic, Ars, Apotheosis, ATM & World Mods",
    5: "Major Storage, Decor, Macaw's & FTB Mods",
    6: "Create Aeronautics Ecosystem & Mega-Mods",
}


def load_json(path: Path) -> dict[str, Any] | None:
    if not path.is_file():
        return None
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else None
    except Exception:
        return None


def main() -> None:
    inv = json.loads(INVENTORY_PATH.read_text(encoding="utf-8"))
    mods = [m for m in inv.get("mods", []) if m.get("category") == "to_port"]

    # Sort inside each wave by classes, then port_id (matches original PORTING_BOARD order)
    # Better: preserve existing PORTING_BOARD order if present!
    existing_order: list[str] = []
    if PORTING_BOARD_PATH.is_file():
        for line in PORTING_BOARD_PATH.read_text(encoding="utf-8").splitlines():
            if line.startswith("| `"):
                pid = line.split("`")[1]
                if pid and pid != "port_id":
                    existing_order.append(pid)
    order_idx = {pid: i for i, pid in enumerate(existing_order)}

    mods.sort(key=lambda m: (int(m.get("wave") or 99), order_idx.get(m["port_id"], 99999), int(m.get("classes") or 0), m["port_id"]))

    rows: list[dict[str, Any]] = []
    by_wave: dict[int, list[dict[str, Any]]] = defaultdict(list)

    for m in mods:
        pid = m["port_id"]
        wave = int(m.get("wave") or 0)
        classes = int(m.get("classes") or 0)
        data_files = int(m.get("data_files") or 0)
        asset_files = int(m.get("asset_files") or 0)
        st = load_json(PORTS_DIR / pid / "STATUS.json") or {}
        tex = load_json(PORTS_DIR / pid / "tests" / "texture_audit.json")
        hl = load_json(PORTS_DIR / pid / "tests" / "headless_result.json")
        ver = load_json(PORTS_DIR / pid / "PARITY_VERIFICATION.json")

        verdict = str(ver.get("verdict", "PENDING")).upper() if ver else "PENDING"
        approved = verdict == "APPROVED"
        status_parity = float(st.get("parity_pct") or 0)
        verified_parity = float(ver.get("parity_pct")) if (approved and ver and ver.get("parity_pct") is not None) else None
        effective_parity = verified_parity if verified_parity is not None else status_parity

        tex_pct = None
        if ver and ver.get("texture_score_pct") is not None:
            tex_pct = float(ver["texture_score_pct"])
        elif tex and tex.get("texture_score_pct") is not None:
            tex_pct = float(tex["texture_score_pct"])

        furn_cnt = int((tex or {}).get("blocks", {}).get("furnace_templates_count", 0))
        fb_cnt = int((tex or {}).get("blocks", {}).get("template_fallback_risk_count", 0))
        arr_cnt = int((tex or {}).get("arr_leaks", {}).get("count", 0))
        ldr_cnt = int((tex or {}).get("blocks", {}).get("custom_loaders_count", 0)) + int((tex or {}).get("items", {}).get("custom_loaders_count", 0))
        up_ldr_cnt = int((tex or {}).get("upstream_custom_loaders", {}).get("count", 0))
        hl_state = "pass" if (hl and hl.get("ok")) else str(st.get("headless") or "unknown")
        weight = max(1.0, float(classes) + (data_files / 200.0))

        row = {
            "port_id": pid,
            "name": m.get("name", pid),
            "wave": wave,
            "mode": st.get("mode") or m.get("mode") or "native",
            "policy": st.get("asset_policy") or m.get("asset_policy") or "UNKNOWN",
            "classes": classes,
            "data_files": data_files,
            "asset_files": asset_files,
            "status": st.get("status", "unknown"),
            "status_parity": status_parity,
            "verified_parity": verified_parity,
            "effective_parity": effective_parity,
            "verdict": verdict,
            "approved": approved,
            "tex_pct": tex_pct,
            "tex_applicable": bool((tex or {}).get("applicable", False)),
            "tex_ok": bool((tex or {}).get("ok", False)) if tex else None,
            "furn_cnt": furn_cnt,
            "fb_cnt": fb_cnt,
            "arr_cnt": arr_cnt,
            "ldr_cnt": ldr_cnt,
            "up_ldr_cnt": up_ldr_cnt,
            "headless": hl_state,
            "tests_summary": str(st.get("tests_summary") or "").replace("|", "/").replace("\n", " "),
            "weight": weight,
            "class_weight": max(1.0, float(classes)),
            "verifier_notes": str((ver or {}).get("notes") or "").replace("|", "/").replace("\n", " "),
        }
        rows.append(row)
        by_wave[wave].append(row)

    total = len(rows)
    approved_rows = [r for r in rows if r["approved"]]
    audited_rows = [r for r in rows if r["tex_pct"] is not None]
    tex_app_rows = [r for r in rows if r["tex_pct"] is not None and r["tex_applicable"]]

    def mean(vals: list[float]) -> float:
        return sum(vals) / len(vals) if vals else 0.0

    def wmean(rlist: list[dict[str, Any]], val_key: str, w_key: str = "weight") -> float:
        num = sum(float(r[val_key]) * float(r[w_key]) for r in rlist if r[val_key] is not None)
        den = sum(float(r[w_key]) for r in rlist if r[val_key] is not None)
        return (num / den) if den > 0 else 0.0

    combined_unw = mean([r["effective_parity"] for r in rows])
    combined_cw = wmean(rows, "effective_parity", "class_weight")
    combined_ew = wmean(rows, "effective_parity", "weight")
    ver_unw = mean([r["verified_parity"] for r in approved_rows if r["verified_parity"] is not None])
    ver_cw = wmean(approved_rows, "verified_parity", "class_weight")
    tex_mean_all = mean([r["tex_pct"] for r in audited_rows if r["tex_pct"] is not None])
    tex_mean_app = mean([r["tex_pct"] for r in tex_app_rows if r["tex_pct"] is not None])
    arr_leak_mods = sum(1 for r in rows if r["arr_cnt"] > 0)
    furn_mods = sum(1 for r in rows if r["furn_cnt"] > 0)
    fb_mods = sum(1 for r in rows if r["fb_cnt"] > 0)

    ts = datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M UTC")

    # 1. Write manifest/PARITY_REPORT.md
    lines: list[str] = [
        "# ATM10 Aeronautics → Horizon Parity & Texture Report",
        "",
        f"Updated: `{ts}` · Target: Horizon Nightly `nightly-2026-12-25-0342a42` (MC `26.4.1`).",
        "",
        "## Combined Summary (All 173 Ported Mods)",
        "",
        "| Metric | Value |",
        "|---|---:|",
        f"| Total Ported Mods | **{total}** |",
        f"| Verifier `APPROVED` | **{len(approved_rows)} / {total}** ({100*len(approved_rows)/max(1,total):.1f}%) |",
        f"| Rejected / Pending | {sum(1 for r in rows if r['verdict']=='REJECTED')} rejected · {sum(1 for r in rows if r['verdict']=='PENDING')} pending |",
        f"| **Combined Parity (Unweighted — Verified + Current)** | **{combined_unw:.2f}%** |",
        f"| **Combined Parity (Class-Weighted — Verified + Current)** | **{combined_cw:.2f}%** |",
        f"| **Combined Parity (Complexity-Weighted: classes + data/200)** | **{combined_ew:.2f}%** |",
        f"| Verified-Only Mean Parity (`APPROVED` mods) | {ver_unw:.2f}% unweighted · {ver_cw:.2f}% class-weighted |",
        f"| Texture Score (Audited: {len(audited_rows)}/{total}) | {tex_mean_all:.2f}% all · {tex_mean_app:.2f}% blocks/items mods ({len(tex_app_rows)}) |",
        f"| Mods with ARR Byte-Identical Leaks | **{arr_leak_mods}** |",
        f"| Mods using `minecraft:furnace`/`barrel`/`smoker`/`blast_furnace` Templates | {furn_mods} ({fb_mods} with fallback risk) |",
        "",
        "> **Note on Mekanism:** `mekanism.hmod` in `atm10a-live` is a third-party `26.3` Horizon registry mod (not one of these 173 ATM10A ports). It is excluded from the 173-mod roll-up.",
        "",
        "## Per-Wave Rollup",
        "",
        "| Wave | Description | Approved / Total | Combined Unweighted | Class-Weighted | Verified-Only | Mean Tex |",
        "|---|---|---:|---:|---:|---:|---:|",
    ]
    for w in sorted(by_wave.keys()):
        wr = by_wave[w]
        wa = [r for r in wr if r["approved"]]
        w_tex = [r["tex_pct"] for r in wr if r["tex_pct"] is not None]
        wa_ver = [r["verified_parity"] for r in wa if r["verified_parity"] is not None]
        wa_str = f"{mean(wa_ver):.1f}%" if wa_ver else "—"
        wt_str = f"{mean(w_tex):.1f}%" if w_tex else "—"
        lines.append(
            f"| {w} | {WAVE_TITLES.get(w, '')} | {len(wa)} / {len(wr)} | "
            f"{mean([r['effective_parity'] for r in wr]):.1f}% | "
            f"{wmean(wr, 'effective_parity', 'class_weight'):.1f}% | "
            f"{wa_str} | "
            f"{wt_str} |"
        )

    lines.extend([
        "",
        "## Per-Mod Table (Exact Porting Board Order)",
        "",
        "| Wave | `port_id` | Classes | Audit | Parity | Tex | Furn/FB | Ldr (Up) | ARR | Headless | Notes |",
        "|---:|---|---:|---|---:|---:|---:|---:|---:|---|---|",
    ])
    for r in rows:
        p_str = f"**{r['verified_parity']:.0f}%**" if r["verified_parity"] is not None else f"{r['effective_parity']:.0f}%*"
        t_str = f"{r['tex_pct']:.0f}%" if r["tex_pct"] is not None else "—"
        note_short = (r["verifier_notes"] or "")[:90]
        lines.append(
            f"| {r['wave']} | `{r['port_id']}` | {r['classes']} | {r['verdict']} | {p_str} | {t_str} | "
            f"{r['furn_cnt']}/{r['fb_cnt']} | {r['ldr_cnt']} ({r['up_ldr_cnt']}) | {r['arr_cnt']} | {r['headless']} | {note_short} |"
        )
    lines.extend(["", "`*` = provisional `STATUS.json` parity (awaiting `@verifier` `APPROVED` sign-off).", ""])
    PARITY_REPORT_PATH.write_text("\n".join(lines), encoding="utf-8")

    # 2. Refresh manifest/PORTING_BOARD.md (keep clean structure + add Audit & Tex)
    cats = inv.get("categories", {})
    ap_counts = inv.get("asset_policies", {})
    pb: list[str] = [
        "# ATM10 Aeronautics → Horizon Porting Board",
        "",
        "Pinned target: **Horizon Nightly `nightly-2026-12-25-0342a42`** (`0342a42`, MC `26.4.1`, mixins `4b21053`).",
        f"Combined Parity (all {total} ports): **{combined_unw:.2f}%** unweighted · **{combined_cw:.2f}%** class-weighted · Verifier `APPROVED`: **{len(approved_rows)}/{total}** (see `manifest/PARITY_REPORT.md`).",
        "",
        "## Summary",
        "",
        "| Category | Count |",
        "|---|---|",
        f"| Total ATM10A Jars | **{inv.get('total_jars', 429)}** |",
        f"| Already Ported (in Horizon Registry) | {cats.get('already_ported', 138)} |",
        f"| Disregarded (Perf / Shader / Infra / Java-only) | {cats.get('disregarded', 42)} |",
        f"| Libraries / Compat / KubeJS / JEI Glue (inlined) | {cats.get('library_or_inlined', 76)} |",
        f"| **To Port** | **{total}** |",
        "",
        f"Asset policy breakdown among `to_port`: `{ap_counts.get('PERMISSIVE_EXTRACT', 55)}` permissive extract, `{ap_counts.get('ARR_USE_JAR', 118)}` ARR / external `use-jar`.",
        "",
        "| Wave | Description | Total | Verified | Audit Approved | Built | In Progress / Pending | Failed | Mean Parity |",
        "|---|---|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for w in sorted(by_wave.keys()):
        wr = by_wave[w]
        v_cnt = sum(1 for r in wr if r["status"] == "verified")
        a_cnt = sum(1 for r in wr if r["approved"])
        b_cnt = sum(1 for r in wr if r["status"] == "built")
        f_cnt = sum(1 for r in wr if r["status"] == "failed")
        ip_cnt = len(wr) - v_cnt - b_cnt - f_cnt
        pb.append(
            f"| {w} | {WAVE_TITLES.get(w, '')} | {len(wr)} | {v_cnt} | {a_cnt} | {b_cnt} | {ip_cnt} | {f_cnt} | {mean([r['effective_parity'] for r in wr]):.1f}% |"
        )
    pb.append("")

    for w in sorted(by_wave.keys()):
        wr = by_wave[w]
        pb.extend([
            f"## Wave {w} — {WAVE_TITLES.get(w, '')} ({len(wr)})",
            "",
            "| `port_id` | Name | Mode | Policy | Classes | Data | Assets | Status | Audit | Parity | Tex | Tests | Headless |",
            "|---|---|---|---|---:|---:|---:|---|---|---:|---:|---|---|",
        ])
        for r in wr:
            p_str = f"{r['effective_parity']:.0f}%"
            t_str = f"{r['tex_pct']:.0f}%" if r["tex_pct"] is not None else "—"
            pb.append(
                f"| `{r['port_id']}` | {r['name']} | {r['mode']} | {r['policy']} | {r['classes']} | {r['data_files']} | {r['asset_files']} | "
                f"{r['status']} | {r['verdict']} | {p_str} | {t_str} | {r['tests_summary']} | {r['headless']} |"
            )
        pb.append("")

    PORTING_BOARD_PATH.write_text("\n".join(pb), encoding="utf-8")
    print(
        f"ROLLUP OK: {len(approved_rows)}/{total} APPROVED | "
        f"unweighted={combined_unw:.2f}% | class_weighted={combined_cw:.2f}% | "
        f"complexity_weighted={combined_ew:.2f}% | tex_all={tex_mean_all:.1f}% | arr_leaks={arr_leak_mods}"
    )


if __name__ == "__main__":
    main()
