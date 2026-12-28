#!/usr/bin/env python3
"""Stamp out a Horizon 26.4.1 mod port matching Dawnforger's Occultism Claude scaffold.

Usage:
  python3 scaffold/new_mod_port.py <port_id> --jar <jar_path> --mode <content|native> [--force]
"""
import argparse
import json
import os
import re
import shutil
import stat
from pathlib import Path

from jar_inspector import inspect_jar, render_markdown

ROOT = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
PORTS_DIR = ROOT / "ports"
SDK_SOURCE = Path("/home/dawn/Documents/Claude/occultism-port/mod/.horizon/sdk")

HORIZON_GAME = "26.4.1"
HORIZON_REV = "0342a42bd8279d6d5ba4b06ef6f3271b797f5667"
HORIZON_MIXINS = "4b21053b491513f3991272cca1898e39889de06c"


def make_exec(path: Path) -> None:
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


def safe_toml_str(s: str) -> str:
    return (s or "").replace("\\", "\\\\").replace('"', '\\"').replace("\n", " ").strip()


def scaffold_mod(port_id: str, jar_path: Path, mode: str, force: bool = False) -> Path:
    port_dir = PORTS_DIR / port_id
    mod_dir = port_dir / "mod"
    if port_dir.exists() and (port_dir / "STATUS.json").exists() and not force:
        print(f"Skipping existing port {port_id} (use --force to overwrite)")
        return port_dir

    dossier = inspect_jar(jar_path)
    meta = dossier.get("meta") or {}
    mod_id_upstream = meta.get("modId") or port_id
    display_name = meta.get("displayName") or port_id
    license_name = meta.get("license") or "Unknown"
    authors = meta.get("authors") or "Original Author"
    url = meta.get("displayURL") or meta.get("issueTrackerURL") or ""
    policy = dossier["asset_policy"]

    # Determine Horizon package id (avoid colliding with existing registry ids)
    pkg_id = re.sub(r"[^a-z0-9_]", "_", port_id.lower()).strip("_")[:64]
    if not pkg_id or not pkg_id[0].isalpha():
        pkg_id = f"port_{pkg_id}"

    # Determine namespaces owned by the mod (exclude shared compat/loader namespaces so mods never collide)
    SHARED_SKIP_NS = {
        "minecraft", "c", "neoforge", "forge", "fabric", "curios", "trinkets", "accessories",
        "baubles", "jei", "emi", "rei", "jade", "waila", "theoneprobe", "patchouli", "kubejs",
        "modonomicon", "ftbquests", "ftblibrary", "guideme",
    }
    ns_list = []
    if mod_id_upstream and re.fullmatch(r"[a-z0-9_.-]+", mod_id_upstream.lower()):
        ns_list.append(mod_id_upstream.lower())
    for ns in sorted(set(list(dossier.get("assets_by_ns", {}).keys()) + list(dossier.get("data_by_ns", {}).keys()))):
        if ns not in SHARED_SKIP_NS and ns not in ns_list:
            ns_list.append(ns)
    extra_ns = [ns for ns in ns_list if ns != pkg_id]

    for sub in ("mod/src", "mod/assets", "mod/data", "tests/logic/src", "tools", ".work"):
        (port_dir / sub).mkdir(parents=True, exist_ok=True)

    # Save dossier
    (port_dir / "dossier.json").write_text(json.dumps(dossier, indent=2) + "\n", encoding="utf-8")
    (port_dir / "DOSSIER.md").write_text(render_markdown(dossier), encoding="utf-8")

    # Copy signed Horizon SDK (must be a real directory, not a symlink, for cargo-horizon-mod check).
    # Use hardlinks when on the same filesystem so it takes ~0 extra disk space.
    sdk_link = mod_dir / ".horizon" / "sdk"
    sdk_link.parent.mkdir(parents=True, exist_ok=True)
    if sdk_link.is_symlink():
        sdk_link.unlink()
    elif sdk_link.exists():
        shutil.rmtree(sdk_link)
    import subprocess as _sp
    rc = _sp.run(["cp", "-al", str(SDK_SOURCE), str(sdk_link)], capture_output=True).returncode
    if rc != 0:
        shutil.copytree(SDK_SOURCE, sdk_link)

    # horizon-mod.toml
    desc = f"Unofficial Horizon port of {display_name} ({license_name}). Clean-room Rust rewrite matching ATM10 Aeronautics behavior."
    manifest_lines = [
        f'id = "{pkg_id}"',
        f'name = "{safe_toml_str(display_name)}"',
        'version = "0.1.0-alpha.1"',
        f'description = "{safe_toml_str(desc)}"',
        f'authors = ["{safe_toml_str(authors)}", "Dawnforger (Horizon port)"]',
        'api = "0.2"',
        'side = "both"',
        'capabilities = ["registries"]',
    ]
    if extra_ns:
        ns_toml = ", ".join(f'"{ns}"' for ns in extra_ns)
        manifest_lines.append(f"namespaces = [{ns_toml}]")
    if mode == "native":
        manifest_lines.extend([
            "",
            "[native]",
            f'game = "{HORIZON_GAME}"',
            f'horizon = "{HORIZON_REV}"',
            f'mixins = "{HORIZON_MIXINS}"',
        ])
    (mod_dir / "horizon-mod.toml").write_text("\n".join(manifest_lines) + "\n", encoding="utf-8")

    # mod/Cargo.toml (native mode only)
    if mode == "native":
        (mod_dir / "Cargo.toml").write_text(
            f"""[package]
name = "{pkg_id}"
version = "0.1.0-alpha.1"
license = "MIT"
edition = "2024"
publish = false

[lib]
path = "src/lib.rs"

[dependencies]
horizon-mod-api = {{ path = ".horizon/sdk/api/crates/horizon-mod-api" }}

[dev-dependencies]
horizon-mod-api = {{ path = ".horizon/sdk/api/crates/horizon-mod-api", features = ["testing"] }}
""",
            encoding="utf-8",
        )
        (mod_dir / "src" / "rules.rs").write_text(
            f"""//! Pure domain rules for {display_name} (zero Horizon types; unit-tested in tests/logic).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "{mod_id_upstream.lower()}";

/// Placeholder rule check to be replaced with ported mod logic.
pub fn is_valid_id(id: &str) -> bool {{
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}}
""",
            encoding="utf-8",
        )
        (mod_dir / "src" / "game.rs").write_text(
            """//! Thin helpers bridging rules and Horizon host traits.
use mod_api::*;

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Set a block state by id at `pos`.
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else { return false };
    level.set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS).unwrap_or(false)
}
""",
            encoding="utf-8",
        )
        struct_name = "".join(part.capitalize() for part in pkg_id.split("_") if part) or "PortMod"
        if struct_name[0].isdigit():
            struct_name = f"Mod{struct_name}"
        (mod_dir / "src" / "lib.rs").write_text(
            f"""//! Horizon port of {display_name} (`{mod_id_upstream}`).
//!
//! Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.

pub mod rules;
mod game;

use mod_api::*;

#[derive(Default)]
pub struct {struct_name};

#[mod_api::horizon_mod]
impl Hooks for {struct_name} {{
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {{}}
}}

#[cfg(test)]
mod tests {{
    use super::*;
    use mod_api::testing::{{self, FakeHost}};

    #[test]
    fn registers_cleanly_on_fake_host() {{
        let entries = vec![ModEntry::new("{pkg_id}", Box::new({struct_name}::default()))];
        testing::with_mods(entries.into(), || {{
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("{mod_id_upstream.lower()}"));
        }});
    }}
}}
""",
            encoding="utf-8",
        )

    # tests/logic standalone pure-Rust test crate
    (port_dir / "tests" / "logic" / "Cargo.toml").write_text(
        f"""[package]
name = "{pkg_id}-logic-tests"
version = "0.1.0"
edition = "2024"
publish = false

[lib]
path = "src/lib.rs"
""",
        encoding="utf-8",
    )
    if mode == "native":
        logic_lib = """#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;

    #[test]
    fn smoke_mod_id_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
    }
}
"""
    else:
        logic_lib = f"""#[cfg(test)]
mod tests {{
    #[test]
    fn content_pack_has_valid_id() {{
        let id = "{pkg_id}";
        assert!(!id.is_empty());
    }}
}}
"""
    (port_dir / "tests" / "logic" / "src" / "lib.rs").write_text(logic_lib, encoding="utf-8")

    # tools/build_content.py
    ns_repr = repr(ns_list)
    (port_dir / "tools" / "build_content.py").write_text(
        f"""#!/usr/bin/env python3
\"\"\"Generate mod/assets and mod/data for {display_name} from its ATM10A jar.

Asset policy: {policy}
\"\"\"
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path({str(jar_path)!r})
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = {ns_repr}
ASSET_POLICY = {policy!r}


def main():
    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
        cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        print(f"[PERMISSIVE] data={{counts}} assets={{assets}}")
    else:
        # ARR: never copy assets/data into mod/. Wire jar via [[jar]] external layer if needed.
        print(f"[ARR] Skipping asset extraction for {{JAR_PATH.name}}. Use cc.stage_use_jar() if external layer needed.")


if __name__ == "__main__":
    main()
""",
        encoding="utf-8",
    )
    make_exec(port_dir / "tools" / "build_content.py")

    # check.sh (fast, offline, sccache-accelerated, isolated CARGO_TARGET_DIR)
    check_sh = port_dir / "check.sh"
    if mode == "native":
        check_body = f"""#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
export PATH="/home/dawn/.local/share/horizon-launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH"
export CARGO_HOME="/home/dawn/Documents/Claude/occultism-port/.work/cargo-home"
export CARGO_TARGET_DIR="$HERE/.work/target"
export RUSTC_WRAPPER="/usr/bin/sccache"
export CARGO_BUILD_JOBS="${{CARGO_BUILD_JOBS:-4}}"
export CARGO_NET_OFFLINE="${{CARGO_NET_OFFLINE:-true}}"
CHM="/home/dawn/Documents/Claude/occultism-port/.work/horizon-tool-target/release/cargo-horizon-mod"
DIST="/home/dawn/Documents/Claude/atm10a-horizon-ports/dist"
mkdir -p "$DIST" "$HERE/.work"

echo "== 1/4 logic tests =="
(cd "$HERE/tests/logic" && cargo test --offline 2>&1) || (cd "$HERE/tests/logic" && CARGO_NET_OFFLINE=false cargo test)

echo "== 2/4 FakeHost SDK tests =="
(cd "$HERE/mod" && cargo test --offline 2>&1) || (cd "$HERE/mod" && CARGO_NET_OFFLINE=false cargo test)

echo "== 3/4 content build =="
python3 "$HERE/tools/build_content.py"

echo "== 4/4 pack & check .hmod =="
(cd "$HERE/mod" && "$CHM" horizon-mod build)
HMOD="$(ls "$HERE/mod/target/horizon-mod/"*.hmod | head -n 1)"
"$CHM" horizon-mod check "$HMOD"
cp "$HMOD" "$DIST/{pkg_id}.hmod"
echo "OK: $DIST/{pkg_id}.hmod"
"""
    else:
        check_body = f"""#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
export PATH="/home/dawn/.local/share/horizon-launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH"
export CARGO_HOME="/home/dawn/Documents/Claude/occultism-port/.work/cargo-home"
export CARGO_TARGET_DIR="$HERE/.work/target"
export RUSTC_WRAPPER="/usr/bin/sccache"
CHM="/home/dawn/Documents/Claude/occultism-port/.work/horizon-tool-target/release/cargo-horizon-mod"
DIST="/home/dawn/Documents/Claude/atm10a-horizon-ports/dist"
mkdir -p "$DIST" "$HERE/.work"

echo "== 1/3 logic tests =="
(cd "$HERE/tests/logic" && cargo test --offline 2>&1) || (cd "$HERE/tests/logic" && CARGO_NET_OFFLINE=false cargo test)

echo "== 2/3 content build =="
python3 "$HERE/tools/build_content.py"

echo "== 3/3 pack & check .hmod =="
(cd "$HERE/mod" && "$CHM" horizon-mod build)
HMOD="$(ls "$HERE/mod/target/horizon-mod/"*.hmod | head -n 1)"
"$CHM" horizon-mod check "$HMOD"
cp "$HMOD" "$DIST/{pkg_id}.hmod"
echo "OK: $DIST/{pkg_id}.hmod"
"""
    check_sh.write_text(check_body, encoding="utf-8")
    make_exec(check_sh)

    # tests/headless_spec.json
    (port_dir / "tests" / "headless_spec.json").write_text(
        json.dumps(
            {
                "mod_id": pkg_id,
                "namespaces": ns_list,
                "steps": [
                    {"action": "command", "cmd": f"say headless_probe_{pkg_id}"},
                    {"action": "assert_message", "contains": f"headless_probe_{pkg_id}"},
                ],
                "forbidden_log_patterns": [
                    f"failed to load mod.*{pkg_id}",
                    f"panicked at.*{pkg_id}",
                ],
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )

    # README, TESTING, NOTICE, STATUS
    credit_url = url or "https://github.com/"
    (port_dir / "README.md").write_text(
        f"""# {display_name} (Horizon Port)

An unofficial, alpha port to [Horizon](https://playhorizon.dev) of **{display_name}** (`{mod_id_upstream}`)
by {authors} ({credit_url}).

- **Mode:** `{mode}`
- **License:** {license_name} (`{policy}`)
- **Horizon Pin:** `nightly-2026-12-25-0342a42` (`{HORIZON_REV[:7]}`, MC `{HORIZON_GAME}`)
""",
        encoding="utf-8",
    )
    (port_dir / "NOTICE").write_text(
        f"""{display_name} Horizon Port
Original mod: {display_name} ({mod_id_upstream})
Authors: {authors}
License: {license_name}
URL: {credit_url}
Asset policy: {policy}
""",
        encoding="utf-8",
    )
    (port_dir / "TESTING.md").write_text(
        f"""# Testing — {display_name}

| # | Check | Type | Result |
|---|---|---|---|
| 1 | Pure-Rust rules tests (`tests/logic`) | Unit | pending |
| 2 | Horizon SDK `FakeHost` tests (`mod/`) | Integration | pending |
| 3 | `cargo-horizon-mod build` + `check` | Package | pending |
| 4 | Headless `horizon-client --headless --control` smoke | Live | pending |
""",
        encoding="utf-8",
    )
    (port_dir / "STATUS.json").write_text(
        json.dumps(
            {
                "port_id": port_id,
                "pkg_id": pkg_id,
                "mode": mode,
                "asset_policy": policy,
                "status": "scaffolded",
                "parity_pct": 0,
                "tests_summary": "-",
                "headless": "pending",
                "hmod_path": f"/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/{pkg_id}.hmod",
                "gaps": [],
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    print(f"Scaffolded {port_id} ({mode}, {policy}) -> {port_dir}")
    return port_dir


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("port_id")
    ap.add_argument("--jar", type=Path, required=True)
    ap.add_argument("--mode", choices=["content", "native"], default="native")
    ap.add_argument("--force", action="store_true")
    args = ap.parse_args()
    scaffold_mod(args.port_id, args.jar, args.mode, force=args.force)


if __name__ == "__main__":
    main()
