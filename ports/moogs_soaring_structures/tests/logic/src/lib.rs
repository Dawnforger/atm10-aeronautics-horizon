#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn port_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("tests/logic must sit inside port dir")
            .to_path_buf()
    }

    fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
        if !dir.exists() {
            return;
        }
        let mut entries: Vec<_> = fs::read_dir(dir)
            .expect("read_dir")
            .map(|e| e.expect("dir entry").path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                collect_files(&p, out);
            } else if p.is_file() {
                out.push(p);
            }
        }
    }

    fn count_json(dir: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        collect_files(dir, &mut files);
        files
            .into_iter()
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
            .collect()
    }

    fn parse_i64_field(text: &str, key: &str) -> Option<i64> {
        let needle = format!("\"{key}\":");
        let idx = text.find(&needle)?;
        let rest = text[idx + needle.len()..].trim_start();
        let end = rest
            .find(|c: char| !c.is_ascii_digit() && c != '-')
            .unwrap_or(rest.len());
        rest[..end].parse::<i64>().ok()
    }

    #[test]
    fn manifest_uses_arr_jar_layer_without_assets() {
        let manifest =
            fs::read_to_string(port_dir().join("mod/horizon-mod.toml")).expect("horizon-mod.toml");
        assert!(manifest.contains("id = \"moogs_soaring_structures\""));
        assert!(manifest.contains("capabilities = [\"registries\"]"));
        assert!(manifest.contains("namespaces = [\"mss\"]"));
        assert!(manifest.contains("[[jar]]"));
        assert!(manifest.contains("id = \"mss\""));
        assert!(manifest.contains("version = \"2.2.0\""));
        for prefix in [
            "data/mss/structure",
            "data/mss/loot_table",
            "data/mss/tags/worldgen",
            "data/mss/trial_spawner",
        ] {
            assert!(
                manifest.contains(prefix),
                "manifest [[jar]].take missing {prefix}"
            );
        }
        assert!(
            !manifest.contains("assets/mss"),
            "ARR policy: must not take upstream assets/mss"
        );
    }

    #[test]
    fn arr_policy_keeps_assets_and_raw_jar_files_out_of_mod() {
        let mod_dir = port_dir().join("mod");
        let mut assets = Vec::new();
        collect_files(&mod_dir.join("assets"), &mut assets);
        assert!(
            assets.is_empty(),
            "ARR violation: mod/assets/ contains files: {assets:?}"
        );

        for forbidden in ["structure", "tags", "trial_spawner"] {
            let mut found = Vec::new();
            collect_files(&mod_dir.join("data/mss").join(forbidden), &mut found);
            assert!(
                found.is_empty(),
                "expected {forbidden} to come from [[jar]] layer, found: {found:?}"
            );
        }

        // Only the 8 loot tables that needed explicit `"type": "minecraft:uniform"`
        // overrides should live in mod/data/mss/loot_table/; the other 20 come from [[jar]].
        let loot_overrides = count_json(&mod_dir.join("data/mss/loot_table"));
        assert_eq!(
            loot_overrides.len(),
            8,
            "expected 8 normalized loot_table overrides, found: {loot_overrides:?}"
        );
        for p in loot_overrides {
            let txt = fs::read_to_string(&p).expect("read loot override");
            assert!(
                txt.contains("\"type\": \"minecraft:uniform\""),
                "{} missing explicit minecraft:uniform provider type",
                p.display()
            );
        }
    }

    #[test]
    fn all_179_worldgen_files_converted_without_moogs_types() {
        let wg = port_dir().join("mod/data/mss/worldgen");
        let structures = count_json(&wg.join("structure"));
        let sets = count_json(&wg.join("structure_set"));
        let pools = count_json(&wg.join("template_pool"));
        let procs = count_json(&wg.join("processor_list"));

        assert_eq!(structures.len(), 35, "structure count");
        assert_eq!(sets.len(), 28, "structure_set count");
        assert_eq!(pools.len(), 94, "template_pool count");
        assert_eq!(procs.len(), 22, "processor_list count");

        for p in structures
            .iter()
            .chain(sets.iter())
            .chain(pools.iter())
            .chain(procs.iter())
        {
            let txt = fs::read_to_string(p).expect("read json");
            assert!(
                !txt.contains("moogs_structures:"),
                "unconverted moogs_structures ref in {}",
                p.display()
            );
            assert!(
                !txt.contains("neoforge:conditions"),
                "leftover neoforge:conditions in {}",
                p.display()
            );
        }
    }

    #[test]
    fn structures_and_sets_match_horizon_26_4_1_rules() {
        let wg = port_dir().join("mod/data/mss/worldgen");
        for p in count_json(&wg.join("structure")) {
            let txt = fs::read_to_string(&p).expect("read structure");
            assert!(
                txt.contains("\"type\": \"minecraft:jigsaw\""),
                "{} missing minecraft:jigsaw",
                p.display()
            );
            assert!(
                txt.contains("\"horizon:enhanced_terrain_adaptation\""),
                "{} missing horizon:enhanced_terrain_adaptation",
                p.display()
            );
            assert!(
                !txt.contains("cannot_spawn_in_liquid"),
                "{} still has cannot_spawn_in_liquid",
                p.display()
            );
            let size = parse_i64_field(&txt, "size").expect("size");
            assert!(
                (0..=20).contains(&size),
                "{} jigsaw size {size} outside Horizon 0..=20 range",
                p.display()
            );
            if let Some(dist) = parse_i64_field(&txt, "max_distance_from_center") {
                assert!(
                    (1..=128).contains(&dist),
                    "{} max_distance_from_center {dist} outside Horizon 1..=128 range",
                    p.display()
                );
            }
        }

        for p in count_json(&wg.join("structure_set")) {
            let txt = fs::read_to_string(&p).expect("read structure_set");
            assert!(
                txt.contains("\"type\": \"minecraft:random_spread\""),
                "{} missing minecraft:random_spread",
                p.display()
            );
            assert!(
                txt.contains("\"horizon:min_distance_from_world_origin\""),
                "{} missing horizon:min_distance_from_world_origin",
                p.display()
            );
            let spacing = parse_i64_field(&txt, "spacing").expect("spacing");
            let separation = parse_i64_field(&txt, "separation").expect("separation");
            assert!(spacing >= 1, "{} invalid spacing {spacing}", p.display());
            assert!(
                separation < spacing && separation >= 0,
                "{} invalid separation {separation} for spacing {spacing}",
                p.display()
            );
        }
    }

    #[test]
    fn pools_and_processors_converted_accurately() {
        let wg = port_dir().join("mod/data/mss/worldgen");
        for p in count_json(&wg.join("template_pool")) {
            let txt = fs::read_to_string(&p).expect("read template_pool");
            assert!(
                txt.contains("\"element_type\": \"minecraft:single_pool_element\""),
                "{} missing single_pool_element",
                p.display()
            );
            assert!(
                !txt.contains("\"locations\":"),
                "{} still has versioned locations map",
                p.display()
            );
        }

        let arena = fs::read_to_string(wg.join("processor_list/spawners/arena.json"))
            .expect("arena processor list");
        assert!(arena.contains("\"processor_type\": \"horizon:spawner_mobs\""));
        assert!(arena.contains("\"type\": \"horizon:edit\""));
        assert!(arena.contains("\"normal_config\": \"mss:arena/normal\""));
        assert!(arena.contains("\"ominous_config\": \"mss:arena/ominous\""));
        assert!(arena.contains("\"loot_table\": \"mss:arena/vault\""));
        assert!(arena.contains("\"loot_table\": \"mss:arena/vault_ominous\""));
        assert_eq!(
            arena.matches("\"minecraft:blockstate_match\"").count(),
            12 + 32,
            "expected 12 trial_spawner rules + 32 vault rules"
        );
    }
}
