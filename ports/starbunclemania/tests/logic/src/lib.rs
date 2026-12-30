#[cfg(test)]
#[allow(dead_code)] // public items in rules.rs are consumed by mod/src/lib.rs
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn ids_and_normalization() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("minecraft:lava"));
        assert!(is_valid_id("sauce:source_fluid"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));
        assert!(!is_valid_id("has space"));
        assert_eq!(normalize_id("lava"), "minecraft:lava");
        assert_eq!(normalize_id("  SAUCE:Source_Fluid "), "sauce:source_fluid");
    }

    #[test]
    fn direction_scroll_look_angles_and_roundtrip() {
        assert_eq!(Direction::from_look(0.0, 75.0), Direction::Down);
        assert_eq!(Direction::from_look(90.0, -75.0), Direction::Up);
        assert_eq!(Direction::from_look(0.0, 0.0), Direction::South);
        assert_eq!(Direction::from_look(90.0, 0.0), Direction::West);
        assert_eq!(Direction::from_look(180.0, 0.0), Direction::North);
        assert_eq!(Direction::from_look(270.0, 0.0), Direction::East);
        assert_eq!(Direction::from_look(-90.0, 0.0), Direction::East);

        for d in Direction::ALL {
            assert_eq!(Direction::from_index(d.index()), Some(d));
            assert_eq!(Direction::parse(d.name()), Some(d));
            assert_eq!(d.opposite().opposite(), d);
        }
        assert_eq!(Direction::East.next(), Direction::Down);
        assert_eq!(Direction::Up.step(), [0, 1, 0]);
    }

    #[test]
    fn fluid_scroll_allow_and_deny_filters() {
        let mut allow = FluidScrollFilter::new(FluidFilterMode::Allow);
        // Empty filter allows everything
        assert!(allow.allows("minecraft:water"));
        assert!(allow.add("water"));
        assert!(!allow.add("minecraft:water")); // duplicate rejected
        assert!(allow.allows("minecraft:water"));
        assert!(!allow.allows("minecraft:lava"));
        assert!(allow.remove("minecraft:water"));
        assert!(allow.allows("minecraft:lava"));

        let mut deny = FluidScrollFilter::new(FluidFilterMode::Deny);
        assert!(deny.add("minecraft:lava"));
        assert!(deny.is_denied("lava"));
        assert!(deny.allows("minecraft:water"));
        deny.clear();
        assert!(deny.allows("minecraft:lava"));

        // Max filter cap
        let mut capped = FluidScrollFilter::new(FluidFilterMode::Allow);
        for i in 0..(MAX_FLUID_FILTERS + 5) {
            let added = capped.add(&format!("test:fluid_{i}"));
            assert_eq!(added, i < MAX_FLUID_FILTERS);
        }
        assert_eq!(capped.fluids().len(), MAX_FLUID_FILTERS);
    }

    #[test]
    fn fluid_tank_fill_drain_transfer_and_potion_threshold() {
        let mut jar = FluidTank::new(FLUID_JAR_CAPACITY);
        assert_eq!(jar.capacity(), 16_000);
        assert!(jar.is_empty());
        assert!(!jar.qualifies_as_potion_jar());

        // Simulate does not mutate
        assert_eq!(jar.fill("water", 1000, true), 1000);
        assert!(jar.is_empty());

        // Actual fill & mismatch rejection
        assert_eq!(jar.fill("water", 249, false), 249);
        assert!(!jar.qualifies_as_potion_jar());
        assert_eq!(jar.fill("lava", 100, false), 0);
        assert_eq!(jar.fill("water", 1, false), 1);
        assert!(jar.qualifies_as_potion_jar());

        // Overfill clamps to capacity
        assert_eq!(jar.fill("water", 20_000, false), FLUID_JAR_CAPACITY - 250);
        assert_eq!(jar.space(), 0);
        assert!((jar.fill_fraction() - 1.0).abs() < 1e-6);

        // Transfer to another tank
        let mut dest = FluidTank::new(2_000);
        assert_eq!(jar.transfer_to(&mut dest, 5_000), 2_000);
        assert_eq!(dest.amount(), 2_000);
        assert_eq!(jar.amount(), 14_000);
    }

    #[test]
    fn mixer_dual_fluid_tank_consumes_water_and_milk() {
        let mut mixer = DualFluidTank::new();
        assert_eq!(mixer.fill("lava", 1000, false), 0);
        assert_eq!(mixer.fill("water", 1500, false), 1500);
        assert_eq!(mixer.fill("milk", 500, false), 500);
        assert!(mixer.has_water());
        assert!(!mixer.has_milk());
        assert!(!mixer.can_craft(true, true));
        assert!(!mixer.consume_for_craft(true, true));
        assert_eq!(mixer.water.amount(), 1500); // untouched on failed craft

        assert_eq!(mixer.fill("milk", 500, false), 500);
        assert!(mixer.consume_for_craft(true, true));
        assert_eq!(mixer.water.amount(), 500);
        assert_eq!(mixer.milk.amount(), 0);
    }

    #[test]
    fn fluid_source_rates_and_overrides() {
        let mut rates = FluidSourceRates::with_defaults();
        assert_eq!(rates.ratio("minecraft:lava"), Some(1.6));
        assert_eq!(rates.ratio("minecraft:milk"), Some(0.05));
        assert_eq!(rates.ratio("sauce:source_fluid"), Some(0.9));
        assert_eq!(rates.ratio("create:chocolate"), Some(0.5));
        assert_eq!(rates.ratio("create:honey"), Some(0.3));
        assert_eq!(rates.ratio("pneumaticcraft:ethanol"), Some(1.6));
        assert_eq!(rates.ratio("minecraft:water"), None);

        assert!(rates.parse_override("mod:fuel=2.5"));
        assert_eq!(rates.ratio("mod:fuel"), Some(2.5));
        assert!(!rates.parse_override("bad_line"));
        assert!(!rates.parse_override("mod:zero=0"));
        assert!(!rates.parse_override("mod:neg=-1.0"));
    }

    #[test]
    fn sourcelink_pulls_below_and_converts_exact_ratios() {
        let rates = FluidSourceRates::with_defaults();
        let mut jar = FluidTank::new(FLUID_JAR_CAPACITY);
        jar.fill("minecraft:lava", 4_000, false);
        let mut sl = FluidSourcelinkState::new();

        // First cycle pulls 2000 mB from jar below, then drains 2000 mB -> floor(2000 * 1.6) = 3200 source
        let gained = sl.tick_cycle(&rates, Some(&mut jar));
        assert_eq!(gained, 3_200);
        assert_eq!(sl.source, 3_200);
        assert_eq!(jar.amount(), 2_000);

        // Second cycle pulls remaining 2000 mB.
        // Remaining source headroom = 5000 - 3200 = 1800.
        // Batch headroom = floor(1.6 * 500) = 800, 3200 + 800 <= 5000 -> converts!
        // max_drain = ceil(1800 / 1.6) = 1125 mB -> gained = min(1800, floor(1125 * 1.6)) = 1800
        let gained2 = sl.tick_cycle(&rates, Some(&mut jar));
        assert_eq!(gained2, 1_800);
        assert_eq!(sl.source, 5_000);
        assert_eq!(sl.tank.amount(), 875);
        assert_eq!(jar.amount(), 0);

        // At max source, no more conversion happens
        assert_eq!(sl.tick_cycle(&rates, None), 0);
    }

    #[test]
    fn source_condenser_cycle_and_disabled_flag() {
        let mut cond = SourceCondenserState::new();
        let mut jar = FluidTank::new(FLUID_JAR_CAPACITY);

        // Disabled skips condensing
        cond.disabled = true;
        assert_eq!(cond.tick_cycle(1_000, Some(&mut jar), 5_000), (0, 0));

        // Active with insufficient source
        cond.disabled = false;
        assert_eq!(cond.tick_cycle(1_000, Some(&mut jar), 999), (0, 0));

        // Active with enough source condenses 1000 mB
        assert_eq!(cond.tick_cycle(1_000, Some(&mut jar), 2_000), (1_000, 1_000));
        assert_eq!(cond.tank.amount(), 1_000);

        // Next cycle pushes previous 1000 mB down to jar and condenses another 1000 mB
        assert_eq!(cond.tick_cycle(1_000, Some(&mut jar), 1_000), (1_000, 1_000));
        assert_eq!(jar.amount(), 1_000);
        assert_eq!(jar.fluid(), Some(SOURCE_FLUID_ID));
        assert_eq!(cond.tank.amount(), 1_000);
    }

    #[test]
    fn machine_world_end_to_end_lava_to_source_fluid_chain() {
        let mut w = MachineWorld::new();
        let jar_pos = [0, 64, 0];
        let sl_pos = [0, 65, 0];
        let cond_pos = [1, 65, 0];
        let out_jar_pos = [1, 64, 0];

        assert!(w.ensure(jar_pos, BLOCK_FLUID_JAR));
        assert!(w.ensure(sl_pos, BLOCK_FLUID_SOURCELINK));
        assert!(w.ensure(cond_pos, BLOCK_SOURCE_CONDENSER));
        assert!(w.ensure(out_jar_pos, BLOCK_FLUID_JAR));

        assert_eq!(w.fill_at(jar_pos, "minecraft:lava", 2_000), 2_000);
        // Non-interval tick ignored
        assert!(w.tick_machine(sl_pos, 1, false).is_none());
        // Tick 20 runs sourcelink
        assert_eq!(
            w.tick_machine(sl_pos, 20, false).as_deref(),
            Some("generated 3200 source")
        );
        // Tick 40 runs condenser (draws 1000 source from nearby sourcelink)
        assert_eq!(
            w.tick_machine(cond_pos, 40, false).as_deref(),
            Some("condensed 1000 mB (1000 source spent)")
        );
        // Tick 80 pushes condensed fluid down to out_jar and condenses another 1000 mB
        assert_eq!(
            w.tick_machine(cond_pos, 80, false).as_deref(),
            Some("condensed 1000 mB (1000 source spent)")
        );

        let (jars, sls, conds, mixers, total_source) = w.counts();
        assert_eq!((jars, sls, conds, mixers), (2, 1, 1, 0));
        assert_eq!(total_source, 1_200);
        match w.machines.get(&out_jar_pos) {
            Some(Machine::FluidJar(t)) => {
                assert_eq!(t.fluid(), Some(SOURCE_FLUID_ID));
                assert_eq!(t.amount(), 1_000);
            }
            other => panic!("expected FluidJar, got {other:?}"),
        }
    }

    #[test]
    fn jobs_wixie_stations_and_round_robin_math() {
        assert_eq!(round_robin_quota(64, 4), 16);
        assert_eq!(round_robin_quota(64, 3), 21);
        assert_eq!(round_robin_quota(1, 10), 1);
        assert_eq!(round_robin_quota(0, 4), 0);
        assert_eq!(round_robin_quota(64, 0), 0);

        assert_eq!(StarbyJob::from_item_id("starbunclemania:star_bucket"), Some(StarbyJob::Fluid));
        assert_eq!(
            StarbyJob::Fluid.transfer_config(),
            Some((1_000, 250, "mB"))
        );
        assert_eq!(
            StarbyJob::Energy.transfer_config(),
            Some((100_000, 1_000, "FE"))
        );
        assert_eq!(
            StarbyJob::Gas.transfer_config(),
            Some((1_000, 250, "mB"))
        );
        assert_eq!(StarbyJob::Void.transfer_config(), None);

        assert_eq!(
            WixieStation::from_block_id(BLOCK_COOKING_POT_WIXIE)
                .and_then(|s| s.requires_optional_mod()),
            Some("farmersdelight")
        );
        assert_eq!(
            WixieStation::from_block_id(BLOCK_CRUCIBLE_WIXIE)
                .and_then(|s| s.requires_optional_mod()),
            Some("eidolon_repraised")
        );
        assert_eq!(ALL_BLOCKS.len(), 9);
        assert_eq!(JOB_ITEMS.len(), 11);
        assert_eq!(COSMETIC_ITEMS.len(), 7);
    }

    #[test]
    fn tank_simulate_restriction_and_dual_mixer_edges() {
        let mut t = FluidTank::new(1_000);
        assert_eq!(t.fill("minecraft:water", 0, false), 0);
        assert_eq!(t.fill("minecraft:water", 250, true), 250);
        assert!(t.is_empty());
        assert_eq!(t.fill("minecraft:water", 250, false), 250);
        assert!(t.qualifies_as_potion_jar());
        assert!(!t.accepts("minecraft:lava"));
        assert_eq!(t.fill("minecraft:lava", 500, false), 0);
        assert_eq!(t.drain(100, true).map(|s| s.amount), Some(100));
        assert_eq!(t.amount(), 250);
        assert!((t.fill_fraction() - 0.25).abs() < 1e-6);

        let mut mixer = DualFluidTank::new();
        assert_eq!(mixer.fill("minecraft:lava", 500, false), 0);
        assert_eq!(mixer.fill("water", 1_000, false), 1_000);
        assert_eq!(mixer.fill("milk", 1_000, false), 1_000);
        assert!(mixer.can_craft(true, true));
        assert!(mixer.consume_for_craft(true, true));
        assert!(!mixer.has_water());
        assert!(!mixer.has_milk());
        assert!(!mixer.consume_for_craft(true, false));
    }

    #[test]
    fn rates_optional_fluids_and_non_adjacent_condenser() {
        let rates = FluidSourceRates::with_defaults();
        assert_eq!(rates.ratio("create:chocolate"), Some(0.5));
        assert_eq!(rates.ratio("create:honey"), Some(0.3));
        assert_eq!(rates.ratio("pneumaticcraft:ethanol"), Some(1.6));
        assert_eq!(rates.ratio("sauce:source_fluid"), Some(0.9));
        assert_eq!(rates.ratio("starbunclemania:source_fluid"), Some(0.9));
        assert_eq!(rates.ratio("minecraft:water"), None);

        // Condenser cannot draw from sourcelink farther than Manhattan distance 6
        let mut w = MachineWorld::new();
        assert!(w.ensure([0, 100, 0], BLOCK_FLUID_JAR));
        assert!(w.ensure([0, 101, 0], BLOCK_FLUID_SOURCELINK));
        assert!(w.ensure([10, 101, 0], BLOCK_SOURCE_CONDENSER));
        w.fill_at([0, 100, 0], "minecraft:lava", 2_000);
        assert_eq!(
            w.tick_machine([0, 101, 0], 20, false).as_deref(),
            Some("generated 3200 source")
        );
        assert!(w.tick_machine([10, 101, 0], 40, false).is_none());
        // Within range (Manhattan 6) works
        assert!(w.ensure([6, 101, 0], BLOCK_SOURCE_CONDENSER));
        assert_eq!(
            w.tick_machine([6, 101, 0], 40, false).as_deref(),
            Some("condensed 1000 mB (1000 source spent)")
        );
        assert!(w.tick_machine([99, 100, 99], 0, true).is_none());
    }

    #[test]
    fn direction_and_filter_invalid_edges() {
        assert_eq!(Direction::from_index(6), None);
        assert_eq!(Direction::parse("diagonal"), None);
        let mut f = FluidScrollFilter::new(FluidFilterMode::Allow);
        assert!(!f.add("INVALID ID"));
        for i in 0..MAX_FLUID_FILTERS {
            assert!(f.add(&format!("minecraft:fluid_{i}")));
        }
        assert!(!f.add("minecraft:overflow"));
        assert_eq!(f.fluids().len(), MAX_FLUID_FILTERS);
        assert!(!f.remove("minecraft:missing"));
    }

    #[test]
    fn all_nine_blocks_map_to_machine_state() {
        for bid in ALL_BLOCKS {
            let m = Machine::for_block(bid).unwrap_or_else(|| panic!("no machine for {bid}"));
            assert!(!m.summary().is_empty());
        }
        assert!(Machine::for_block("minecraft:stone").is_none());
    }
}
