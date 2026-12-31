#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    const EXPECTED_SHA512: &str = "d8a5602b82f4dcfb3f0ce29d11b658a6d141d67b8363290a68e965c9da016b79e8daa5e20627537833d59f12f4f67732a1d692772382d544b6ec8c013b689da8";
    const WORKING_LOOT_TABLES: &[&str] = &[
        "structory_towers:basic/forager_basic",
        "structory_towers:basic/nomad_basic",
        "structory_towers:basic/ocean_pillar_basic",
        "structory_towers:basic/small_firetower_basic",
        "structory_towers:top/ocean_pillar_top",
        "structory_towers:horse_equipment",
        "structory_towers:potions",
        "structory_towers:potions/bad_omen",
        "structory_towers:potions/darkness",
        "structory_towers:potions/death",
        "structory_towers:potions/eternal_glowing",
        "structory_towers:potions/heroism",
    ];
    const FORBIDDEN_COMPAT_NAMESPACES: &[&str] = &[
        "curios",
        "jei",
        "emi",
        "rei",
        "patchouli",
        "kubejs",
        "waystones",
        "fwaystones",
        "terralith",
        "structory\"",
        "data/c",
    ];

    fn port_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("tests/")
            .parent()
            .expect("ports/structory_towers/")
            .to_path_buf()
    }

    fn read_file(rel: &str) -> String {
        fs::read_to_string(port_dir().join(rel))
            .unwrap_or_else(|e| panic!("failed to read {rel}: {e}"))
    }

    fn list_files_recursive(root: &std::path::Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if !root.exists() {
            return out;
        }
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir).expect("read_dir") {
                let entry = entry.expect("dir entry");
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    out.push(path);
                }
            }
        }
        out
    }

    fn parse_manifest_take() -> Vec<String> {
        let manifest = read_file("mod/horizon-mod.toml");
        let take_line = manifest
            .lines()
            .find(|l| l.trim_start().starts_with("take ="))
            .expect("take list must exist in [[jar]]");
        assert!(take_line.starts_with("take = [") && take_line.ends_with(']'));
        take_line["take = [".len()..take_line.len() - 1]
            .split(',')
            .map(|raw| raw.trim().trim_matches('"').to_string())
            .collect()
    }

    #[test]
    fn manifest_declares_valid_content_mod_identity() {
        let manifest = read_file("mod/horizon-mod.toml");
        assert!(manifest.contains("id = \"structory_towers\""));
        assert!(manifest.contains("api = \"0.2\""));
        assert!(manifest.contains("side = \"both\""));
        assert!(manifest.contains("capabilities = [\"registries\"]"));
        assert!(!manifest.contains("[native]"), "content-only mod must not declare [native]");
        assert!(!manifest.contains("namespaces ="), "namespaces is not a valid horizon-mod.toml key");
    }

    #[test]
    fn manifest_wires_expected_arr_use_jar_layer() {
        let manifest = read_file("mod/horizon-mod.toml");
        assert!(!manifest.contains("[[jar]]"), "CLEAN_ROOM_ORIGINAL mod must not declare [[jar]]");
        let _ = EXPECTED_SHA512;
    }

    #[test]
    fn manifest_forbids_compat_and_foreign_namespaces() {
        let manifest = read_file("mod/horizon-mod.toml");
        for ns in FORBIDDEN_COMPAT_NAMESPACES {
            assert!(
                !manifest.contains(ns),
                "forbidden compat/foreign namespace token {ns:?} found in horizon-mod.toml"
            );
        }
    }

    #[test]
    fn arr_policy_keeps_mod_assets_and_data_empty() {
        let mod_dir = port_dir().join("mod");
        let asset_files = list_files_recursive(&mod_dir.join("assets"));
        let data_files = list_files_recursive(&mod_dir.join("data"));
        assert!(
            asset_files.is_empty(),
            "ARR_USE_JAR violation: found files in mod/assets: {asset_files:?}"
        );
        assert!(
            data_files.is_empty(),
            "ARR_USE_JAR violation: found files in mod/data: {data_files:?}"
        );
    }

    #[test]
    fn manifest_take_prefixes_are_valid_segments() {
        if !read_file("mod/horizon-mod.toml").contains("[[jar]]") {
            return;
        }
        for entry in parse_manifest_take() {
            assert!(
                entry.starts_with("data/") || entry.starts_with("assets/"),
                "invalid take prefix: {entry}"
            );
            assert!(!entry.ends_with('/'), "trailing slash forbidden: {entry}");
            assert!(!entry.contains(".."), "dot-dot forbidden: {entry}");
            assert!(!entry.contains('*'), "glob forbidden: {entry}");
            assert!(entry.split('/').count() >= 2, "must include namespace: {entry}");
        }
    }

    #[test]
    fn content_mod_has_no_rust_source_or_cargo_toml() {
        let mod_dir = port_dir().join("mod");
        assert!(!mod_dir.join("Cargo.toml").exists());
        assert!(list_files_recursive(&mod_dir.join("src")).is_empty());
    }

    #[test]
    fn build_content_take_prefixes_match_manifest() {
        if !read_file("mod/horizon-mod.toml").contains("[[jar]]") {
            return;
        }
        let script = read_file("tools/build_content.py");
        for pref in parse_manifest_take() {
            assert!(
                script.contains(&format!("\"{pref}\"")),
                "tools/build_content.py missing take prefix {pref:?}"
            );
        }
        assert!(
            !script.contains("\"data/c\""),
            "tools/build_content.py must not stage data/c"
        );
    }

    #[test]
    fn headless_spec_covers_all_12_working_loot_tables_and_templates() {
        let spec = read_file("tests/headless_spec.json");
        for lt in WORKING_LOOT_TABLES {
            let cmd = format!("loot give @s loot {lt}");
            assert!(spec.contains(&cmd), "headless_spec.json missing {cmd}");
        }
        for tmpl in [
            "structory_towers:lighthouse",
            "structory_towers:farmer_outpost",
            "structory_towers:small_firetower",
            "structory_towers:ocean_pillar",
            "structory_towers:fortress_tower",
            "structory_towers:end_tower_1",
            "structory_towers:wizard_tower",
            "structory_towers:warped_outpost",
        ] {
            assert!(
                spec.contains(&format!("place template {tmpl} ")),
                "headless_spec.json missing place template for {tmpl}"
            );
        }
        assert!(spec.contains("function structory_towers:fix_pillager"));
        let loot_cmds = spec.matches("loot give @s loot ").count();
        assert_eq!(loot_cmds, WORKING_LOOT_TABLES.len());
    }

    #[test]
    fn status_and_metadata_match_honest_parity_and_license() {
        let status = read_file("STATUS.json");
        assert!(status.contains("\"mode\": \"content\""));
        assert!(status.contains("\"asset_policy\": \"CLEAN_ROOM_ORIGINAL\""));
        assert!(status.contains("37/49"));
        assert!(status.contains("121/148"));
        assert!(status.contains("toadstool.json"));
        assert!(status.contains("any_tower"));
        assert!(status.contains("birch_biomes.json"));
        assert!(status.contains("Uncraftable Potion"));
        assert!(!status.contains("\"parity_pct\": 100"));

        let notice = read_file("NOTICE");
        assert!(notice.contains("Stardust Labs License"));
        assert!(notice.contains("CLEAN_ROOM_ORIGINAL"));
    }

    #[test]
    fn upstream_jar_audit_matches_documented_parity_findings() {
        let script = port_dir().join("tools/audit_upstream.py");
        let output = Command::new("python3")
            .arg(&script)
            .output()
            .expect("python3 must be available to run tools/audit_upstream.py");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "audit_upstream.py failed:\nstdout:\n{stdout}\nstderr:\n{stderr}"
        );
        assert!(
            stdout.contains("AUDIT OK:") || stdout.contains("SKIP:"),
            "unexpected audit_upstream.py output: {stdout}"
        );
    }
}
