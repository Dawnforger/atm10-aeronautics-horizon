#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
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

    fn extract_all_string_fields(text: &str, key: &str) -> Vec<String> {
        let needle = format!("\"{key}\":");
        let mut out = Vec::new();
        let mut pos = 0;
        while let Some(rel) = text[pos..].find(&needle) {
            let start = pos + rel + needle.len();
            let rest = text[start..].trim_start();
            if let Some(after_q) = rest.strip_prefix('"') {
                if let Some(end_q) = after_q.find('"') {
                    out.push(after_q[..end_q].to_string());
                }
            }
            pos = start;
        }
        out
    }

    fn rel_id(base: &Path, p: &Path) -> String {
        let rel = p
            .strip_prefix(base)
            .expect("strip_prefix")
            .to_string_lossy()
            .replace('\\', "/");
        format!("mss:{}", rel.strip_suffix(".json").unwrap_or(&rel))
    }

    #[test]
    fn manifest_uses_arr_jar_layer_without_assets_or_foreign_namespaces() {
        let manifest =
            fs::read_to_string(port_dir().join("mod/horizon-mod.toml")).expect("horizon-mod.toml");
        assert!(manifest.contains("id = \"moogs_soaring_structures\""));
        assert!(manifest.contains("capabilities = [\"registries\"]"));
        assert!(manifest.contains("namespaces = [\"mss\"]"));
        assert!(manifest.contains("[[jar]]"));
        assert!(manifest.contains("id = \"mss\""));
        assert!(manifest.contains("version = \"2.2.0\""));
        assert!(manifest.contains(
            "sha512 = \"1460cbb932e8f39c00bc7f980322696107c965094e00b9a05aa6b4ce6bc9babff5c3444b2135b8a6e7b88285dabbe3426cc4780fd1e3a8b64cc1b2cd8adb9dca\""
        ));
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
        for forbidden_ns in [
            "\"curios\"",
            "\"jei\"",
            "\"emi\"",
            "\"rei\"",
            "\"patchouli\"",
            "\"kubejs\"",
            "\"moogs_structures\"",
        ] {
            assert!(
                !manifest.contains(forbidden_ns),
                "manifest must not declare compat/foreign namespace {forbidden_ns}"
            );
        }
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

        for forbidden in ["structure", "trial_spawner"] {
            let mut found = Vec::new();
            collect_files(&mod_dir.join("data/mss").join(forbidden), &mut found);
            assert!(
                found.is_empty(),
                "expected {forbidden} to come from [[jar]] layer, found: {found:?}"
            );
        }

        // Only the 1 biome tag override (swampy_biomes.json) should live in mod/data/mss/tags/.
        let tag_overrides = count_json(&mod_dir.join("data/mss/tags"));
        assert_eq!(
            tag_overrides.len(),
            1,
            "expected only swampy_biomes.json tag override, found: {tag_overrides:?}"
        );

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
            assert!(
                !txt.contains("neoforge:conditions"),
                "{} still has neoforge:conditions",
                p.display()
            );
        }
    }

    #[test]
    fn swampy_biomes_override_adds_vanilla_swamps() {
        let p = port_dir()
            .join("mod/data/mss/tags/worldgen/biome/has_structure/swampy_biomes.json");
        let txt = fs::read_to_string(&p).expect("swampy_biomes.json override");
        assert!(txt.contains("\"minecraft:swamp\""), "missing minecraft:swamp");
        assert!(
            txt.contains("\"minecraft:mangrove_swamp\""),
            "missing minecraft:mangrove_swamp"
        );
        assert!(
            txt.contains("\"#c:is_swamp\""),
            "must preserve upstream #c:is_swamp optional entry"
        );
        assert!(
            txt.contains("\"byg:bayou\""),
            "must preserve upstream byg:* optional entries"
        );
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
            assert!(
                !txt.contains("forge:conditions"),
                "leftover forge:conditions in {}",
                p.display()
            );
        }
    }

    #[test]
    fn structures_and_sets_cover_every_entry_and_match_horizon_rules() {
        let wg = port_dir().join("mod/data/mss/worldgen");
        let struct_dir = wg.join("structure");
        let pool_dir = wg.join("template_pool");
        let set_dir = wg.join("structure_set");

        let pool_ids: BTreeSet<String> = count_json(&pool_dir)
            .iter()
            .map(|p| rel_id(&pool_dir, p))
            .collect();
        let mut struct_ids = BTreeSet::new();

        for p in count_json(&struct_dir) {
            let sid = rel_id(&struct_dir, &p);
            struct_ids.insert(sid.clone());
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
            let start_pools = extract_all_string_fields(&txt, "start_pool");
            assert_eq!(start_pools.len(), 1, "{sid} start_pool count");
            assert!(
                pool_ids.contains(&start_pools[0]),
                "{sid} start_pool {} not found in template_pool/",
                start_pools[0]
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

        let mut covered_structs = BTreeSet::new();
        for p in count_json(&set_dir) {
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
            let salt = parse_i64_field(&txt, "salt").expect("salt");
            assert!(salt >= 0, "{} negative salt {salt}", p.display());
            assert!(spacing >= 1, "{} invalid spacing {spacing}", p.display());
            assert!(
                separation < spacing && separation >= 0,
                "{} invalid separation {separation} for spacing {spacing}",
                p.display()
            );
            for sref in extract_all_string_fields(&txt, "structure") {
                assert!(
                    struct_ids.contains(&sref),
                    "{} references missing structure {sref}",
                    p.display()
                );
                covered_structs.insert(sref);
            }
        }
        assert_eq!(
            covered_structs, struct_ids,
            "every structure must be referenced by a structure_set"
        );
    }

    #[test]
    fn pools_use_26_4_1_locations_and_valid_processors() {
        let wg = port_dir().join("mod/data/mss/worldgen");
        let pool_dir = wg.join("template_pool");
        let proc_dir = wg.join("processor_list");
        let proc_ids: BTreeSet<String> = count_json(&proc_dir)
            .iter()
            .map(|p| rel_id(&proc_dir, p))
            .collect();

        for p in count_json(&pool_dir) {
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
            for pref in extract_all_string_fields(&txt, "processors") {
                assert!(
                    pref == "minecraft:empty" || proc_ids.contains(&pref),
                    "{} references missing processor_list {pref}",
                    p.display()
                );
            }
        }

        // All 8 templates with 1.21.9+ variants (which replace deprecated minecraft:chain
        // with minecraft:iron_chain in MC 26.4.1) must resolve to mss:1_21_9/*.
        for pool_rel in [
            "arena/2_side_pool.json",
            "arena/3_side_pool.json",
            "arena/4_side_pool.json",
            "castle_tower/start_pool.json",
            "desert_pyramid/start_pool.json",
            "large_tower/start_pool.json",
            "large_tower/top_side_pool.json",
            "taiga/start_pool.json",
        ] {
            let txt = fs::read_to_string(pool_dir.join(pool_rel)).expect("read 1_21_9 pool");
            assert!(
                txt.contains("\"location\": \"mss:1_21_9/"),
                "{pool_rel} must use mss:1_21_9/ template for MC 26.4.1"
            );
        }
    }

    #[test]
    fn all_22_processor_lists_valid_and_arena_covers_trial_and_vault() {
        let proc_dir = port_dir().join("mod/data/mss/worldgen/processor_list");
        for p in count_json(&proc_dir) {
            let txt = fs::read_to_string(&p).expect("read processor_list");
            assert!(
                txt.contains("\"processor_type\": \"horizon:spawner_mobs\""),
                "{} missing horizon:spawner_mobs",
                p.display()
            );
            let ids = extract_all_string_fields(&txt, "id");
            assert!(
                !ids.is_empty(),
                "{} has no entity/block IDs",
                p.display()
            );
            for id in ids {
                assert!(
                    id.starts_with("minecraft:"),
                    "{} has non-vanilla entity/block id {id}",
                    p.display()
                );
            }
        }

        let arena = fs::read_to_string(proc_dir.join("spawners/arena.json"))
            .expect("arena processor list");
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

    #[test]
    fn loot_overrides_have_no_shorthand_min_max_objects() {
        let loot_dir = port_dir().join("mod/data/mss/loot_table");
        for p in count_json(&loot_dir) {
            let txt = fs::read_to_string(&p).expect("read loot table");
            let mut pos = 0;
            while let Some(rel) = txt[pos..].find("\"min\":") {
                let abs = pos + rel;
                let window_start = txt[..abs].rfind('{').unwrap_or(0);
                let window_end = txt[abs..].find('}').map(|i| abs + i).unwrap_or(txt.len());
                let block = &txt[window_start..window_end];
                assert!(
                    block.contains("\"type\": \"minecraft:uniform\""),
                    "{} has shorthand min/max without explicit type: {block}",
                    p.display()
                );
                pos = abs + 6;
            }
        }
    }
}
