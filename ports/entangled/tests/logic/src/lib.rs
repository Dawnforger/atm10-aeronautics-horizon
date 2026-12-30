// `rules.rs` also holds constants/helpers used only by the Horizon host glue in `mod/src/`.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, BindError, BinderTarget, BindingState, BlockVisualState, CallDepthTracker,
        EntangledConfig, RedstoneCache,
    };

    #[test]
    fn constants_match_upstream_entangled() {
        assert_eq!(rules::MOD_ID, "entangled");
        assert_eq!(rules::BLOCK_ID, "entangled:block");
        assert_eq!(rules::BINDER_ID, "entangled:item");
        assert_eq!(rules::BLOCK_ENTITY_ID, "entangled:tile");
        assert_eq!(rules::BINDER_TARGET_COMPONENT, "entangled:binder_target");
        assert_eq!(rules::INVALID_TARGETS_TAG, "entangled:invalid_targets");
        assert_eq!(rules::MAX_CALL_DEPTH, 10);
        assert_eq!(rules::BLOCK_HARDNESS, 1.0);
        assert_eq!(rules::BLOCK_RESISTANCE, 2.0);
        assert_eq!(rules::BINDER_MAX_STACK, 1);
        assert!(rules::is_valid_id(rules::BLOCK_ID));
        assert!(rules::is_valid_id(rules::BINDER_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Entangled:Block"));
    }

    #[test]
    fn config_defaults_and_range_validation() {
        let mut cfg = EntangledConfig::default();
        assert!(cfg.render_block_highlight);
        assert!(cfg.rotate_rendered_block);
        assert!(cfg.allow_dimensional);
        assert_eq!(cfg.max_distance, -1);
        assert!(!cfg.use_whitelist);
        assert!(cfg.set_max_distance(0).is_ok());
        assert!(cfg.set_max_distance(64).is_ok());
        assert!(cfg.set_max_distance(-1).is_ok());
        assert!(cfg.set_max_distance(-2).is_err());
        assert_eq!(cfg.max_distance, -1);
    }

    #[test]
    fn config_tooltips_cover_all_four_modes() {
        let mut cfg = EntangledConfig {
            allow_dimensional: true,
            max_distance: -1,
            ..Default::default()
        };
        assert_eq!(cfg.range_tooltip(), "Can be bound to other blocks");

        cfg.max_distance = 32;
        assert_eq!(
            cfg.range_tooltip(),
            "Can be bound to blocks up to 32 blocks away or to blocks in other dimensions"
        );

        cfg.allow_dimensional = false;
        cfg.max_distance = -1;
        assert_eq!(
            cfg.range_tooltip(),
            "Can be bound to blocks in the same dimension"
        );

        cfg.max_distance = 16;
        assert_eq!(
            cfg.range_tooltip(),
            "Can be bound to blocks in the same dimension up to 16 blocks away"
        );
    }

    #[test]
    fn block_visual_state_transitions() {
        assert_eq!(BlockVisualState::from_flags(false, false), BlockVisualState::Unbound);
        assert_eq!(BlockVisualState::from_flags(false, true), BlockVisualState::Unbound);
        assert_eq!(BlockVisualState::from_flags(true, true), BlockVisualState::BoundValid);
        assert_eq!(BlockVisualState::from_flags(true, false), BlockVisualState::BoundInvalid);

        assert!(!BlockVisualState::Unbound.is_bound());
        assert!(BlockVisualState::BoundValid.is_bound());
        assert!(BlockVisualState::BoundInvalid.is_bound());

        for s in [
            BlockVisualState::Unbound,
            BlockVisualState::BoundValid,
            BlockVisualState::BoundInvalid,
        ] {
            assert_eq!(BlockVisualState::parse(s.as_str()), Some(s));
        }
        assert_eq!(BlockVisualState::parse("invalid"), None);
    }

    #[test]
    fn can_bind_to_checks_dimension_self_and_distance() {
        let mut cfg = EntangledConfig::default();

        // Unknown dimension always rejected.
        assert_eq!(
            rules::can_bind_to(&cfg, false, "minecraft:overworld", [0, 64, 0], "mod:missing", [1, 64, 0]),
            Err(BindError::UnknownDimension("mod:missing".to_string()))
        );

        // Self-binding rejected.
        assert_eq!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [5, 64, 5], "minecraft:overworld", [5, 64, 5]),
            Err(BindError::SelfBind)
        );

        // Cross-dimension allowed when allow_dimensional=true, ignoring max_distance.
        cfg.max_distance = 1;
        assert!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [0, 64, 0], "minecraft:the_nether", [9999, 64, 9999]).is_ok()
        );

        // Cross-dimension rejected when allow_dimensional=false.
        cfg.allow_dimensional = false;
        assert_eq!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [0, 64, 0], "minecraft:the_nether", [0, 64, 0]),
            Err(BindError::WrongDimension)
        );

        // Same-dimension distance boundary: closerThan(max_distance + 0.5).
        cfg.max_distance = 5;
        assert!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [0, 64, 0], "minecraft:overworld", [5, 64, 0]).is_ok()
        );
        assert_eq!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [0, 64, 0], "minecraft:overworld", [6, 64, 0]),
            Err(BindError::TooFar { max_distance: 5 })
        );
        // 3-4-0 triangle distance = 5.0 < 5.5 -> allowed.
        assert!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [0, 64, 0], "minecraft:overworld", [3, 64, 4]).is_ok()
        );
        // 4-4-0 triangle distance = 5.656 >= 5.5 -> rejected.
        assert_eq!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [0, 64, 0], "minecraft:overworld", [4, 64, 4]),
            Err(BindError::TooFar { max_distance: 5 })
        );

        // Infinite range allows arbitrary same-dimension distance.
        cfg.max_distance = -1;
        assert!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [0, 64, 0], "minecraft:overworld", [100_000, 64, -100_000]).is_ok()
        );
    }

    #[test]
    fn blacklist_and_whitelist_validity_semantics() {
        // Default blacklist mode (use_whitelist = false):
        assert!(rules::is_valid_target(false, false));
        assert!(!rules::is_valid_target(false, true));

        // Whitelist mode (use_whitelist = true):
        assert!(!rules::is_valid_target(true, false));
        assert!(rules::is_valid_target(true, true));
    }

    #[test]
    fn api_namespace_filter_excludes_ae2_and_refinedstorage() {
        assert!(rules::is_api_allowed("horizon:items"));
        assert!(rules::is_api_allowed("horizon:fluids"));
        assert!(rules::is_api_allowed("horizon:energy"));
        assert!(rules::is_api_allowed("mekanism:chemicals"));
        assert!(!rules::is_api_allowed("ae2:grid_node"));
        assert!(!rules::is_api_allowed("refinedstorage:network"));
        assert!(!rules::is_api_allowed("no_colon"));
        assert!(!rules::is_api_allowed(":empty_ns"));
        assert!(!rules::is_api_allowed("empty_path:"));
    }

    #[test]
    fn redstone_cache_tracks_deltas_and_clamps() {
        let mut cache = RedstoneCache::default();
        assert!(cache.needs_init());
        assert_eq!(cache.analog_signal(), 0);
        assert_eq!(cache.max_weak(), 0);

        // First update initializes analog (even to 0) -> changed=true.
        assert!(cache.update([0; 6], [0; 6], 0));
        assert!(!cache.needs_init());
        // Identical update -> changed=false.
        assert!(!cache.update([0; 6], [0; 6], 0));

        // Out-of-range values clamp cleanly to 0..=15.
        assert!(cache.update([20, 0, 5, 0, 0, 15], [0, 99, 0, 0, 0, 0], 42));
        assert_eq!(cache.weak_signal(0), 15);
        assert_eq!(cache.weak_signal(2), 5);
        assert_eq!(cache.direct_signal(1), 15);
        assert_eq!(cache.analog_signal(), 15);
        assert_eq!(cache.max_weak(), 15);
        assert_eq!(cache.weak_signal(99), 0);
    }

    #[test]
    fn comparator_formulas_match_vanilla() {
        assert_eq!(rules::container_comparator_signal(&[]), 0);
        assert_eq!(rules::container_comparator_signal(&[(0, 64), (0, 64)]), 0);
        assert_eq!(rules::container_comparator_signal(&[(1, 64), (0, 64)]), 1);
        assert_eq!(rules::container_comparator_signal(&[(32, 64), (32, 64)]), 8);
        assert_eq!(rules::container_comparator_signal(&[(64, 64), (64, 64)]), 15);

        assert_eq!(rules::ratio_comparator_signal(0, 1000), 0);
        assert_eq!(rules::ratio_comparator_signal(100, 0), 0);
        assert_eq!(rules::ratio_comparator_signal(1, 1000), 1);
        assert_eq!(rules::ratio_comparator_signal(500, 1000), 8);
        assert_eq!(rules::ratio_comparator_signal(1000, 1000), 15);
        assert_eq!(rules::ratio_comparator_signal(5000, 1000), 15);
    }

    #[test]
    fn binding_state_lifecycle_and_tooltips() {
        let mut bs = BindingState::default();
        assert!(!bs.bound);
        assert!(!bs.is_bound_and_valid());
        assert_eq!(bs.visual_state(), BlockVisualState::Unbound);
        assert!(bs.format_bound_tooltip().is_none());
        assert!(bs.inspect_line([1, 2, 3]).contains("unbound"));

        bs.bind("minecraft:overworld".to_string(), [10, 64, -5]);
        assert!(bs.bound);
        assert!(bs.is_bound_and_valid());
        assert_eq!(bs.visual_state(), BlockVisualState::BoundValid);

        assert!(bs.apply_refresh(Some("minecraft:chest".to_string()), true, [0; 6], [0; 6], 7));
        assert!(!bs.apply_refresh(Some("minecraft:chest".to_string()), true, [0; 6], [0; 6], 7));
        assert_eq!(
            bs.format_bound_tooltip().as_deref(),
            Some("Bound to minecraft:chest in minecraft:overworld at (10, 64, -5)")
        );
        assert!(bs.inspect_line([0, 64, 0]).contains("valid"));
        assert!(bs.inspect_line([0, 64, 0]).contains("analog=7"));

        // Invalidating flips visual state to BoundInvalid and disables is_bound_and_valid.
        assert!(bs.apply_refresh(Some("minecraft:bedrock".to_string()), false, [0; 6], [0; 6], 0));
        assert!(!bs.is_bound_and_valid());
        assert_eq!(bs.visual_state(), BlockVisualState::BoundInvalid);

        // Unbinding resets everything cleanly.
        bs.unbind();
        assert!(!bs.bound);
        assert_eq!(bs.visual_state(), BlockVisualState::Unbound);
        assert!(bs.cached_block_id.is_none());
    }

    #[test]
    fn binder_target_match_and_tooltip() {
        let t = BinderTarget {
            dimension: "minecraft:overworld".to_string(),
            pos: [3, 64, -9],
            block_id: Some("minecraft:hopper".to_string()),
        };
        assert!(t.matches("minecraft:overworld", [3, 64, -9]));
        assert!(!t.matches("minecraft:the_nether", [3, 64, -9]));
        assert!(!t.matches("minecraft:overworld", [4, 64, -9]));
        assert_eq!(
            t.format_tooltip(),
            "Linked to minecraft:hopper in minecraft:overworld at (3, 64, -9)"
        );

        let unknown = BinderTarget {
            dimension: "minecraft:the_end".to_string(),
            pos: [0, 70, 0],
            block_id: None,
        };
        assert_eq!(
            unknown.format_tooltip(),
            "Linked to a block in minecraft:the_end at (0, 70, 0)"
        );
    }

    #[test]
    fn call_depth_tracker_caps_at_ten() {
        let mut tracker = CallDepthTracker::default();
        for i in 0..rules::MAX_CALL_DEPTH {
            assert_eq!(tracker.depth(), i);
            assert!(tracker.enter());
        }
        assert_eq!(tracker.depth(), rules::MAX_CALL_DEPTH);
        assert!(!tracker.enter());
        tracker.exit();
        assert_eq!(tracker.depth(), rules::MAX_CALL_DEPTH - 1);
        assert!(tracker.enter());
        for _ in 0..20 {
            tracker.exit();
        }
        assert_eq!(tracker.depth(), 0);
    }

    #[test]
    fn nbt_key_helpers_and_direction_names_match_upstream() {
        assert_eq!(rules::DIRECTION_NAMES, ["down", "up", "north", "south", "west", "east"]);
        for i in 0..6 {
            assert_eq!(rules::nbt_keys::redstone_key(i), format!("redstone{i}"));
            assert_eq!(
                rules::nbt_keys::direct_redstone_key(i),
                format!("directRedstone{i}")
            );
        }
    }

    #[test]
    fn config_summary_and_zero_max_distance_edge_cases() {
        let mut cfg = EntangledConfig::default();
        assert!(cfg.summary().contains("maxDistance=infinite"));
        cfg.set_max_distance(0).unwrap();
        assert!(cfg.summary().contains("maxDistance=0"));
        assert!(cfg.summary().contains("allowDimensional=true"));
        // With max_distance=0, same block is SelfBind, adjacent block (distance 1 >= 0.5) is TooFar.
        assert_eq!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [0, 100, 0], "minecraft:overworld", [0, 100, 0]),
            Err(BindError::SelfBind)
        );
        assert_eq!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [0, 100, 0], "minecraft:overworld", [1, 100, 0]),
            Err(BindError::TooFar { max_distance: 0 })
        );
        // Negative coordinates compute Euclidean distance accurately.
        cfg.set_max_distance(5).unwrap();
        assert!(
            rules::can_bind_to(&cfg, true, "minecraft:overworld", [-2, 100, -2], "minecraft:overworld", [1, 100, 2]).is_ok()
        );
    }

    #[test]
    fn comparator_handles_zero_capacity_and_overflow_slots() {
        assert_eq!(rules::container_comparator_signal(&[(10, 0), (0, 64)]), 0);
        assert_eq!(rules::container_comparator_signal(&[(200, 64), (200, 64)]), 15);
        assert_eq!(rules::container_comparator_signal(&[(64, 64), (0, 64)]), 8);
        assert_eq!(rules::ratio_comparator_signal(u64::MAX, u64::MAX), 15);
        assert_eq!(rules::ratio_comparator_signal(1, u64::MAX), 1);
    }

    #[test]
    fn bind_error_messages_and_inspect_invalid_state() {
        assert!(BindError::UnknownDimension("foo:bar".into()).message().contains("foo:bar"));
        assert!(BindError::WrongDimension.message().contains("same dimension"));
        assert!(BindError::SelfBind.message().contains("itself"));
        assert!(BindError::TooFar { max_distance: 16 }.message().contains("too far"));

        let mut bs = BindingState::default();
        bs.bind("minecraft:the_nether".into(), [-10, 64, 20]);
        assert!(bs.inspect_line([0, 100, 0]).contains("unloaded"));
        assert!(bs.apply_refresh(Some("minecraft:obsidian".into()), false, [0, 0, 0, 0, 0, 9], [0; 6], 4));
        let line = bs.inspect_line([0, 100, 0]);
        assert!(line.contains("invalid"));
        assert!(line.contains("redstone=9"));
        assert!(line.contains("analog=4"));
        // Redstone-only change must return true.
        assert!(bs.apply_refresh(Some("minecraft:obsidian".into()), false, [0, 0, 0, 0, 0, 10], [0; 6], 4));
        // Unchanged must return false.
        assert!(!bs.apply_refresh(Some("minecraft:obsidian".into()), false, [0, 0, 0, 0, 0, 10], [0; 6], 4));
    }
}
