//! Turnkey double-click installer for ATM10 Aeronautics on Horizon 26.4.1.
//!
//! Double-clicking the binary walks non-technical testers through:
//! 1. Finding or downloading the instance zip (verifying SHA-256).
//! 2. Picking their Horizon instance folder (auto-detecting the default path).
//! 3. Extracting mods, configs, and the compat resource pack without clobbering `options.txt`.
//! 4. Scanning `[[jar]]` references inside the extracted `.hmod` files; if any jars are
//!    missing, auto-scanning CurseForge / PrismLauncher / ATLauncher / Modrinth App folders
//!    (or opening a native folder picker) and copying matching SHA-512 `.jar` files into
//!    `<instance>/jars/` (always real file copies, never symlinks).

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use sha2::{Digest, Sha256, Sha512};
use zip::ZipArchive;

const DEFAULT_ZIP_NAME: &str = "atm10a-tester-instance-v0.2.1.zip";
const DEFAULT_ZIP_URL: &str =
    "https://github.com/Dawnforger/atm10-aeronautics-horizon/releases/download/v0.2.1-alpha.1/atm10a-tester-instance-v0.2.1.zip";
const DEFAULT_ZIP_SHA256: &str = "6cf02688f811b638f80ebc9a871220fc0e67eb803aac38d4fbc94b89f10508f4";
const COMPAT_PACK_ENTRY: &str = "file/atm10a_26_4_1_registry_item_models.zip";
const HORIZON_TARGET_VERSION: &str = "nightly-2026-12-25-0342a42";
const INSTALLER_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Default)]
struct CliArgs {
    zip_path: Option<PathBuf>,
    zip_url: Option<String>,
    expected_sha256: Option<String>,
    instance_dir: Option<PathBuf>,
    mods_source: Option<PathBuf>,
    no_gui: bool,
    self_test: bool,
    version_check: bool,
}

fn parse_args() -> CliArgs {
    let mut out = CliArgs::default();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--zip" => out.zip_path = args.next().map(PathBuf::from),
            "--url" => out.zip_url = args.next(),
            "--sha256" => out.expected_sha256 = args.next(),
            "--instance" => out.instance_dir = args.next().map(PathBuf::from),
            "--mods-source" => out.mods_source = args.next().map(PathBuf::from),
            "--no-gui" => out.no_gui = true,
            "--self-test" => out.self_test = true,
            "--version-check" | "--version" | "-V" => out.version_check = true,
            other => eprintln!("[WARN] Ignoring unrecognized argument: {other}"),
        }
    }
    out
}

fn default_instance_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = env::var_os("APPDATA") {
            return PathBuf::from(appdata)
                .join("horizon")
                .join("instances")
                .join("atm10a-live");
        }
        if let Some(profile) = env::var_os("USERPROFILE") {
            return PathBuf::from(profile)
                .join("AppData")
                .join("Roaming")
                .join("horizon")
                .join("instances")
                .join("atm10a-live");
        }
        return PathBuf::from("horizon/instances/atm10a-live");
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("horizon")
                .join("instances")
                .join("atm10a-live");
        }
        return PathBuf::from("horizon/instances/atm10a-live");
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Some(xdg) = env::var_os("XDG_DATA_HOME") {
            return PathBuf::from(xdg)
                .join("horizon")
                .join("instances")
                .join("atm10a-live");
        }
        if let Some(home) = env::var_os("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("horizon")
                .join("instances")
                .join("atm10a-live");
        }
        PathBuf::from("horizon/instances/atm10a-live")
    }
}

fn guess_atm10a_mods_dirs() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    #[cfg(target_os = "windows")]
    {
        if let Some(profile) = env::var_os("USERPROFILE") {
            let p = PathBuf::from(profile);
            roots.push(p.join("curseforge").join("minecraft").join("Instances"));
            roots.push(
                p.join("Documents")
                    .join("curseforge")
                    .join("minecraft")
                    .join("Instances"),
            );
        }
        if let Some(appdata) = env::var_os("APPDATA") {
            let a = PathBuf::from(appdata);
            roots.push(a.join("PrismLauncher").join("instances"));
            roots.push(a.join("ATLauncher").join("instances"));
            roots.push(a.join("ModrinthApp").join("profiles"));
            roots.push(a.join("com.modrinth.theseus").join("profiles"));
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(home) = env::var_os("HOME") {
            let h = PathBuf::from(home);
            roots.push(h.join("curseforge/minecraft/Instances"));
            roots.push(h.join("Documents/curseforge/minecraft/Instances"));
            roots.push(h.join(".local/share/PrismLauncher/instances"));
            roots.push(h.join(".local/share/ATLauncher/instances"));
            roots.push(h.join(".var/app/org.prismlauncher.PrismLauncher/data/PrismLauncher/instances"));
            roots.push(h.join(".local/share/ModrinthApp/profiles"));
            roots.push(h.join("Library/Application Support/PrismLauncher/instances"));
        }
    }

    let mut found = Vec::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let child = entry.path();
            if !child.is_dir() {
                continue;
            }
            let name = child
                .file_name()
                .map(|s| s.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if name.contains("atm10") || name.contains("aeronautics") || name.contains("all the mods") {
                for rel in ["mods", "minecraft/mods", ".minecraft/mods"] {
                    let cand = child.join(rel);
                    if cand.is_dir() {
                        found.push(cand);
                    }
                }
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

fn sha512_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha512::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn is_safe_relative(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

fn merge_options_txt(existing: &str, pack_entry: &str) -> String {
    let needle = format!("\"{pack_entry}\"");
    let mut found = false;
    let mut lines = Vec::new();
    for line in existing.lines() {
        if let Some(rest) = line.strip_prefix("resourcePacks:[") {
            found = true;
            if rest.contains(&needle) {
                lines.push(line.to_string());
            } else if let Some(inner) = rest.strip_suffix(']') {
                let trimmed = inner.trim();
                if trimmed.is_empty() {
                    lines.push(format!("resourcePacks:[{needle}]"));
                } else {
                    lines.push(format!("resourcePacks:[{trimmed},{needle}]"));
                }
            } else {
                lines.push(line.to_string());
            }
        } else {
            lines.push(line.to_string());
        }
    }
    if !found {
        lines.push(format!("resourcePacks:[{needle}]"));
    }
    lines.join("\n") + "\n"
}

fn extract_instance_zip(zip_path: &Path, instance_dir: &Path) -> io::Result<(usize, usize)> {
    fs::create_dir_all(instance_dir)?;
    let file = File::open(zip_path)?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("Bad zip: {e}")))?;

    let mut extracted = 0usize;
    let mut hmods = 0usize;

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("Zip entry {i}: {e}")))?;
        if entry.is_dir() {
            continue;
        }
        let Some(rel) = entry.enclosed_name().map(PathBuf::from) else {
            continue;
        };
        if !is_safe_relative(&rel) {
            continue;
        }

        // Preserve existing user settings inside options.txt by merging only our compat pack entry.
        if rel == Path::new("options.txt") {
            let dest = instance_dir.join("options.txt");
            let mut zip_opts = String::new();
            entry.read_to_string(&mut zip_opts)?;
            if dest.is_file() {
                let existing = fs::read_to_string(&dest).unwrap_or_default();
                let merged = merge_options_txt(&existing, COMPAT_PACK_ENTRY);
                fs::write(&dest, merged)?;
            } else {
                let merged = merge_options_txt(&zip_opts, COMPAT_PACK_ENTRY);
                fs::write(&dest, merged)?;
            }
            extracted += 1;
            continue;
        }

        let dest = instance_dir.join(&rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out = File::create(&dest)?;
        io::copy(&mut entry, &mut out)?;
        if rel.extension().and_then(|e| e.to_str()) == Some("hmod") {
            hmods += 1;
        }
        extracted += 1;
    }

    Ok((extracted, hmods))
}

/// Extract `(sha512, label)` pairs from `[[jar]]` sections in a `horizon-mod.toml` string.
fn parse_jar_refs_from_toml(toml_text: &str, hmod_stem: &str) -> Vec<(String, String)> {
    let mut results = Vec::new();
    let mut in_jar = false;
    let mut cur_sha: Option<String> = None;
    let mut cur_id: Option<String> = None;

    let flush = |sha: &mut Option<String>, id: &mut Option<String>, out: &mut Vec<(String, String)>| {
        if let Some(s) = sha.take() {
            let label = format!("{hmod_stem} ({})", id.take().unwrap_or_else(|| "?".into()));
            out.push((s.to_lowercase(), label));
        } else {
            id.take();
        }
    };

    for raw_line in toml_text.lines() {
        let line = raw_line.trim();
        if line == "[[jar]]" {
            if in_jar {
                flush(&mut cur_sha, &mut cur_id, &mut results);
            }
            in_jar = true;
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if in_jar {
                flush(&mut cur_sha, &mut cur_id, &mut results);
                in_jar = false;
            }
            continue;
        }
        if !in_jar {
            continue;
        }
        if let Some(val) = parse_toml_string_field(line, "sha512")
            && val.len() == 128
            && val.bytes().all(|b| b.is_ascii_hexdigit())
        {
            cur_sha = Some(val);
        } else if let Some(val) = parse_toml_string_field(line, "id") {
            cur_id = Some(val);
        }
    }
    if in_jar {
        flush(&mut cur_sha, &mut cur_id, &mut results);
    }
    results
}

fn parse_toml_string_field(line: &str, key: &str) -> Option<String> {
    let (lhs, rhs) = line.split_once('=')?;
    if lhs.trim() != key {
        return None;
    }
    let val = rhs.trim();
    let inner = val.strip_prefix('"')?.strip_suffix('"')?;
    Some(inner.to_string())
}

fn collect_needed_jars(instance_dir: &Path) -> BTreeMap<String, String> {
    let mut needed = BTreeMap::new();
    for sub in ["horizon-native-mods", "horizon-mods"] {
        let dir = instance_dir.join(sub);
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("hmod") {
                continue;
            }
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let Ok(file) = File::open(&path) else {
                continue;
            };
            let Ok(mut z) = ZipArchive::new(file) else {
                continue;
            };
            let mut toml_text = None;
            for name in ["horizon-mod.toml", "horizon.mod.toml"] {
                if let Ok(mut mf) = z.by_name(name) {
                    let mut s = String::new();
                    if mf.read_to_string(&mut s).is_ok() {
                        toml_text = Some(s);
                        break;
                    }
                }
            }
            if let Some(txt) = toml_text {
                for (sha, label) in parse_jar_refs_from_toml(&txt, &stem) {
                    needed.entry(sha).or_insert(label);
                }
            }
        }
    }
    needed
}

fn walk_jars(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            walk_jars(&p, out);
        } else if p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("jar"))
        {
            out.push(p);
        }
    }
}

fn stage_jars_from_dirs(
    sources: &[PathBuf],
    needed: &BTreeMap<String, String>,
    jars_out: &Path,
) -> io::Result<(usize, usize, usize)> {
    fs::create_dir_all(jars_out)?;
    let mut already = 0usize;
    let mut missing: BTreeSet<String> = BTreeSet::new();
    for sha in needed.keys() {
        let dest = jars_out.join(format!("{sha}.jar"));
        if dest.is_file() && !fs::symlink_metadata(&dest).is_ok_and(|m| m.file_type().is_symlink()) {
            already += 1;
        } else {
            missing.insert(sha.clone());
        }
    }

    let mut copied = 0usize;
    for src in sources {
        if missing.is_empty() {
            break;
        }
        let mut jars = Vec::new();
        walk_jars(src, &mut jars);
        for jar in jars {
            if missing.is_empty() {
                break;
            }
            let Ok(digest) = sha512_file(&jar) else {
                continue;
            };
            if missing.contains(&digest) {
                let dest = jars_out.join(format!("{digest}.jar"));
                if fs::symlink_metadata(&dest).is_ok_and(|m| m.file_type().is_symlink()) {
                    let _ = fs::remove_file(&dest);
                }
                fs::copy(&jar, &dest)?;
                missing.remove(&digest);
                copied += 1;
            }
        }
    }

    Ok((already, copied, missing.len()))
}

fn download_zip(url: &str, dest: &Path, expected_sha256: Option<&str>) -> io::Result<()> {
    println!("Downloading {url} ...");
    let resp = ureq::get(url)
        .set("User-Agent", &format!("atm10a-horizon-installer/{INSTALLER_VERSION}"))
        .call()
        .map_err(|e| io::Error::other(format!("Download failed: {e}")))?;
    let total = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok());

    let mut reader = resp.into_reader();
    let mut out = File::create(dest)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut downloaded = 0u64;
    let mut last_pct = 999u64;

    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        hasher.update(&buf[..n]);
        downloaded += n as u64;
        if let Some(t) = total {
            let pct = (downloaded.saturating_mul(100)) / t.max(1);
            if pct != last_pct && (pct % 10 == 0 || pct == 100) {
                println!(
                    "  {pct}% ({:.1} / {:.1} MiB)",
                    downloaded as f64 / 1_048_576.0,
                    t as f64 / 1_048_576.0
                );
                last_pct = pct;
            }
        }
    }
    out.flush()?;

    let got = hex::encode(hasher.finalize());
    if let Some(exp) = expected_sha256
        && !exp.is_empty()
        && !got.eq_ignore_ascii_case(exp)
    {
        let _ = fs::remove_file(dest);
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("SHA-256 mismatch! expected {exp}, got {got}"),
        ));
    }
    println!("Download verified (SHA-256: {got}).");
    Ok(())
}

fn show_info(title: &str, desc: &str, no_gui: bool) {
    println!("\n=== {title} ===\n{desc}\n");
    if !no_gui {
        let _ = MessageDialog::new()
            .set_level(MessageLevel::Info)
            .set_title(title)
            .set_description(desc)
            .set_buttons(MessageButtons::Ok)
            .show();
    }
}

fn show_error(title: &str, desc: &str, no_gui: bool) {
    eprintln!("\n[ERROR] {title}: {desc}\n");
    if !no_gui {
        let _ = MessageDialog::new()
            .set_level(MessageLevel::Error)
            .set_title(title)
            .set_description(desc)
            .set_buttons(MessageButtons::Ok)
            .show();
    }
}

fn run_self_test() -> io::Result<()> {
    let dir = env::temp_dir().join(format!("atm10a_inst_selftest_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;

    let dummy_zip = dir.join("test.zip");
    {
        let f = File::create(&dummy_zip)?;
        let mut zw = zip::ZipWriter::new(f);
        let opts = zip::write::SimpleFileOptions::default();
        zw.start_file("options.txt", opts).unwrap();
        zw.write_all(b"resourcePacks:[\"file/atm10a_26_4_1_registry_item_models.zip\"]\n")?;
        zw.start_file("horizon-mods.txt", opts).unwrap();
        zw.write_all(b"mod.test:true\n")?;
        zw.finish().unwrap();
    }

    let target = dir.join("instance");
    fs::create_dir_all(&target)?;
    fs::write(target.join("options.txt"), "fov:0.5\nresourcePacks:[\"vanilla\"]\n")?;

    let (files, _hmods) = extract_instance_zip(&dummy_zip, &target)?;
    assert_eq!(files, 2);
    let opts_after = fs::read_to_string(target.join("options.txt"))?;
    assert!(opts_after.contains("fov:0.5"), "existing option lost");
    assert!(opts_after.contains(COMPAT_PACK_ENTRY), "compat pack missing");

    let _ = fs::remove_dir_all(&dir);
    println!("SELF_TEST OK (atm10a-horizon-installer v{INSTALLER_VERSION})");
    Ok(())
}

fn run() -> io::Result<()> {
    let args = parse_args();
    if args.version_check {
        println!("atm10a-horizon-installer {INSTALLER_VERSION}");
        return Ok(());
    }
    if args.self_test {
        return run_self_test();
    }

    println!("ATM10 Aeronautics for Horizon Installer v{INSTALLER_VERSION}");
    println!("Target Horizon version: {HORIZON_TARGET_VERSION}");

    // 1. Choose Horizon instance folder.
    let instance_dir = if let Some(p) = args.instance_dir {
        p
    } else {
        let def = default_instance_dir();
        if args.no_gui {
            def
        } else {
            let prompt = format!(
                "Install ATM10 Aeronautics into this Horizon instance folder?\n\n{}\n\nClick Yes to use it, or No to pick a different folder.",
                def.display()
            );
            let res = MessageDialog::new()
                .set_level(MessageLevel::Info)
                .set_title("ATM10A Horizon Installer")
                .set_description(&prompt)
                .set_buttons(MessageButtons::YesNo)
                .show();
            match res {
                MessageDialogResult::Yes => def,
                MessageDialogResult::No => {
                    let Some(picked) = FileDialog::new()
                        .set_title("Select your Horizon instance folder")
                        .pick_folder()
                    else {
                        println!("Cancelled by user.");
                        return Ok(());
                    };
                    picked
                }
                _ => return Ok(()),
            }
        }
    };

    // 2. Locate or download instance zip.
    let mut temp_zip: Option<PathBuf> = None;
    let zip_path = if let Some(p) = args.zip_path {
        p
    } else {
        let exe_sibling = env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|d| d.join(DEFAULT_ZIP_NAME)));
        if let Some(sib) = exe_sibling.filter(|p| p.is_file()) {
            println!("Found local zip next to installer: {}", sib.display());
            sib
        } else {
            let url = args.zip_url.as_deref().unwrap_or(DEFAULT_ZIP_URL);
            let expected = args.expected_sha256.as_deref().or(Some(DEFAULT_ZIP_SHA256));
            let dst = env::temp_dir().join(DEFAULT_ZIP_NAME);
            download_zip(url, &dst, expected)?;
            temp_zip = Some(dst.clone());
            dst
        }
    };

    // 3. Extract instance zip cleanly.
    println!("Extracting {} -> {} ...", zip_path.display(), instance_dir.display());
    let (extracted, hmods) = extract_instance_zip(&zip_path, &instance_dir)?;
    println!("Extracted {extracted} files ({hmods} .hmod packages).");
    if let Some(tmp) = temp_zip {
        let _ = fs::remove_file(tmp);
    }

    // 4. Stage any required upstream [[jar]] files (skipped cleanly when none exist!).
    let needed = collect_needed_jars(&instance_dir);
    let jar_summary = if needed.is_empty() {
        "All mods are 100% standalone — 0 upstream jars required!".to_string()
    } else {
        let mut sources = Vec::new();
        if let Some(s) = args.mods_source {
            sources.push(s);
        } else {
            sources.extend(guess_atm10a_mods_dirs());
        }
        let jars_out = instance_dir.join("jars");
        let (mut already, mut copied, mut remaining) = stage_jars_from_dirs(&sources, &needed, &jars_out)?;

        if remaining > 0 && !args.no_gui {
            let msg = format!(
                "Staged {}/{} required upstream jars automatically.\n\nIf you have ATM10 Aeronautics installed in CurseForge / Prism / ATLauncher, click Yes to select its 'mods' folder and copy the remaining jars.\n\nClick No to skip (Horizon Launcher 0.2.168+ will auto-download any Modrinth jars when you click Play).",
                already + copied,
                needed.len()
            );
            let choice = MessageDialog::new()
                .set_level(MessageLevel::Info)
                .set_title("Stage ATM10A Mod Jars")
                .set_description(&msg)
                .set_buttons(MessageButtons::YesNo)
                .show();
            if choice == MessageDialogResult::Yes
                && let Some(picked) = FileDialog::new()
                    .set_title("Select your ATM10 Aeronautics 'mods' folder")
                    .pick_folder()
            {
                let (_a2, c2, rem2) = stage_jars_from_dirs(&[picked], &needed, &jars_out)?;
                copied += c2;
                remaining = rem2;
                already = needed.len().saturating_sub(copied + remaining);
            }
        }

        format!(
            "Upstream jars staged: {} / {} ({} newly copied, {} already present).\nRemaining ({} jars): Horizon Launcher 0.2.168+ auto-downloads Modrinth-hosted jars when you click Play.",
            already + copied,
            needed.len(),
            copied,
            already,
            remaining
        )
    };

    let done_msg = format!(
        "Installation complete!\n\nFolder: {}\nMods installed: {hmods} .hmod packages\n{jar_summary}\n\nNext steps:\n1. Open Horizon Launcher (0.2.168+).\n2. Select version {HORIZON_TARGET_VERSION} for this instance.\n3. Click Play -> approve Download jars (if prompted) and Trust native code.\n\nFirst native build takes ~2-3 minutes; later launches take ~20-30 s.",
        instance_dir.display()
    );
    show_info("ATM10A Install Complete", &done_msg, args.no_gui);
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        let no_gui = env::args().any(|a| a == "--no-gui");
        show_error("ATM10A Installer Error", &err.to_string(), no_gui);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_options_preserving_existing_settings() {
        let before = "fov:0.75\nresourcePacks:[\"vanilla\"]\ngamma:1.0\n";
        let after = merge_options_txt(before, COMPAT_PACK_ENTRY);
        assert!(after.contains("fov:0.75"));
        assert!(after.contains("gamma:1.0"));
        assert!(after.contains(&format!("resourcePacks:[\"vanilla\",\"{COMPAT_PACK_ENTRY}\"]")));
        let twice = merge_options_txt(&after, COMPAT_PACK_ENTRY);
        assert_eq!(after, twice);
    }

    #[test]
    fn adds_resource_packs_line_when_absent() {
        let after = merge_options_txt("fov:0.5\n", COMPAT_PACK_ENTRY);
        assert!(after.contains(&format!("resourcePacks:[\"{COMPAT_PACK_ENTRY}\"]")));
    }

    #[test]
    fn parses_jar_refs_from_horizon_mod_toml() {
        let sha_a = "a".repeat(128);
        let sha_b = "b".repeat(128);
        let toml = format!(
            "id = \"demo\"\n\n[[jar]]\nid = \"mod_a\"\nsha512 = \"{sha_a}\"\ntake = [\"assets/mod_a\"]\n\n[[jar]]\nid = \"mod_b\"\nsha512 = \"{sha_b}\"\n\n[native]\ngame = \"26.4.1\"\n"
        );
        let refs = parse_jar_refs_from_toml(&toml, "demo");
        assert_eq!(refs.len(), 2);
        assert_eq!(refs[0], (sha_a, "demo (mod_a)".into()));
        assert_eq!(refs[1], (sha_b, "demo (mod_b)".into()));
    }
}
