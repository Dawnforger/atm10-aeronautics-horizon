//! Logic & content-integrity tests for moogs_voyager_structures.
//! Zero external dependencies (pure std) so tests run offline instantly.

/// Computes Moog's Structure Lib `AdvancedRandomSpread` spacing/separation
/// matching Horizon's `crates/horizon-port-pack/src/worldgen.rs` (`MOOGS_SPACING = 1.65`).
pub fn scale_moogs_spread(raw_spacing: i64, raw_separation: i64) -> (i64, i64) {
    const MOOGS_SPACING: f64 = 1.65;
    let spacing = ((raw_spacing as f64) * MOOGS_SPACING).round().max(1.0) as i64;
    let separation = ((raw_separation as f64) * MOOGS_SPACING)
        .round()
        .max(0.0)
        .min((spacing - 1) as f64) as i64;
    (spacing, separation)
}

#[cfg(test)]
mod tests {
    use super::scale_moogs_spread;
    use std::fs;
    use std::path::{Path, PathBuf};

    fn mod_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../mod")
    }

    fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk_files(&p, out);
            } else if p.is_file() {
                out.push(p);
            }
        }
    }

    #[test]
    fn moogs_spacing_formula_matches_horizon() {
        assert_eq!(scale_moogs_spread(26, 16), (43, 26));
        assert_eq!(scale_moogs_spread(1, 0), (2, 0));
        // Separation must always stay strictly below spacing.
        assert_eq!(scale_moogs_spread(2, 2), (3, 2));
        assert_eq!(scale_moogs_spread(1, 5), (2, 1));
        assert_eq!(scale_moogs_spread(0, 0), (1, 0));
    }

    #[test]
    fn arr_use_jar_keeps_assets_and_nbt_out_of_mod() {
        let root = mod_dir();
        let mut asset_files = Vec::new();
        walk_files(&root.join("assets"), &mut asset_files);
        assert!(
            asset_files.is_empty(),
            "ARR_USE_JAR violation: mod/assets/ must be empty, found: {asset_files:?}"
        );

        let mut data_files = Vec::new();
        walk_files(&root.join("data"), &mut data_files);
        assert!(!data_files.is_empty(), "expected generated data files in mod/data/");
        for f in &data_files {
            assert_ne!(
                f.extension().and_then(|e| e.to_str()),
                Some("nbt"),
                "ARR_USE_JAR violation: upstream .nbt file copied into mod/: {f:?}"
            );
        }

        let manifest = fs::read_to_string(root.join("horizon-mod.toml")).unwrap();
        assert!(manifest.contains("[[jar]]"), "horizon-mod.toml must declare [[jar]]");
        assert!(
            manifest.contains("\"data/mvs/structure\""),
            "[[jar]] must take data/mvs/structure"
        );
        assert!(
            manifest.contains("\"data/mvs/tags\""),
            "[[jar]] must take data/mvs/tags"
        );
        assert!(
            !manifest.contains("\"data/mvs/loot_table\""),
            "unconverted 1.21.1 loot tables must not be taken from [[jar]]"
        );
        assert!(
            manifest.contains("namespaces = [\"mvs\"]"),
            "manifest should own only namespace mvs"
        );
    }

    #[test]
    fn worldgen_counts_and_horizon_26_4_1_conversion() {
        let data = mod_dir().join("data/mvs");
        let count_json = |sub: &str| {
            let mut files = Vec::new();
            walk_files(&data.join(sub), &mut files);
            files
                .into_iter()
                .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("json"))
                .collect::<Vec<_>>()
        };

        let structures = count_json("worldgen/structure");
        let sets = count_json("worldgen/structure_set");
        let pools = count_json("worldgen/template_pool");
        let procs = count_json("worldgen/processor_list");
        let loot = count_json("loot_table");
        let c_tags = count_json("tags/worldgen/biome/c");

        assert_eq!(structures.len(), 130, "expected 130 structures");
        assert_eq!(sets.len(), 116, "expected 116 structure sets");
        assert_eq!(pools.len(), 170, "expected 170 template pools");
        assert_eq!(procs.len(), 13, "expected 13 processor lists");
        assert_eq!(loot.len(), 32, "expected 32 converted loot tables");
        assert_eq!(c_tags.len(), 16, "expected 16 clean-room c-compat biome tags");

        for f in &loot {
            let txt = fs::read_to_string(f).unwrap();
            assert!(!txt.contains("\"functions\":"), "unconverted 1.21.1 functions in {f:?}");
            assert!(!txt.contains("\"function\":"), "unconverted 1.21.1 function in {f:?}");
        }

        for f in &structures {
            let txt = fs::read_to_string(f).unwrap();
            assert!(txt.contains("\"type\": \"minecraft:jigsaw\""), "bad structure type in {f:?}");
            assert!(!txt.contains("moogs_structures:"), "leftover moogs_structures ref in {f:?}");
            assert!(!txt.contains("\"#c:"), "leftover #c: tag ref in {f:?}");
            assert!(txt.contains("\"horizon:piece_limited\""), "missing piece_limited in {f:?}");
            assert!(
                txt.contains("\"horizon:enhanced_terrain_adaptation\""),
                "missing enhanced_terrain_adaptation in {f:?}"
            );
        }

        for f in &sets {
            let txt = fs::read_to_string(f).unwrap();
            assert!(
                txt.contains("\"type\": \"minecraft:random_spread\""),
                "bad placement type in {f:?}"
            );
            assert!(!txt.contains("moogs_structures:"), "leftover moogs_structures ref in {f:?}");
            assert!(
                txt.contains("\"horizon:min_distance_from_world_origin\""),
                "missing min_distance_from_world_origin in {f:?}"
            );
        }

        for f in &pools {
            let txt = fs::read_to_string(f).unwrap();
            assert!(
                txt.contains("\"element_type\": \"minecraft:single_pool_element\""),
                "bad element type in {f:?}"
            );
            assert!(!txt.contains("moogs_structures:"), "leftover moogs_structures ref in {f:?}");
            assert!(!txt.contains("\"locations\":"), "leftover versioned locations map in {f:?}");
        }

        let mut spawner_mobs_count = 0usize;
        for f in &procs {
            let txt = fs::read_to_string(f).unwrap();
            assert!(!txt.contains("moogs_structures:"), "leftover moogs_structures ref in {f:?}");
            assert!(!txt.contains("\"Name\":"), "unconverted 1.21.1 blockstate Name in {f:?}");
            assert!(!txt.contains("\"Properties\":"), "unconverted Properties in {f:?}");
            if txt.contains("\"horizon:spawner_mobs\"") {
                spawner_mobs_count += 1;
            }
        }
        assert_eq!(spawner_mobs_count, 8, "expected 8 processor lists with horizon:spawner_mobs");
    }

    #[test]
    fn clean_room_acacia_log_pile_exact_conversion() {
        let s = fs::read_to_string(mod_dir().join("data/mvs/worldgen/structure/acacia_log_pile.json"))
            .unwrap();
        assert!(s.contains("\"biomes\": \"#mvs:c/is_savanna\""));
        assert!(s.contains("\"liquid\": \"top\""));
        assert!(s.contains("\"no_liquid\": true"));

        let ss = fs::read_to_string(
            mod_dir().join("data/mvs/worldgen/structure_set/acacia_log_pile.json"),
        )
        .unwrap();
        assert!(ss.contains("\"spacing\": 43"));
        assert!(ss.contains("\"separation\": 26"));
        assert!(ss.contains("\"horizon:min_distance_from_world_origin\": 150"));
    }

    #[test]
    fn ocean_tower_and_cathedral_special_fields_preserved() {
        let ocean = fs::read_to_string(mod_dir().join("data/mvs/worldgen/structure/ocean_tower.json"))
            .unwrap();
        assert!(ocean.contains("\"biome_radius\": 4"));
        assert!(ocean.contains("\"terrain_radius\": 2"));
        assert!(ocean.contains("\"terrain_range\": 5"));
        assert!(ocean.contains("\"min_y\": 0"));
        assert!(ocean.contains("\"max_y\": 41"));
        assert!(ocean.contains("\"burying\": \"average_land\""));

        let gate = fs::read_to_string(mod_dir().join("data/mvs/worldgen/structure/sunzi_gate.json"))
            .unwrap();
        assert!(gate.contains("\"use_expansion_hack\": true"));

        let crimson = fs::read_to_string(
            mod_dir().join("data/mvs/worldgen/structure/crimson_enchanting_table.json"),
        )
        .unwrap();
        assert!(crimson.contains("\"land_search\": \"highest_land\""));
    }
}
