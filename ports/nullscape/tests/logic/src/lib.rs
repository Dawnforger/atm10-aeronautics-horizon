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

    fn read_manifest() -> String {
        fs::read_to_string(port_dir().join("mod/horizon-mod.toml"))
            .expect("read mod/horizon-mod.toml")
    }

    #[test]
    fn manifest_pins_exact_upstream_jar_and_capabilities() {
        let text = read_manifest();
        assert!(text.contains("id = \"nullscape\""));
        assert!(text.contains("api = \"0.2\""));
        assert!(text.contains("capabilities = [\"registries\"]"));
        assert!(text.contains("[[jar]]"));
        assert!(text.contains(&format!("sha512 = \"{EXPECTED_SHA512}\"")));
        assert!(text.contains("version = \"1.2.14\""));
    }

    #[test]
    fn manifest_declares_no_foreign_or_compat_namespaces() {
        let text = read_manifest().to_lowercase();
        for forbidden in [
            "curios",
            "jei",
            "emi",
            "rei",
            "patchouli",
            "kubejs",
            "terrablender",
            "lithostitched",
        ] {
            assert!(
                !text.contains(&format!("\"{forbidden}\"")),
                "manifest must not declare compat/foreign namespace {forbidden}"
            );
        }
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
            "ARR_USE_JAR must never copy or redistribute upstream data into mod/data/"
        );
    }

    #[test]
    fn take_prefixes_include_all_safe_active_entries() {
        let text = read_manifest();
        for required in [
            "\"data/nullscape/tags\"",
            "\"data/nullscape/structure\"",
            "\"data/nullscape/worldgen/structure\"",
            "\"data/nullscape/worldgen/structure_set\"",
            "\"data/nullscape/worldgen/template_pool\"",
            "\"data/nullscape/worldgen/processor_list\"",
            "\"data/nullscape/function\"",
            "\"data/minecraft/tags\"",
            "\"data/minecraft/worldgen/structure_set\"",
            "\"data/c/tags\"",
            "\"data/forge/tags\"",
        ] {
            assert!(text.contains(required), "missing safe take prefix {required}");
        }
    }

    #[test]
    fn take_prefixes_exclude_incompatible_refused_or_regressive_entries() {
        let text = read_manifest();
        for forbidden in [
            "\"data/nullscape\"",
            "\"data/nullscape/worldgen/biome\"",
            "\"data/nullscape/worldgen/noise\"",
            "\"data/nullscape/worldgen/density_function\"",
            "\"data/nullscape/worldgen/configured_feature\"",
            "\"data/nullscape/worldgen/configured_carver\"",
            "\"data/nullscape/worldgen/configured_surface_builder\"",
            "\"data/nullscape/worldgen/placed_feature\"",
            "\"data/nullscape/advancement\"",
            "\"data/minecraft/dimension\"",
            "\"data/minecraft/dimension_type\"",
            "\"data/minecraft/worldgen/biome\"",
            "\"data/minecraft/worldgen/noise_settings\"",
            "\"data/minecraft/worldgen/density_function\"",
            // Nullscape's 1.21 amethyst_block.json drops 2 blocks in Overworld on 26.4.1.
            "\"data/minecraft/loot_table\"",
            "\"data/c/worldgen\"",
        ] {
            assert!(
                !text.contains(forbidden),
                "incompatible/refused/regressive prefix must stay excluded: {forbidden}"
            );
        }
    }

    #[test]
    fn end_cities_override_math_matches_verified_seed_42_coords() {
        // Chunk [896>>4, 2096>>4] = [56, 131] is impossible under vanilla (spacing=20, sep=11)
        // because 56 % 20 = 16 >= 9 and 131 % 20 = 11 >= 9, but valid under Nullscape
        // (spacing=26, sep=18) because 56 % 26 = 4 < 8 and 131 % 26 = 1 < 8.
        let (cx, cz) = (896_i32 >> 4, 2096_i32 >> 4);
        assert!(cx.rem_euclid(20) >= (20 - 11) || cz.rem_euclid(20) >= (20 - 11));
        assert!(cx.rem_euclid(26) < (26 - 18) && cz.rem_euclid(26) < (26 - 18));
    }

    #[test]
    fn headless_spec_covers_templates_blocks_loot_function_and_end_structures() {
        let spec = fs::read_to_string(port_dir().join("tests/headless_spec.json"))
            .expect("read tests/headless_spec.json");
        for expected in [
            "nullscape:skeleton/1",
            "nullscape:skeleton/8",
            "nullscape:gateway_platform",
            "nullscape:gateway_platform2",
            "nullscape:rift/start",
            "nullscape:rift/bottom_start",
            "nullscape:rift/gateway1",
            "nullscape:rift/gateway_neutral1",
            "nullscape:rift/gateway_shadow1",
            "bone_block",
            "end_stone_bricks",
            "blackstone",
            "function nullscape:nullscape",
            "minecraft:amethyst_block",
            "Dropped 1",
            "[896, ~, 2096]",
            "locate structure nullscape:dragon_skeleton",
            "locate structure nullscape:rift",
            "forbidden_log_patterns",
        ] {
            assert!(
                spec.contains(expected),
                "headless_spec.json missing real feature assertion: {expected}"
            );
        }
    }

    #[test]
    fn texture_audit_has_zero_arr_leaks_and_passes() {
        let audit = fs::read_to_string(port_dir().join("tests/texture_audit.json"))
            .expect("read tests/texture_audit.json");
        assert!(audit.contains("\"ok\": true"));
        assert!(audit.contains("\"mod_asset_file_count\": 0"));
        assert!(audit.contains("\"count\": 0"));
    }

    #[test]
    fn build_script_and_manifest_take_prefixes_stay_in_sync() {
        let script = fs::read_to_string(port_dir().join("tools/build_content.py"))
            .expect("read tools/build_content.py");
        let manifest = read_manifest();
        for prefix in [
            "data/nullscape/tags",
            "data/nullscape/structure",
            "data/nullscape/worldgen/structure",
            "data/nullscape/worldgen/structure_set",
            "data/nullscape/worldgen/template_pool",
            "data/nullscape/worldgen/processor_list",
            "data/nullscape/function",
            "data/minecraft/tags",
            "data/minecraft/worldgen/structure_set",
            "data/c/tags",
            "data/forge/tags",
        ] {
            let quoted = format!("\"{prefix}\"");
            assert!(script.contains(&quoted), "build_content.py missing {quoted}");
            assert!(manifest.contains(&quoted), "horizon-mod.toml missing {quoted}");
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
