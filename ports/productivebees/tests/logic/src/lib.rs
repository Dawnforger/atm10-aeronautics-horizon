#[cfg(test)]
#[allow(dead_code)] // tests/logic exercises a focused subset of mod/src/rules.rs
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;
    use rules::{bees, genetics, machines, recipes};

    #[test]
    fn mod_id_and_declared_catalogs_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("BAD_ID"));
        assert_eq!(rules::total_declared_blocks(), 11 * 2 + rules::CORE_BLOCKS.len());
        assert_eq!(rules::total_declared_items(), rules::CORE_ITEMS.len());
        // Every block sound must be a real block id, never a sound-group name.
        for b in rules::CORE_BLOCKS {
            assert!(
                !matches!(
                    b.sounds,
                    "minecraft:metal" | "minecraft:wood" | "minecraft:wool" | "minecraft:grass"
                ),
                "invalid sound group on {}",
                b.path
            );
            assert!(rules::is_valid_id(b.template));
        }
    }

    #[test]
    fn bee_catalog_lookup_and_nests() {
        let d = bees::bee_by_id("diamond").expect("diamond bee");
        assert_eq!(d.primary_color, 0x3ddfe1);
        assert!(d.create_comb && d.selfbreed && !d.draconic);
        assert_eq!(d.genome.endurance, genetics::Endurance::Medium);

        let dr = bees::bee_by_id("productivebees:draconic").expect("draconic bee");
        assert!(dr.draconic && dr.fireproof);
        assert_eq!(dr.genome.temper, genetics::Temper::Aggressive);
        assert_eq!(dr.genome.endurance, genetics::Endurance::Strong);

        assert_eq!(
            bees::comb_id_for_bee("creeper_bee").as_deref(),
            Some("productivebees:honeycomb_powdery")
        );
        assert_eq!(bees::comb_id_for_bee("kamikaz"), None);

        let end_bees = bees::bees_for_nest("productivebees:nests/end_nests");
        assert!(end_bees.iter().any(|b| b.id == "ender"));
    }

    #[test]
    fn genetics_work_conditions_and_breeding() {
        let mut g = genetics::BeeGenome::default();
        assert!(g.can_work(false, false, false));
        assert!(!g.can_work(true, false, false)); // diurnal
        assert!(!g.can_work(false, true, false)); // no rain tolerance

        g.behavior = genetics::Behavior::Nocturnal;
        assert!(g.can_work(true, false, false));
        assert!(!g.can_work(false, false, false));

        g.behavior = genetics::Behavior::Metaturnal;
        g.weather_tolerance = genetics::WeatherTolerance::Any;
        assert!(g.can_work(true, true, true));

        let g2 = genetics::BeeGenome {
            productivity: genetics::Productivity::VeryHigh,
            endurance: genetics::Endurance::Strong,
            temper: genetics::Temper::Passive,
            behavior: genetics::Behavior::Diurnal,
            weather_tolerance: genetics::WeatherTolerance::Rain,
        };
        let mut saw_metaturnal = false;
        let diurnal = genetics::BeeGenome::default();
        let nocturnal = genetics::BeeGenome {
            behavior: genetics::Behavior::Nocturnal,
            ..genetics::BeeGenome::default()
        };
        for seed in 0..200u64 {
            let child = diurnal.breed(nocturnal, seed << 8);
            if child.behavior == genetics::Behavior::Metaturnal {
                saw_metaturnal = true;
                break;
            }
        }
        assert!(saw_metaturnal);
        assert_eq!(g2.productivity.comb_bonus(), 3);
        assert_eq!(g2.endurance.health_modifier(), 10.0);
        assert!(!g2.temper.stings_on_anger());
    }

    #[test]
    fn gene_sample_combine_and_apply() {
        let a = genetics::GeneSample::new("productivity", "productivity.very_high", 60);
        let b = genetics::GeneSample::new("productivity", "productivity.very_high", 55);
        let c = genetics::GeneSample::new("productivity", "productivity.high", 30);
        assert_eq!(a.combine(&c), None);
        let merged = a.combine(&b).unwrap();
        assert_eq!(merged.purity, 100);

        let mut genome = genetics::BeeGenome::default();
        assert!(genome.apply_gene(genetics::GeneAttribute::Productivity, "productivity.very_high"));
        assert_eq!(genome.productivity, genetics::Productivity::VeryHigh);
        assert!(genetics::describe_gene("behavior", "metaturnal").unwrap().contains("night=true"));
    }

    #[test]
    fn hive_upgrade_math_matches_productive_bees() {
        use machines::UpgradeKind::*;
        // 4800 * (1 - 0.15 * 2) = 3360
        assert_eq!(machines::hive_time_in_hive(4800, &[Time, Time]), 3360);
        // Time2 counts as 2x Time
        assert_eq!(machines::hive_time_in_hive(4800, &[Time2]), 3360);
        // Clamp >= 20 ticks
        assert_eq!(machines::hive_time_in_hive(100, &[Time2, Time2, Time2, Time2]), 20);

        assert!((machines::hive_productivity_multiplier(&[ProductivityAlpha]) - 1.2).abs() < 1e-9);
        assert!((machines::hive_productivity_multiplier(&[ProductivityBeta]) - 1.5).abs() < 1e-9);
        assert!((machines::hive_productivity_multiplier(&[ProductivityGamma]) - 2.0).abs() < 1e-9);
        assert!((machines::hive_productivity_multiplier(&[ProductivityOmega]) - 2.6).abs() < 1e-9);
        assert!(!machines::hive_has_simulator(&[ProductivityBeta]));
        assert!(machines::hive_has_simulator(&[ProductivityGamma]));
        assert!(machines::hive_is_block_mode(&[ProductivityOmega]));
        assert_eq!(machines::hive_capacity(false), 3);
        assert_eq!(machines::hive_capacity(true), 5);
    }

    #[test]
    fn hive_cycle_and_dragon_egg_hive() {
        let mut hive = machines::HiveState::new(true, true);
        hive.install_upgrade(machines::UpgradeKind::ProductivityOmega);
        hive.install_upgrade(machines::UpgradeKind::Time2);
        hive.add_bee(machines::BeeOccupant::new("draconic", genetics::BeeGenome::default()));
        let out = hive.tick(3360, false, false, false, 42);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].comb_count, 2); // floor(1 * 2.6) = 2
        assert!(out[0].as_block);
        assert!(out[0].produced_dragon_breath);
        assert_eq!(hive.honey_level, 1);
    }

    #[test]
    fn centrifuge_and_upgrades() {
        use machines::{CentrifugeState, CentrifugeTier, UpgradeKind::*};
        assert_eq!(machines::centrifuge_processing_time(CentrifugeTier::Standard, &[]), 300);
        assert_eq!(machines::centrifuge_processing_time(CentrifugeTier::Powered, &[]), 100);
        assert_eq!(machines::centrifuge_processing_time(CentrifugeTier::Powered, &[Time2]), 70);
        assert_eq!(machines::centrifuge_batch_size(&[ProductivityAlpha, ProductivityBeta]), 13);
        assert!((machines::centrifuge_output_chance(0.2, &[Stability, Stability]) - 0.5).abs() < 1e-9);

        let mut c = CentrifugeState::new(CentrifugeTier::Powered);
        c.input_count = 5;
        c.energy_fe = 10_000;
        c.upgrades.push(ProductivityAlpha); // batch 5
        assert_eq!(c.tick(50), 0);
        assert_eq!(c.tick(50), 5);
        assert_eq!(c.input_count, 0);
        assert_eq!(c.honey_mb, 250);
    }

    #[test]
    fn incubator_breeding_chamber_and_generator() {
        let mut inc = machines::IncubatorState {
            has_baby_bee: true,
            treats: 20,
            energy_fe: 50_000,
            ..Default::default()
        };
        assert!(!inc.tick(3599));
        assert!(inc.tick(1));
        assert_eq!(inc.treats, 0);
        assert!(!inc.has_baby_bee);

        let mut bc = machines::BreedingChamberState {
            parent1: Some("ender".into()),
            parent2: Some("lapis".into()),
            treats: 1,
            empty_cages: 1,
            energy_fe: 400_000,
            ..Default::default()
        };
        assert!(bc.tick(6000));
        assert_eq!(bc.treats, 0);
        assert_eq!(bc.empty_cages, 0);

        let mut generator = machines::HoneyGeneratorState {
            honey_mb: 1000,
            ..Default::default()
        };
        let fe = generator.tick(10);
        assert_eq!(fe, 600);
        assert_eq!(generator.honey_mb, 980);
    }

    #[test]
    fn bee_bomb_and_catcher_radius() {
        let mut bomb = machines::BeeBombState::default();
        for i in 0..10 {
            assert!(bomb.add_bee(format!("bee_{i}")));
        }
        assert!(!bomb.add_bee("overflow"));
        assert_eq!(bomb.detonate().len(), 10);
        assert_eq!(machines::catcher_radius(&[machines::UpgradeKind::Range, machines::UpgradeKind::Range]), 6);
    }

    #[test]
    fn centrifuge_and_breeding_recipe_lookups() {
        let dia = recipes::lookup_centrifuge("productivebees:honeycomb_diamond").unwrap();
        assert_eq!(dia.outputs[0].item, "minecraft:diamond");
        assert!((dia.outputs[0].chance - 0.20).abs() < 1e-9);

        let netherite = recipes::lookup_centrifuge("netherite").unwrap();
        assert_eq!(netherite.outputs[0].item, "minecraft:netherite_scrap");
        assert!((netherite.outputs[0].chance - 0.10).abs() < 1e-9);

        let breed = recipes::lookup_breeding("lapis", "ender");
        assert_eq!(breed.len(), 1);
        assert_eq!(breed[0].offspring, "diamond");

        let conv = recipes::lookup_conversion("diamond", "minecraft:netherite_ingot").unwrap();
        assert_eq!(conv.result, "netherite");
    }

    #[test]
    fn command_formatters_and_classifiers() {
        assert!(rules::is_advanced_hive("productivebees:advanced_oak_beehive"));
        assert!(rules::is_advanced_hive("dragon_egg_hive"));
        assert!(rules::is_expansion_box("expansion_box_cherry"));
        assert!(rules::is_solitary_nest("obsidian_nest"));
        assert!(rules::format_info().contains("Productive Bees"));
        assert!(rules::format_centrifuge_recipe("iron").contains("minecraft:raw_iron"));
        assert!(rules::format_breeding_recipe("diamond", "slimy").contains("emerald"));
        assert!(rules::format_hive_calc(2, 4).contains("3360t"));
    }
}
