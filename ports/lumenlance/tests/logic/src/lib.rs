#[path = "../../../mod/src/rules.rs"]
pub mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    #[test]
    fn capacitor_tiers_match_design_spec() {
        assert_eq!(CapacitorTier::Basic.max_fe_per_tick(), 4_000);
        assert_eq!(CapacitorTier::Basic.buffer_fe(), 80_000);
        assert_eq!(CapacitorTier::Reinforced.max_fe_per_tick(), 40_000);
        assert_eq!(CapacitorTier::Resonant.max_fe_per_tick(), 200_000);
        assert_eq!(CapacitorTier::Hyper.max_fe_per_tick(), 1_000_000);
        assert_eq!(CapacitorTier::Singularity.max_fe_per_tick(), 20_000_000);
        assert_eq!(CapacitorTier::Singularity.buffer_fe(), 400_000_000);
        assert_eq!(CapacitorTier::Singularity.overcharge_cap(), 8.0);
    }

    #[test]
    fn lens_tiers_match_design_spec() {
        assert_eq!(LensTier::Glass.max_radius(), 1);
        assert_eq!(LensTier::Glass.max_length(), 16);
        assert_eq!(LensTier::Emerald.max_radius(), 3);
        assert_eq!(LensTier::Emerald.blast_radius(), 4);
        assert_eq!(LensTier::EndCrystal.max_radius(), 8);
        assert_eq!(LensTier::EndCrystal.max_length(), 64);
        assert_eq!(LensTier::EndCrystal.blast_radius(), 8);
    }

    #[test]
    fn filter_tiers_unlock_correct_modes() {
        assert!(FilterTier::Basic.allows_mode(FiringMode::Channel));
        assert!(FilterTier::Basic.allows_mode(FiringMode::Pulse));
        assert!(!FilterTier::Basic.allows_mode(FiringMode::Projectile));
        assert!(FilterTier::Advanced.allows_mode(FiringMode::Projectile));
        assert_eq!(FilterTier::Advanced.rule_slots(), 9);
        assert_eq!(FilterTier::Arcane.rule_slots(), 27);
    }

    #[test]
    fn beam_cost_brownout_and_overcharge_math() {
        let cfg = BeamConfig::default();
        let c1 = beam_cost(1, 16, &cfg);
        assert!((c1 - 980.0).abs() < 1e-3);
        let c8 = beam_cost(8, 64, &cfg);
        assert!(c8 > 2_000_000.0 && c8 < 2_010_000.0);

        // Brownout shrinks radius until affordable.
        let r = brownout_radius(4, 16, beam_cost(2, 16, &cfg) + 10.0, &cfg);
        assert_eq!(r, 2);
        assert_eq!(brownout_radius(4, 16, 100.0, &cfg), 0);

        // Overcharge capped by capacitor.
        assert_eq!(overcharge_multiplier(1000.0, 10_000.0, 2.5), 2.5);
        assert_eq!(overcharge_multiplier(1000.0, 500.0, 2.5), 1.0);
    }

    #[test]
    fn bolt_and_orbital_cost_scale_cubically() {
        let cfg = BeamConfig::default();
        assert_eq!(bolt_cost(0, &cfg), bolt_cost(1, &cfg));
        assert_eq!(bolt_cost(2, &cfg), 8.0 * bolt_cost(1, &cfg));
        assert!(orbital_cost(4, 10, &cfg) > orbital_cost(2, 10, &cfg));
    }

    #[test]
    fn channel_ramp_and_damage_cap() {
        let cfg = BeamConfig::default();
        assert!((channel_ramp(0, &cfg) - 1.0).abs() < 1e-6);
        assert!((channel_ramp(20, &cfg) - 1.02).abs() < 1e-6);
        assert_eq!(channel_ramp(10_000, &cfg), cfg.channel_max_ramp);
        assert_eq!(hit_damage(1e18, 10.0, &cfg), cfg.max_damage_per_hit);
    }

    #[test]
    fn filter_matching_precedence_tags_mods_and_categories() {
        let mut fs = FilterSettings::preset("miner").unwrap();
        let mut tags = BTreeSet::new();
        tags.insert("c:ores".to_owned());
        assert_eq!(fs.eval_block("minecraft:diamond_ore", &tags), RuleAction::Pass);
        assert_eq!(fs.eval_block("minecraft:obsidian", &BTreeSet::new()), RuleAction::Stop);
        assert_eq!(fs.eval_block("minecraft:stone", &BTreeSet::new()), RuleAction::Destroy);
        assert_eq!(fs.eval_entity("minecraft:player", "$players"), RuleAction::Pass);

        fs.block_rules.push(FilterRule {
            pattern: "@allthemodium".to_owned(),
            action: RuleAction::Stop,
        });
        assert_eq!(
            fs.eval_block("allthemodium:vibranium_ore", &BTreeSet::new()),
            RuleAction::Stop
        );
    }

    #[test]
    fn disc_and_sphere_offsets_sorted_center_outward() {
        let disc = disc_offsets(3);
        assert_eq!(disc[0], (0, 0));
        for w in disc.windows(2) {
            let d0 = w[0].0 * w[0].0 + w[0].1 * w[0].1;
            let d1 = w[1].0 * w[1].0 + w[1].1 * w[1].1;
            assert!(d0 <= d1);
        }
        let sph = sphere_offsets(2);
        assert_eq!(sph[0], [0, 0, 0]);
        assert!(sph.len() > 25);
    }

    #[test]
    fn pulse_state_machine_cycles_idle_charge_burst_cooldown() {
        let cfg = BeamConfig::default();
        let mut p = PulsePhase::Idle;
        assert!(!p.step(true, 1, 8, &cfg));
        assert!(matches!(p, PulsePhase::Charging { .. }));
        let mut fired = 0;
        for _ in 0..80 {
            if p.step(false, 1, 8, &cfg) {
                fired += 1;
            }
        }
        assert_eq!(fired, cfg.pulse_burst_ticks);
        assert_eq!(p, PulsePhase::Idle);
    }

    #[test]
    fn analog_radius_and_comparator_math() {
        assert_eq!(analog_radius(8, 0), 0);
        assert_eq!(analog_radius(8, 15), 8);
        assert_eq!(analog_radius(8, 1), 1);
        assert_eq!(emitter_comparator_output(FiringMode::Channel, false), 1);
        assert_eq!(emitter_comparator_output(FiringMode::Pulse, true), 10);
        assert_eq!(emitter_comparator_output(FiringMode::Projectile, true), 11);
        assert_eq!(uplink_comparator_output(50.0, 100.0), 8);
    }

    #[test]
    fn beam_immune_blocks_include_bedrock_and_barrier() {
        assert!(is_beam_immune("minecraft:bedrock"));
        assert!(is_beam_immune("minecraft:barrier"));
        assert!(!is_beam_immune("minecraft:stone"));
    }

    #[test]
    fn default_face_roles_match_design_doc() {
        let roles = default_face_roles();
        assert_eq!(roles[0], FaceRole::Output);
        assert_eq!(roles[1], FaceRole::Mode);
        assert_eq!(roles[2], FaceRole::Trigger);
        assert_eq!(roles[3], FaceRole::Trigger);
        assert_eq!(roles[4], FaceRole::Trigger);
    }
}
