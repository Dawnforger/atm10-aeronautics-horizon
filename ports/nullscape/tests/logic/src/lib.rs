#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    const EXPECTED_SHA512: &str = "b35a9dfdc7180ca851aea378ee4687e18b3aae717c16870a7762afc67dc0c77598fb2c4a62cb12d6ed0eacf7c9166520e0a3e7dce20da09817065d27e62c8b44";

    fn port_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
    }

    fn count_files(dir: &Path) -> usize {
        if !dir.exists() {
            return 0;
        }
        let mut count = 0;
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    count += count_files(&p);
                } else {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn manifest_pins_exact_upstream_jar_and_capabilities() {
        let path = port_dir().join("mod/horizon-mod.toml");
        let text = fs::read_to_string(&path).expect("read mod/horizon-mod.toml");
        assert!(text.contains("id = \"nullscape\""));
        assert!(text.contains("api = \"0.2\""));
        assert!(text.contains("capabilities = [\"registries\"]"));
        assert!(text.contains("[[jar]]"));
        assert!(text.contains(&format!("sha512 = \"{EXPECTED_SHA512}\"")));
        assert!(text.contains("version = \"1.2.14\""));
    }

    #[test]
    fn arr_policy_keeps_mod_assets_and_data_empty() {
        let mod_dir = port_dir().join("mod");
        assert_eq!(
            count_files(&mod_dir.join("assets")),
            0,
            "ARR_USE_JAR must never copy upstream assets into mod/assets/"
        );
        assert_eq!(
            count_files(&mod_dir.join("data")),
            0,
            "ARR_USE_JAR must never copy upstream data into mod/data/"
        );
    }

    #[test]
    fn take_prefixes_exclude_incompatible_or_refused_entries() {
        let path = port_dir().join("mod/horizon-mod.toml");
        let text = fs::read_to_string(&path).expect("read mod/horizon-mod.toml");
        for required in [
            "\"data/nullscape/tags\"",
            "\"data/nullscape/structure\"",
            "\"data/minecraft/tags\"",
            "\"data/minecraft/loot_table\"",
            "\"data/minecraft/worldgen/structure_set\"",
        ] {
            assert!(text.contains(required), "missing safe take prefix {required}");
        }
        for forbidden in [
            "\"data/nullscape\"",
            "\"data/nullscape/worldgen/biome\"",
            "\"data/nullscape/worldgen/noise\"",
            "\"data/nullscape/worldgen/density_function\"",
            "\"data/minecraft/dimension\"",
            "\"data/minecraft/worldgen/noise_settings\"",
        ] {
            assert!(
                !text.contains(forbidden),
                "incompatible/refused prefix must stay excluded: {forbidden}"
            );
        }
    }

    #[test]
    fn content_only_mod_has_no_rust_src_dir() {
        assert!(
            !port_dir().join("mod/src").exists(),
            "content-only mod must not carry empty mod/src/"
        );
    }
}
