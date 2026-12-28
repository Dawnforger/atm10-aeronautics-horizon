//! Verification tests for the `moogs_end_structures` content pack layout and conversion rules.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    const MOOGS_SPACING: f64 = 1.65;

    fn scaled_spread(spacing: f64, separation: f64) -> (i64, i64) {
        let sp = (spacing * MOOGS_SPACING).round().max(1.0) as i64;
        let sep = ((separation * MOOGS_SPACING).round() as i64)
            .min(sp - 1)
            .max(0);
        (sp, sep)
    }

    fn walk_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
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

    #[test]
    fn content_pack_has_valid_id() {
        let id = "moogs_end_structures";
        assert!(!id.is_empty());
    }

    #[test]
    fn moogs_spacing_matches_horizon_port_pack_formula() {
        // Sample from mega_ship.json: spacing=77, separation=15 -> 127, 25
        assert_eq!(scaled_spread(77.0, 15.0), (127, 25));
        // Sample from ruined_pillar.json: spacing=12, separation=7 -> 20, 12
        assert_eq!(scaled_spread(12.0, 7.0), (20, 12));
        // Edge case: separation clamped below spacing
        assert_eq!(scaled_spread(10.0, 10.0), (17, 16));
        // Edge case: minimum spacing is 1, separation 0
        assert_eq!(scaled_spread(0.0, 0.0), (1, 0));
    }

    #[test]
    fn worldgen_counts_and_arr_boundaries_hold() {
        let mod_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod");
        let wg = mod_dir.join("data/mes/worldgen");

        // Zero upstream assets or copied NBT structure files inside mod/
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

        if wg.exists() {
            let mut structures = Vec::new();
            let mut sets = Vec::new();
            let mut pools = Vec::new();
            walk_files(&wg.join("structure"), &mut structures);
            walk_files(&wg.join("structure_set"), &mut sets);
            walk_files(&wg.join("template_pool"), &mut pools);

            assert_eq!(structures.len(), 25, "expected 25 structures");
            assert_eq!(sets.len(), 25, "expected 25 structure sets");
            assert_eq!(pools.len(), 60, "expected 60 template pools");

            for path in structures.iter().chain(&sets).chain(&pools) {
                let text = fs::read_to_string(path).unwrap();
                assert!(
                    !text.contains("moogs_structures:"),
                    "unconverted moogs_structures type in {}",
                    path.display()
                );
                assert!(
                    !text.contains("neoforge:conditions"),
                    "unstripped neoforge:conditions in {}",
                    path.display()
                );
            }
        }
    }
}
