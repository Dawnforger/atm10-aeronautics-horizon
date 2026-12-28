#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    fn port_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("tests/")
            .parent()
            .expect("ports/structory_towers/")
            .to_path_buf()
    }

    fn read_manifest() -> String {
        fs::read_to_string(port_dir().join("mod/horizon-mod.toml"))
            .expect("mod/horizon-mod.toml must exist")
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

    #[test]
    fn manifest_declares_valid_content_mod_identity() {
        let manifest = read_manifest();
        assert!(manifest.contains("id = \"structory_towers\""));
        assert!(manifest.contains("api = \"0.2\""));
        assert!(manifest.contains("side = \"both\""));
        assert!(manifest.contains("capabilities = [\"registries\"]"));
        assert!(!manifest.contains("[native]"), "content-only mod must not declare [native]");
        assert!(!manifest.contains("namespaces ="), "namespaces is not a valid horizon-mod.toml key");
    }

    #[test]
    fn manifest_wires_expected_arr_use_jar_layer() {
        let manifest = read_manifest();
        assert!(manifest.contains("[[jar]]"), "ARR_USE_JAR mod must declare [[jar]]");
        assert!(manifest.contains("version = \"1.0.16\""));
        assert!(manifest.contains(
            "sha512 = \"d8a5602b82f4dcfb3f0ce29d11b658a6d141d67b8363290a68e965c9da016b79e8daa5e20627537833d59f12f4f67732a1d692772382d544b6ec8c013b689da8\""
        ));
        assert!(manifest.contains("\"data/structory_towers\""));
        assert!(manifest.contains("\"data/minecraft\""));
        assert!(!manifest.contains("\"data/c\""), "data/c/worldgen/structure_icons.json is not read by Horizon");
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
        let manifest = read_manifest();
        let take_line = manifest
            .lines()
            .find(|l| l.trim_start().starts_with("take ="))
            .expect("take list must exist in [[jar]]");
        assert!(take_line.starts_with("take = [") && take_line.ends_with(']'));
        for raw in take_line["take = [".len()..take_line.len() - 1].split(',') {
            let entry = raw.trim().trim_matches('"');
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
}
