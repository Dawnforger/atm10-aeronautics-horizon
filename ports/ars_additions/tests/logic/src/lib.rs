//! Pure-Rust unit tests for Ars Additions domain rules (zero Horizon types).

#[path = "../../../mod/src/charms.rs"]
pub mod charms;

#[path = "../../../mod/src/rules.rs"]
pub mod rules;

#[path = "../../../mod/src/commands.rs"]
pub mod commands;

#[cfg(test)]
mod tests {
    use super::charms::*;
    use super::commands::*;
    use super::rules::*;

    #[test]
    fn ids_are_valid_horizon_identifiers() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad Uppercase"));
        for b in BLOCK_IDS {
            assert!(is_valid_id(b), "invalid block id: {b}");
        }
        for i in ITEM_IDS {
            assert!(is_valid_id(i), "invalid item id: {i}");
        }
        assert_eq!(BLOCK_IDS.len(), 35);
        assert_eq!(ITEM_IDS.len(), 32);
    }

    #[test]
    fn server_config_matches_upstream_defaults() {
        let cfg = ServerConfig::default();
        assert!(cfg.chunkloading_has_cost);
        assert!(cfg.chunkloading_repeat_cost);
        assert_eq!(cfg.chunkloading_cost, 10_000);
        assert_eq!(cfg.chunkloading_cost_interval_ticks, 24_000);
        assert_eq!(cfg.chunkloading_initial_radius, 0);
        assert!(!cfg.chunkloading_radius_incremental);
        assert_eq!(cfg.chunkloading_radius_increment_max, 1);
        assert!(cfg.chunkloading_require_online);
        assert_eq!(cfg.reliquary_cost_player, 1_000);
        assert_eq!(cfg.reliquary_cost_entity, 250);
        assert_eq!(cfg.reliquary_cost_location, 50);
        assert_eq!(cfg.reliquary_effect_duration_secs, 300);
        assert_eq!(cfg.retaliate_window_ticks, 100);
    }

    #[test]
    fn all_twelve_charms_match_upstream_registry() {
        assert_eq!(CharmType::ALL.len(), 12);
        let expected = [
            (CharmType::FireResistance, 1000, 5, "Emberward"),
            (CharmType::Undying, 1, 2000, "Second Wind"),
            (CharmType::DispelProtection, 3, 1000, "Unyielding Magic"),
            (CharmType::FallPrevention, 20, 20, "Featherlight"),
            (CharmType::WaterBreathing, 1000, 5, "Ocean's Breath"),
            (CharmType::EnderMask, 100, 10, "Ender Serenity"),
            (CharmType::VoidProtection, 1, 2000, "Void's Salvation"),
            (CharmType::SonicBoomProtection, 3, 1000, "Resonant Shield"),
            (CharmType::WitherProtection, 10, 100, "Decay's End"),
            (CharmType::Golden, 1000, 5, "Gilded Friendship"),
            (CharmType::NightVision, 20, 10, "Darkvision"),
            (CharmType::PowderedSnowWalk, 1000, 5, "Snowstride"),
        ];
        for (c, max_ch, cost, title) in expected {
            assert_eq!(c.max_charges(), max_ch, "{c:?} max_charges");
            assert_eq!(c.cost_per_charge(), cost, "{c:?} cost");
            assert_eq!(c.title(), title, "{c:?} title");
            assert_eq!(CharmType::from_item_id(c.item_id()), Some(c));
        }
    }

    #[test]
    fn charm_state_charge_and_recharge_math() {
        let mut st = CharmState::full(CharmType::WitherProtection);
        assert_eq!(st.charges, 10);
        assert!(st.is_enabled());
        assert_eq!(st.to_damage(), 0);
        assert!(st.use_charges(4));
        assert_eq!(st.charges, 6);
        assert_eq!(st.to_damage(), 4);
        assert_eq!(CharmState::from_damage(CharmType::WitherProtection, 4), st);
        assert_eq!(st.full_recharge_cost(), 400);

        let (restored, spent) = st.recharge(250);
        assert_eq!(restored, 2);
        assert_eq!(spent, 200);
        assert_eq!(st.charges, 8);

        let (restored2, spent2) = st.recharge(10_000);
        assert_eq!(restored2, 2);
        assert_eq!(spent2, 200);
        assert_eq!(st.charges, 10);

        assert!(!st.use_charges(11));
        assert_eq!(st.charges, 10);
        assert!(st.use_charges(10));
        assert!(!st.is_enabled());
    }

    #[test]
    fn charm_damage_and_target_predicates() {
        assert_eq!(charm_for_damage("minecraft:lava"), Some(CharmType::FireResistance));
        assert_eq!(charm_for_damage("minecraft:in_fire"), Some(CharmType::FireResistance));
        assert_eq!(charm_for_damage("minecraft:sonic_boom"), Some(CharmType::SonicBoomProtection));
        assert_eq!(charm_for_damage("minecraft:out_of_world"), Some(CharmType::VoidProtection));
        assert_eq!(charm_for_damage("minecraft:mob_attack"), None);
        assert!(is_fall_damage("minecraft:fall"));
        assert!(is_wither_effect("minecraft:wither"));
        assert!(!is_wither_effect("minecraft:poison"));
        assert_eq!(charm_for_mob_target("minecraft:enderman"), Some(CharmType::EnderMask));
        assert_eq!(charm_for_mob_target("minecraft:piglin"), Some(CharmType::Golden));
        assert_eq!(charm_for_mob_target("minecraft:zombie"), None);
    }

    #[test]
    fn cooldown_tracker_respects_tick_windows() {
        let mut cd = CooldownTracker::new();
        assert!(cd.is_ready(1, CharmType::FireResistance, 0));
        cd.trigger(1, CharmType::FireResistance, 100);
        assert!(!cd.is_ready(1, CharmType::FireResistance, 119));
        assert!(cd.is_ready(1, CharmType::FireResistance, 120));
        assert!(cd.is_ready(2, CharmType::FireResistance, 105));
        cd.clear_player(1);
        assert!(cd.is_ready(1, CharmType::FireResistance, 105));
    }

    #[test]
    fn xp_jar_exact_remainder_formula() {
        let mut jar = XpJarState::new(false);
        assert!(jar.toggle_filter("minecraft:cobblestone"));
        assert!(!jar.matches("minecraft:cobblestone")); // disabled
        assert!(jar.toggle());
        assert!(jar.matches("minecraft:cobblestone"));
        assert!(!jar.matches("minecraft:diamond"));
        // 1 item -> 0 XP, rem 1
        assert_eq!(jar.consume(1), 0);
        assert_eq!(jar.remainder, 1);
        // 1 more -> 1 XP, rem 0
        assert_eq!(jar.consume(1), 1);
        assert_eq!(jar.remainder, 0);
        // 5 items -> 2 XP, rem 1
        assert_eq!(jar.consume(5), 2);
        assert_eq!(jar.remainder, 1);
        // 2 more -> (2+1)/2 = 1 XP, rem 1
        assert_eq!(jar.consume(2), 1);
        assert_eq!(jar.remainder, 1);
    }

    #[test]
    fn memory_crystal_slots_and_locking() {
        let mut mc = MemoryCrystal::default();
        assert_eq!(mc.selected_slot(), 0);
        mc.select(99);
        assert_eq!(mc.selected_slot(), 9);
        assert!(mc.save("starbuncle", "{speed:1}").is_ok());
        assert_eq!(mc.used_slots(), 1);
        assert!(mc.toggle_lock());
        assert!(mc.save("turret", "{}").is_err());
        assert!(mc.clear_selected().is_err());
        assert!(!mc.toggle_lock());
        assert!(mc.clear_selected().is_ok());
        assert_eq!(mc.used_slots(), 0);
    }

    #[test]
    fn advanced_dominion_wand_modes_and_binding() {
        let mut w = AdvancedDominionState::default();
        assert_eq!(w.order, LinkOrder::First);
        assert_eq!(w.count, LinkCount::Single);
        assert_eq!(w.toggle_order(), LinkOrder::Second);
        assert_eq!(w.toggle_count(), LinkCount::Multi);
        w.bind_pos("minecraft:overworld", [10, 64, -5]);
        assert_eq!(w.stored_pos, Some([10, 64, -5]));
        assert_eq!(w.stored_entity, None);
        w.bind_entity("minecraft:the_nether", 99);
        assert_eq!(w.stored_pos, None);
        assert_eq!(w.stored_entity, Some(99));
        w.clear();
        assert!(w.stored_dim.is_none());
    }

    #[test]
    fn reliquary_recall_costs_match_server_config() {
        let cfg = ServerConfig::default();
        assert_eq!(ReliquaryMark::Empty.recall_cost(&cfg), 0);
        assert_eq!(ReliquaryMark::Broken.recall_cost(&cfg), 0);
        assert_eq!(
            ReliquaryMark::Location { dimension: "minecraft:overworld".into(), pos: [0, 64, 0] }
                .recall_cost(&cfg),
            50
        );
        assert_eq!(
            ReliquaryMark::Entity { uuid: 1, kind: "minecraft:cow".into(), name: None, is_player: false }
                .recall_cost(&cfg),
            250
        );
        assert_eq!(
            ReliquaryMark::Entity { uuid: 2, kind: "minecraft:player".into(), name: Some("Alice".into()), is_player: true }
                .recall_cost(&cfg),
            1000
        );
    }

    #[test]
    fn source_spawner_ticks_and_comparator_signal() {
        let mut sp = SourceSpawnerState::default();
        assert_eq!(sp.min_spawn_delay, 200);
        assert_eq!(sp.max_spawn_delay, 800);
        assert_eq!(sp.spawn_count, 4);
        assert_eq!(sp.max_nearby_entities, 6);
        assert_eq!(sp.required_player_range, 16);
        assert_eq!(sp.spawn_range, 4);
        assert!(!sp.tick(10, true, 0));
        assert!(sp.tick(10, true, 0));
        assert_eq!(sp.comparator_signal(), 15);
        sp.reset_delay(0);
        assert_eq!(sp.delay, 200);
        sp.disabled = true;
        assert_eq!(sp.comparator_signal(), 0);
        assert!(!sp.tick(500, true, 0));
    }

    #[test]
    fn ender_source_pool_and_chunk_loading_upkeep() {
        let cfg = ServerConfig::default();
        let mut pool = EnderSourcePool::new(10_000);
        assert_eq!(pool.add(7, 12_000), 10_000);
        assert!(!pool.can_accept(7, 1));
        assert_eq!(pool.take(7, 4_000), 4_000);
        assert_eq!(pool.get(7), 6_000);

        let mut chunks = ChunkLoadRegistry::default();
        let id = chunks.add(7, "minecraft:overworld", 2, -3, 2, &cfg).unwrap();
        let entry = chunks.for_owner(7).next().unwrap();
        assert_eq!(entry.chunk_count(), 25); // 5x5
        assert!(format_chunk_entry(entry).contains("r=2 (25 chunks)"));

        // Owner lacks 10,000 source -> evicted on upkeep tick
        let evicted = chunks.tick_upkeep(24_000, &cfg, &mut pool);
        assert_eq!(evicted, vec![id]);
        assert!(chunks.is_empty());
    }

    #[test]
    fn warp_index_range_and_box_volume() {
        let bind = WarpBind {
            dimension: "minecraft:overworld".into(),
            pos: [0, 64, 0],
            label: "Home".into(),
        };
        assert!(can_open_warp_index(false, "minecraft:overworld", [10.0, 64.0, 0.0], &bind, 32.0));
        assert!(!can_open_warp_index(false, "minecraft:overworld", [100.0, 64.0, 0.0], &bind, 32.0));
        assert!(!can_open_warp_index(false, "minecraft:the_nether", [0.0, 64.0, 0.0], &bind, 32.0));
        assert!(can_open_warp_index(true, "minecraft:the_nether", [9999.0, 64.0, 9999.0], &bind, 32.0));
        assert_eq!(box_volume([0, 0, 0], [2, 3, 4]), 60);
        assert_eq!(wayfinder_distance([0.5, 64.0, 0.5], [3, 64, 4]), 5);
    }

    #[test]
    fn retaliate_and_haversack_rules() {
        let mut ret = RetaliateTracker::default();
        ret.record(1, 55, 100);
        assert_eq!(ret.recent_attacker(1, 150, 100), Some(55));
        assert_eq!(ret.recent_attacker(1, 200, 100), Some(55));
        assert_eq!(ret.recent_attacker(1, 201, 100), None);

        let mut hv = HaversackState::default();
        assert!(hv.toggle_filter("minecraft:dirt"));
        assert!(!hv.accepts("minecraft:dirt")); // unbound
        hv.bind("minecraft:overworld", [1, 64, 1]);
        assert!(hv.accepts("minecraft:dirt"));
        assert!(!hv.accepts("minecraft:stone"));
    }

    #[test]
    fn ender_source_fill_level_matches_jar_variants() {
        let mut pool = EnderSourcePool::new(10_000);
        assert_eq!(pool.fill_level(9), 0);
        pool.set(9, 1);
        assert_eq!(pool.fill_level(9), 1);
        pool.set(9, 999);
        assert_eq!(pool.fill_level(9), 1);
        pool.set(9, 1_000);
        assert_eq!(pool.fill_level(9), 2);
        pool.set(9, 5_000);
        assert_eq!(pool.fill_level(9), 6);
        pool.set(9, 9_999);
        assert_eq!(pool.fill_level(9), 10);
        pool.set(9, 10_000);
        assert_eq!(pool.fill_level(9), 11);
    }

    #[test]
    fn command_usages_avoid_word_and_greedy_pitfalls() {
        for usage in COMMAND_USAGES {
            assert!(!usage.contains(":word>"), "bad placeholder in {usage}");
            assert!(!usage.contains(":greedy>"), "bad placeholder in {usage}");
        }
        assert!(COMMAND_USAGES.iter().any(|u| u.contains("<loot:id>")));
    }

    #[test]
    fn data_and_asset_schemas_are_horizon_26_4_1_clean() {
        use std::fs;
        use std::path::Path;
        let mod_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mod");

        // NOTICE must be bundled inside mod/ for PERMISSIVE_EXTRACT
        let notice = fs::read_to_string(mod_dir.join("NOTICE")).expect("mod/NOTICE missing");
        assert!(notice.contains("LGPLv3"));

        // Block atlas must exist and include clean-room textures
        let atlas = fs::read_to_string(mod_dir.join("assets/minecraft/atlases/blocks.json"))
            .expect("blocks.json atlas missing");
        assert!(atlas.contains("ars_additions:block/mana_still"));
        assert!(atlas.contains("ars_additions:block/warp_nexus"));

        // ender_source_jar must declare state_properties.fill 0..11
        let jar_decl = fs::read_to_string(
            mod_dir.join("data/ars_additions/horizon/block/ender_source_jar.json"),
        )
        .expect("ender_source_jar decl missing");
        assert!(jar_decl.contains("\"state_properties\""));
        assert!(jar_decl.contains("\"fill\""));
        assert!(jar_decl.contains("\"11\""));

        // Active loot tables must follow MC 26.4.1 schema (no 1.21.1 keys or copy_name)
        let loot_dir = mod_dir.join("data/ars_additions/loot_table/blocks");
        let mut loot_count = 0usize;
        for entry in fs::read_dir(loot_dir).expect("loot_table/blocks") {
            let path = entry.expect("entry").path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            loot_count += 1;
            let text = fs::read_to_string(&path).expect("read loot");
            for bad in [
                "\"conditions\":",
                "\"functions\":",
                "\"bonus_rolls\":",
                "\"copy_name\"",
                "\"copy_custom_data\"",
                "\"block_state_property\"",
                "ars_nouveau:",
            ] {
                assert!(!text.contains(bad), "forbidden {bad} in {}", path.display());
            }
            if text.contains("match_block") {
                assert!(text.contains("\"blocks\":"), "expected blocks key in {}", path.display());
                assert!(text.contains("\"state\":"), "expected state key in {}", path.display());
            }
        }
        assert_eq!(loot_count, 35);

        // No builtin/entity or cube_top anywhere in models
        fn walk_json(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
            for e in fs::read_dir(dir).expect("dir") {
                let p = e.expect("e").path();
                if p.is_dir() {
                    walk_json(&p, out);
                } else if p.extension().and_then(|s| s.to_str()) == Some("json") {
                    out.push(p);
                }
            }
        }
        let mut models = Vec::new();
        walk_json(&mod_dir.join("assets/ars_additions/models"), &mut models);
        for m in models {
            let txt = fs::read_to_string(&m).expect("read model");
            assert!(!txt.contains("builtin/entity"), "builtin/entity in {}", m.display());
            assert!(!txt.contains("cube_top"), "cube_top in {}", m.display());
            assert!(!txt.contains("\"minecraft:block/chain\""), "renamed 26.4.1 chain parent in {}", m.display());
            assert!(!txt.contains("ars_nouveau:"), "foreign ref in {}", m.display());
        }

        // Worldgen/structure dirs must be omitted standalone (ars_nouveau dependencies)
        assert!(!mod_dir.join("data/ars_additions/worldgen").exists());
        assert!(!mod_dir.join("data/ars_additions/structure").exists());
    }
}
