#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_and_registry_ids_are_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BAD_ID"));
        for id in CORE_BLOCKS.iter().chain(CORE_ITEMS.iter()) {
            assert!(is_valid_id(id), "invalid id: {id}");
        }
        assert!(is_valid_id(FLUID_DRAGON_BREATH));
        assert!(is_valid_id(FLUID_DRAGON_BREATH_FLOWING));
        assert!(is_valid_id(ITEM_DRAGON_BREATH_BUCKET));
        assert_eq!(VANILLA_DYES.len(), 16);
        for dye in VANILLA_DYES {
            assert!(is_valid_id(dye.fluid_id));
            assert!(is_valid_id(dye.flowing_fluid_id));
            assert!(is_valid_id(dye.bucket_id));
            assert!(is_valid_id(dye.concrete_block_id));
        }
    }

    #[test]
    fn exact_upstream_constants() {
        assert_eq!(BUCKET_MB, 1000);
        assert_eq!(DRAGON_BREATH_BOTTLE_MB, 250);
        assert_eq!(CAULDRON_MIN_LEVEL, 1);
        assert_eq!(CAULDRON_MAX_LEVEL, 4);
        assert_eq!(CAULDRON_MB_PER_LEVEL * u32::from(CAULDRON_MAX_LEVEL), BUCKET_MB);
        assert_eq!(FRAGILE_TANK_CAPACITY_MB, 1000);
        assert_eq!(FRAGILE_TANK_AMPLIFIED_UNIT_MB, 250);
        assert_eq!(FRAGILE_TANK_EXPLOSION_MIN_POWER, 1.0);
        assert_eq!(FRAGILE_TANK_EXPLOSION_MAX_POWER, 4.0);
        assert!(FRAGILE_TANK_EXPLOSION_CAUSES_FIRE);
        assert_eq!(FAN_PRIORITY_FREEZING, 600);
        assert_eq!(FAN_PRIORITY_COLORING, 500);
        assert_eq!(FAN_PRIORITY_ENDING, 350);
        assert_eq!(CONTACT_COLORING_COOLDOWN_TICKS, 10);
        assert_eq!(DRAGON_BREATH_DAMAGE_INTERVAL_TICKS, 5);
        assert_eq!(DRAGON_BREATH_MOB_JAR_MB_PER_SEC, 50);
        assert_eq!(FREEZING_TICKS_PER_TICK, 3);
        assert_eq!(DRAGON_BREATH_HARM_AMPLIFIER, 1);
        assert_eq!(LEVITITE_TANK_LIFT_STRENGTH, 5.0);
        assert_eq!(RECIPE_TYPE_FREEZING, "create_dragons_plus:freezing");
        assert_eq!(RECIPE_TYPE_ENDING, "create_dragons_plus:ending");
    }

    #[test]
    fn dragon_breath_cauldron_state_machine() {
        assert_eq!(cauldron_mb_for_level(0), 0);
        assert_eq!(cauldron_mb_for_level(1), 250);
        assert_eq!(cauldron_mb_for_level(4), 1000);
        assert!(!cauldron_is_full(3));
        assert!(cauldron_is_full(4));

        // Exact DragonBreathCauldronBlock.getContentHeight formula: (4 + level*2.75) / 16
        assert!((cauldron_content_height_fraction(1) - 6.75 / 16.0).abs() < 1e-9);
        assert!((cauldron_content_height_fraction(4) - 15.0 / 16.0).abs() < 1e-9);

        // Filling with bottles
        assert_eq!(cauldron_fill_bottle(0), Some(CauldronOutcome::SetLevel(1)));
        assert_eq!(cauldron_fill_bottle(3), Some(CauldronOutcome::SetLevel(4)));
        assert_eq!(cauldron_fill_bottle(4), None);

        // Filling with bucket (only empty)
        assert_eq!(cauldron_fill_bucket(0), Some(CauldronOutcome::SetLevel(4)));
        assert_eq!(cauldron_fill_bucket(1), None);

        // Draining with bottles
        assert_eq!(cauldron_drain_bottle(0), None);
        assert_eq!(cauldron_drain_bottle(1), Some(CauldronOutcome::Empty));
        assert_eq!(cauldron_drain_bottle(4), Some(CauldronOutcome::SetLevel(3)));

        // Draining with bucket (only full)
        assert_eq!(cauldron_drain_bucket(3), None);
        assert_eq!(cauldron_drain_bucket(4), Some(CauldronOutcome::Empty));
    }

    #[test]
    fn fluid_hatch_sneak_priority_and_targeting() {
        // Normal click: empty item first
        assert_eq!(
            plan_hatch_interaction(false, true, true),
            HatchAction::EmptyItemIntoTank
        );
        assert_eq!(
            plan_hatch_interaction(false, false, true),
            HatchAction::FillItemFromTank
        );
        assert_eq!(
            plan_hatch_interaction(false, false, false),
            HatchAction::None
        );

        // Sneak click: fill item first
        assert_eq!(
            plan_hatch_interaction(true, true, true),
            HatchAction::FillItemFromTank
        );
        assert_eq!(
            plan_hatch_interaction(true, true, false),
            HatchAction::EmptyItemIntoTank
        );

        // Target position behind facing
        assert_eq!(
            hatch_target_pos([10, 64, 10], HorizontalFacing::North),
            [10, 64, 9]
        );
        assert_eq!(
            hatch_target_pos([10, 64, 10], HorizontalFacing::East),
            [11, 64, 10]
        );
        assert_eq!(HorizontalFacing::West.opposite_name(), "east");
        assert_eq!(HorizontalFacing::parse("south"), Some(HorizontalFacing::South));
        assert_eq!(HorizontalFacing::parse("up"), None);
        assert_eq!(FanProcessingKind::Freezing.name(), "freezing");
        assert_eq!(FanProcessingKind::Coloring.name(), "coloring");
        assert_eq!(FanProcessingKind::Ending.name(), "ending");
    }

    #[test]
    fn fragile_fluid_tank_fill_drain_and_break_effects() {
        let mut tank = FragileTankState::new(FRAGILE_TANK_CAPACITY_MB);
        assert_eq!(tank.break_effect(), FragileBreakEffect::None);

        assert_eq!(tank.fill("minecraft:water", 600), 600);
        assert_eq!(tank.fill("minecraft:lava", 100), 0); // rejects mismatched fluid
        assert_eq!(tank.fill("minecraft:water", 800), 400); // clamped to 1000
        assert_eq!(tank.break_effect(), FragileBreakEffect::PlaceWater);

        assert_eq!(tank.drain(1000), Some(("minecraft:water".to_owned(), 1000)));
        assert_eq!(tank.fluid_id, None);
        assert_eq!(tank.fill("minecraft:lava", 500), 500);
        assert_eq!(tank.break_effect(), FragileBreakEffect::PlaceLava);

        let mut db_tank = FragileTankState::new(FRAGILE_TANK_CAPACITY_MB);
        db_tank.fill(FLUID_DRAGON_BREATH, 1000);
        assert_eq!(
            db_tank.break_effect(),
            FragileBreakEffect::DragonBreathBurst { amplifier: 3 }
        );

        assert!(is_explosive_fluid("immersiveengineering:biodiesel"));
        assert!(!is_explosive_fluid("minecraft:water"));
        // Exact upstream lerp(fullness, minPower=1.0, maxPower=4.0)
        assert_eq!(
            classify_fragile_break_effect("c:crude_oil", 250),
            FragileBreakEffect::Explosion { power: 1.75 }
        );
        assert_eq!(
            classify_fragile_break_effect("c:crude_oil", 500),
            FragileBreakEffect::Explosion { power: 2.5 }
        );
        assert_eq!(
            classify_fragile_break_effect("c:crude_oil", 750),
            FragileBreakEffect::Explosion { power: 3.25 }
        );
        assert_eq!(
            classify_fragile_break_effect("c:crude_oil", 1000),
            FragileBreakEffect::Explosion { power: 4.0 }
        );

        // Comparator signal (0..=15)
        assert_eq!(comparator_signal_for_tank(0, 1000), 0);
        assert_eq!(comparator_signal_for_tank(1, 1000), 1);
        assert_eq!(comparator_signal_for_tank(500, 1000), 8);
        assert_eq!(comparator_signal_for_tank(1000, 1000), 15);
        assert_eq!(comparator_signal_for_tank(500, 0), 0);

        // Fluid Hatch placement orientation (refuses vertical faces)
        assert_eq!(hatch_placement_facing("up"), None);
        assert_eq!(hatch_placement_facing("down"), None);
        assert_eq!(hatch_placement_facing("north"), Some(HorizontalFacing::South));
        assert_eq!(hatch_placement_facing("south"), Some(HorizontalFacing::North));
        assert_eq!(hatch_placement_facing("west"), Some(HorizontalFacing::East));
        assert_eq!(hatch_placement_facing("east"), Some(HorizontalFacing::West));

        // Dye bucket opaque signed ARGB tints for MC 26.4.1 items/*.json
        assert_eq!(dye_bucket_tint_argb(0xF9FFFE), -0x06_0002);
        assert_eq!(dye_bucket_tint_argb(0xB02E26), -0x4F_D1DA);
        assert_eq!(dye_bucket_tint_argb(0x1D1D21), -0xE2_E2DF);
    }

    #[test]
    fn fan_processing_recipes_and_priorities() {
        assert!(FanProcessingKind::Freezing.priority() > FanProcessingKind::Coloring.priority());
        assert!(FanProcessingKind::Coloring.priority() > FanProcessingKind::Ending.priority());

        assert!(is_freezing_catalyst_block("minecraft:blue_ice"));
        assert!(!is_freezing_catalyst_block("minecraft:stone"));
        assert!(is_ending_catalyst_fluid(FLUID_DRAGON_BREATH));
        assert!(is_ending_catalyst_fluid(FLUID_DRAGON_BREATH_FLOWING));
        assert!(!is_ending_catalyst_fluid("minecraft:water"));

        assert_eq!(process_freezing("minecraft:ice"), Some("minecraft:packed_ice"));
        assert_eq!(process_freezing("minecraft:packed_ice"), Some("minecraft:blue_ice"));
        assert_eq!(process_freezing("minecraft:blaze_rod"), Some("minecraft:breeze_rod"));
        assert_eq!(process_freezing("minecraft:magma_cream"), Some("minecraft:slime_ball"));
        assert_eq!(process_freezing("minecraft:dirt"), None);

        assert_eq!(process_ending("minecraft:cobblestone"), Some("minecraft:end_stone"));
        assert_eq!(process_ending("minecraft:apple"), Some("minecraft:chorus_fruit"));
        assert_eq!(process_ending("minecraft:leather"), Some("minecraft:phantom_membrane"));
        assert_eq!(
            process_ending("minecraft:stone_brick_wall"),
            Some("minecraft:end_stone_brick_wall")
        );
    }

    #[test]
    fn dye_palette_mixing_concrete_and_bulk_coloring() {
        assert_eq!(find_dye("red").unwrap().rgb_hex, 0xB02E26);
        assert_eq!(find_dye("create_dragons_plus:light_blue_dye").unwrap().name, "light_blue");
        assert_eq!(
            concrete_for_dye_fluid("create_dragons_plus:flowing_cyan_dye"),
            Some("minecraft:cyan_concrete")
        );

        // Bulk coloring
        assert_eq!(
            process_coloring("red", "minecraft:white_wool"),
            Some("minecraft:red_wool".to_owned())
        );
        assert_eq!(
            process_coloring("light_gray", "minecraft:light_blue_concrete"),
            Some("minecraft:light_gray_concrete".to_owned())
        );
        assert_eq!(
            process_coloring("blue", "minecraft:glass"),
            Some("minecraft:blue_stained_glass".to_owned())
        );
        assert_eq!(process_coloring("red", "minecraft:red_wool"), None); // same color no-op
        assert_eq!(process_coloring("red", "minecraft:cobblestone"), None);

        // Dye fluid mixing
        assert_eq!(
            dye_mixing_to_fluid("minecraft:yellow_dye", 250),
            Some(("create_dragons_plus:yellow_dye", 250))
        );
        assert_eq!(dye_mixing_to_fluid("minecraft:yellow_dye", 100), None);
        assert_eq!(
            dye_mixing_to_item("create_dragons_plus:yellow_dye", 250, true),
            Some("minecraft:yellow_dye")
        );
        assert_eq!(dye_mixing_to_item("create_dragons_plus:yellow_dye", 250, false), None);

        // Cooldowns & damage interval
        assert!(can_contact_color(None, 0));
        assert!(!can_contact_color(Some(10), 19));
        assert!(can_contact_color(Some(10), 20));
        assert!(should_apply_dragon_breath_damage(0));
        assert!(!should_apply_dragon_breath_damage(3));
        assert!(should_apply_dragon_breath_damage(5));
    }

    #[test]
    fn command_parser_and_formatter() {
        let cfg = CdpConfig::default();
        assert_eq!(parse_cdp_command("cdp info"), Some(CdpCommand::Info));
        assert_eq!(parse_cdp_command("/create_dragons_plus dyes"), Some(CdpCommand::Dyes));
        assert_eq!(parse_cdp_command("other cmd"), None);

        let proc_cmd = parse_cdp_command("cdp process freezing blaze_rod").unwrap();
        assert_eq!(
            format_cdp_command(&proc_cmd, &cfg),
            "freezing: minecraft:blaze_rod -> minecraft:breeze_rod"
        );

        let end_cmd = parse_cdp_command("cdp process ending minecraft:apple").unwrap();
        assert_eq!(
            format_cdp_command(&end_cmd, &cfg),
            "ending: minecraft:apple -> minecraft:chorus_fruit"
        );

        let col_cmd = parse_cdp_command("cdp color red white_wool").unwrap();
        assert_eq!(
            format_cdp_command(&col_cmd, &cfg),
            "coloring(red): minecraft:white_wool -> minecraft:red_wool"
        );

        assert!(format_cdp_command(&CdpCommand::Dyes, &cfg).contains("red=#B02E26"));
        assert!(format_cdp_command(&CdpCommand::Config, &cfg).contains("tank_capacity=1000mB"));
        assert!(format_cdp_command(&CdpCommand::Info, &cfg).contains("world_fluids=17"));
    }
}
