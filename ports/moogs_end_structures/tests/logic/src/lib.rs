//! Verification tests for the `moogs_end_structures` content pack layout, manifest,
//! ARR_USE_JAR boundaries, and Horizon 26.4.1 worldgen conversions.

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::{Path, PathBuf};

    const MOOGS_SPACING: f64 = 1.65;
    const EXPECTED_SHA512: &str = "5732c98bf3d1e6aa3c76cf23db77301065dd96f060fb9bf85e8af00769bc6a93e213aad7ff79a3116b3cfd5015fe98437bdadf9fdc0dd829eae1759e3c1fee96";
    const FORBIDDEN_NAMESPACES: &[&str] = &[
        "curios", "jei", "emi", "rei", "patchouli", "kubejs", "jade", "wthit",
    ];

    fn scaled_spread(spacing: f64, separation: f64) -> (i64, i64) {
        let sp = (spacing * MOOGS_SPACING).round().max(1.0) as i64;
        let sep = ((separation * MOOGS_SPACING).round() as i64)
            .min(sp - 1)
            .max(0);
        (sp, sep)
    }

    fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk_files(&path, out);
                } else if path.is_file() {
                    out.push(path);
                }
            }
        }
    }

    fn extract_json_string_field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
        let needle = format!("\"{key}\":");
        let idx = text.find(&needle)?;
        let rest = text[idx + needle.len()..].trim_start();
        let rest = rest.strip_prefix('"')?;
        let end = rest.find('"')?;
        Some(&rest[..end])
    }

    fn extract_json_int_field(text: &str, key: &str) -> Option<i64> {
        let needle = format!("\"{key}\":");
        let idx = text.find(&needle)?;
        let rest = text[idx + needle.len()..].trim_start();
        let num_str: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '-')
            .collect();
        num_str.parse().ok()
    }

    fn rel_id(base: &Path, path: &Path) -> String {
        let rel = path.strip_prefix(base).unwrap();
        let mut s = rel.to_string_lossy().replace('\\', "/");
        if let Some(stripped) = s.strip_suffix(".json") {
            s = stripped.to_string();
        }
        format!("mes:{s}")
    }

    #[test]
    fn manifest_enforces_jar_layer_and_clean_namespaces() {
        let mod_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod");
        let toml = fs::read_to_string(mod_dir.join("horizon-mod.toml")).unwrap();

        assert!(toml.contains("id = \"moogs_end_structures\""));
        assert!(toml.contains("api = \"0.2\""));
        assert!(toml.contains("namespaces = [\"mes\"]"));
        assert!(toml.contains(&format!("sha512 = \"{EXPECTED_SHA512}\"")));
        for req in [
            "\"data/mes/structure\"",
            "\"data/mes/loot_table\"",
            "\"data/mes/tags\"",
            "\"assets/mes\"",
        ] {
            assert!(toml.contains(req), "horizon-mod.toml missing take entry {req}");
        }
        for bad in FORBIDDEN_NAMESPACES {
            assert!(
                !toml.contains(&format!("\"{bad}\"")),
                "forbidden compat namespace {bad} in horizon-mod.toml"
            );
        }
    }

    #[test]
    fn moogs_spacing_matches_horizon_port_pack_formula() {
        // Sample from mega_ship.json: spacing=77, separation=15 -> 127, 25
        assert_eq!(scaled_spread(77.0, 15.0), (127, 25));
        // Sample from ruined_pillar.json: spacing=12, separation=7 -> 20, 12
        assert_eq!(scaled_spread(12.0, 7.0), (20, 12));
        // Sample from mega_ship_deepslate.json: spacing=88, separation=65 -> 145, 107
        assert_eq!(scaled_spread(88.0, 65.0), (145, 107));
        // Edge case: separation clamped below spacing
        assert_eq!(scaled_spread(10.0, 10.0), (17, 16));
        // Edge case: minimum spacing is 1, separation 0
        assert_eq!(scaled_spread(0.0, 0.0), (1, 0));
    }

    #[test]
    fn arr_boundaries_have_zero_copied_assets_or_nbts() {
        let mod_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod");

        let mut assets = Vec::new();
        walk_files(&mod_dir.join("assets"), &mut assets);
        assert!(assets.is_empty(), "ARR leak in mod/assets: {assets:?}");

        let mut data_files = Vec::new();
        walk_files(&mod_dir.join("data"), &mut data_files);
        assert!(
            data_files
                .iter()
                .all(|p| p.extension().and_then(|e| e.to_str()) != Some("nbt")),
            "ARR leak: copied .nbt found in mod/data"
        );
    }

    #[test]
    fn all_25_structures_convert_cleanly_and_resolve_start_pools() {
        let wg = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod/data/mes/worldgen");
        let struct_dir = wg.join("structure");
        let pool_dir = wg.join("template_pool");

        let mut structures = Vec::new();
        walk_files(&struct_dir, &mut structures);
        assert_eq!(structures.len(), 25, "expected 25 structures");

        let mut pools = Vec::new();
        walk_files(&pool_dir, &mut pools);
        let pool_ids: BTreeSet<String> = pools.iter().map(|p| rel_id(&pool_dir, p)).collect();

        for path in &structures {
            let text = fs::read_to_string(path).unwrap();
            let stem = path.file_stem().unwrap().to_string_lossy();

            assert_eq!(
                extract_json_string_field(&text, "type"),
                Some("minecraft:jigsaw"),
                "{stem} must be minecraft:jigsaw"
            );
            assert_eq!(
                extract_json_string_field(&text, "biomes"),
                Some("#mes:has_structure/end_biomes"),
                "{stem} must target #mes:has_structure/end_biomes"
            );
            assert!(text.contains("\"horizon:piece_limited\""), "{stem} missing horizon:piece_limited");
            assert!(text.contains("\"library\": \"moogs\""), "{stem} missing library: moogs");
            assert!(text.contains("\"horizon:start_checks\""), "{stem} missing horizon:start_checks");
            assert!(
                text.contains("\"horizon:enhanced_terrain_adaptation\""),
                "{stem} missing horizon:enhanced_terrain_adaptation"
            );
            assert!(
                !text.contains("moogs_structures:") && !text.contains("neoforge:conditions"),
                "{stem} contains unconverted mod fields"
            );

            let start_pool = extract_json_string_field(&text, "start_pool")
                .unwrap_or_else(|| panic!("{stem} missing start_pool"));
            assert!(
                pool_ids.contains(start_pool),
                "{stem} start_pool {start_pool} not found in template_pool/"
            );

            let expected_min_y = match stem.as_ref() {
                "mega_ship_basic" | "mega_ship_deepslate" => 60,
                "mega_ship_deepslate_2" => 50,
                _ => 45,
            };
            assert_eq!(
                extract_json_int_field(&text, "min_y"),
                Some(expected_min_y),
                "{stem} min_y mismatch"
            );

            if stem.starts_with("mega_ship_crashed") {
                assert_eq!(
                    extract_json_string_field(&text, "burying"),
                    Some("average_land"),
                    "{stem} must preserve burying: average_land"
                );
            }
        }
    }

    #[test]
    fn all_25_structure_sets_use_valid_random_spread_and_cover_all_structures() {
        let wg = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod/data/mes/worldgen");
        let struct_dir = wg.join("structure");
        let set_dir = wg.join("structure_set");

        let mut structures = Vec::new();
        walk_files(&struct_dir, &mut structures);
        let all_struct_ids: BTreeSet<String> =
            structures.iter().map(|p| rel_id(&struct_dir, p)).collect();

        let mut sets = Vec::new();
        walk_files(&set_dir, &mut sets);
        assert_eq!(sets.len(), 25, "expected 25 structure sets");

        let mut covered = BTreeSet::new();
        for path in &sets {
            let text = fs::read_to_string(path).unwrap();
            let stem = path.file_stem().unwrap().to_string_lossy();

            assert_eq!(
                extract_json_string_field(&text, "type"),
                Some("minecraft:random_spread"),
                "{stem} must be minecraft:random_spread"
            );
            let spacing = extract_json_int_field(&text, "spacing").unwrap();
            let separation = extract_json_int_field(&text, "separation").unwrap();
            assert!(
                spacing > separation && separation >= 0,
                "{stem} invalid spacing/separation: {spacing}/{separation}"
            );
            assert_eq!(
                extract_json_int_field(&text, "horizon:min_distance_from_world_origin"),
                Some(1000),
                "{stem} must preserve min_distance_from_world_origin=1000"
            );
            let struct_ref = extract_json_string_field(&text, "structure").unwrap();
            assert!(
                all_struct_ids.contains(struct_ref),
                "{stem} references missing structure {struct_ref}"
            );
            covered.insert(struct_ref.to_string());
        }
        assert_eq!(covered, all_struct_ids, "every structure must belong to a structure_set");
    }

    #[test]
    fn all_60_template_pools_select_26_x_locations_and_drop_versioned_wrapper() {
        let wg = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod/data/mes/worldgen");
        let pool_dir = wg.join("template_pool");

        let mut pools = Vec::new();
        walk_files(&pool_dir, &mut pools);
        assert_eq!(pools.len(), 60, "expected 60 template pools");

        let mut element_count = 0usize;
        for path in &pools {
            let text = fs::read_to_string(path).unwrap();
            assert!(
                !text.contains("versioned_single_pool_element"),
                "unconverted versioned_single_pool_element in {}",
                path.display()
            );
            assert!(
                !text.contains("\"locations\":"),
                "leftover locations map in {}",
                path.display()
            );
            assert!(
                !text.contains("enhanced_terrain_adaptation"),
                "leftover enhanced_terrain_adaptation inside element in {}",
                path.display()
            );
            element_count += text.matches("\"minecraft:single_pool_element\"").count();
        }
        assert_eq!(element_count, 70, "expected 70 single_pool_element entries");

        // Spot-check MC 1.21.9+ / 26.x selection (iron_chain instead of removed minecraft:chain)
        let monolith = fs::read_to_string(pool_dir.join("monolith_start_pool.json")).unwrap();
        assert!(monolith.contains("mes:1_21_9/monolith/monolith_1"));
        assert!(!monolith.contains("mes:1_21_0/monolith/"));

        let courtyard =
            fs::read_to_string(pool_dir.join("enderkeep_courtyard_start_pool.json")).unwrap();
        assert!(courtyard.contains("mes:1_21_9/enderkeep_courtyard"));
        assert!(!courtyard.contains("mes:1_21_5/enderkeep_courtyard"));
    }
}
