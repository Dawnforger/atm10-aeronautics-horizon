#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_total_items_exact() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        let items = all_items();
        assert_eq!(items.len(), TOTAL_ITEMS);
        assert_eq!(items.len(), 105);

        let mut seen = std::collections::HashSet::new();
        for item in items {
            let id = item.full_id();
            assert!(is_valid_id(&id), "invalid id: {id}");
            assert!(seen.insert(id.clone()), "duplicate id: {id}");
            assert_eq!(ElemancyItem::from_id(&id), Some(item), "roundtrip failed for {id}");
        }
    }

    #[test]
    fn armor_tier_material_stats_match_aamaterials() {
        assert_eq!(ArmorTier::Light.durability_multiplier(), 30);
        assert_eq!(ArmorTier::Medium.durability_multiplier(), 35);
        assert_eq!(ArmorTier::Heavy.durability_multiplier(), 50);

        assert_eq!(ArmorTier::Light.enchantability(), 50);
        assert_eq!(ArmorTier::Medium.enchantability(), 40);
        assert_eq!(ArmorTier::Heavy.enchantability(), 30);

        assert_eq!(ArmorTier::Light.full_set_protection(), 15);
        assert_eq!(ArmorTier::Medium.full_set_protection(), 20);
        assert_eq!(ArmorTier::Heavy.full_set_protection(), 25);

        assert_eq!(ArmorTier::Light.knockback_resistance(true), 0.0);
        assert_eq!(ArmorTier::Medium.knockback_resistance(false), 0.025);
        assert_eq!(ArmorTier::Medium.knockback_resistance(true), 0.05);
        assert_eq!(ArmorTier::Heavy.knockback_resistance(false), 0.05);
        assert_eq!(ArmorTier::Heavy.knockback_resistance(true), 0.10);
        // Upstream AAMaterials.java explicitly sets heavy_elemancer KB res to 0.05f.
        assert_eq!(
            ArmorTier::Heavy.knockback_resistance_for(ElemancySchool::Elemancer),
            0.05
        );
        assert_eq!(
            ArmorTier::Heavy.knockback_resistance_for(ElemancySchool::Lava),
            0.10
        );
        assert_eq!(
            ArmorTier::Heavy.knockback_resistance_for(ElemancySchool::Tempest),
            0.05
        );
        assert_eq!(
            ArmorTier::Medium.knockback_resistance_for(ElemancySchool::Elemancer),
            0.05
        );
        assert_eq!(
            ElemancySchool::Elemancer.equip_sound(),
            "minecraft:block.amethyst_block.resonate"
        );
        assert_eq!(
            ElemancySchool::Tempest.equip_sound(),
            "minecraft:entity.lightning_bolt.thunder"
        );

        assert_eq!(ArmorTier::Light.toughness(), 1.0);
        assert_eq!(ArmorTier::Medium.toughness(), 2.0);
        assert_eq!(ArmorTier::Heavy.toughness(), 4.0);
        assert_eq!(ElemancyItem::armor_min_tier(), 2);

        let full_elemancer_heavy = total_armor_elemental_stats(ArmorSlot::ALL.iter().map(|&slot| {
            ElemancyItem {
                school: ElemancySchool::Elemancer,
                kind: ItemKind::Armor { tier: ArmorTier::Heavy, slot },
            }
        }));
        assert_eq!(full_elemancer_heavy.defense_for(BaseElement::Fire), 300.0);

        let fx_check = EnvEffect::DolphinsGrace { duration_ticks: 200, amplifier: 1 };
        assert_eq!(fx_check.vanilla_effect_id(), "minecraft:dolphins_grace");
        assert_eq!(fx_check.duration_ticks(), 200);
        assert_eq!(fx_check.amplifier(), 1);

        assert_eq!(
            ElemancyItem::from_id("ars_elemancy:elemancer_chestplate").unwrap().armor_durability(),
            Some(16 * 50)
        );
        assert_eq!(
            ElemancyItem::from_id("ars_elemancy:tempest_hood").unwrap().armor_durability(),
            Some(11 * 30)
        );
        assert_eq!(
            ElemancyItem::from_id("ars_elemancy:lava_robes").unwrap().armor_durability(),
            Some(16 * 35)
        );
    }

    #[test]
    fn weakness_cycle_and_vapor_overlap() {
        assert_eq!(BaseElement::Fire.weakness(), BaseElement::Water);
        assert_eq!(BaseElement::Water.weakness(), BaseElement::Air);
        assert_eq!(BaseElement::Earth.weakness(), BaseElement::Fire);
        assert_eq!(BaseElement::Air.weakness(), BaseElement::Earth);

        // Vapor = Fire + Water: Fire (+12.5 F, -25 W) + Water (+12.5 W, -25 A)
        let vapor_l = armor_elemental_modifiers(ElemancySchool::Vapor, ArmorTier::Light);
        assert_eq!(vapor_l.defense_for(BaseElement::Fire), 12.5);
        assert_eq!(vapor_l.defense_for(BaseElement::Water), -12.5);
        assert_eq!(vapor_l.defense_for(BaseElement::Air), -25.0);
        assert_eq!(vapor_l.defense_for(BaseElement::Earth), 0.0);

        // Heavy dual grants positive +25.0 defense even to weakness schools
        let cinder_h = armor_elemental_modifiers(ElemancySchool::Cinder, ArmorTier::Heavy);
        assert_eq!(cinder_h.defense_for(BaseElement::Fire), 50.0);
        assert_eq!(cinder_h.defense_for(BaseElement::Air), 50.0);
        assert_eq!(cinder_h.defense_for(BaseElement::Water), 25.0);
        assert_eq!(cinder_h.defense_for(BaseElement::Earth), 25.0);

        // Quad elemancer has no weaknesses
        let quad_h = armor_elemental_modifiers(ElemancySchool::Elemancer, ArmorTier::Heavy);
        for elem in BaseElement::ALL {
            assert_eq!(quad_h.defense_for(elem), 75.0);
            assert_eq!(quad_h.power_for(elem), 0.5);
        }
    }

    #[test]
    fn damage_classification_and_mitigation_bounds() {
        assert_eq!(classify_damage_type("minecraft:lava"), Some(BaseElement::Fire));
        assert_eq!(classify_damage_type("minecraft:drown"), Some(BaseElement::Water));
        assert_eq!(classify_damage_type("minecraft:lightning_bolt"), Some(BaseElement::Air));
        assert_eq!(classify_damage_type("minecraft:falling_anvil"), Some(BaseElement::Earth));
        assert_eq!(classify_damage_type("minecraft:generic"), None);

        let high_def = ElementalStats { defense: [1000.0; 4], power: [0.0; 4] };
        assert!((mitigate_elemental_damage(10.0, BaseElement::Fire, high_def) - 2.0).abs() < 1e-4);

        let huge_weak = ElementalStats { defense: [-500.0; 4], power: [0.0; 4] };
        assert!((mitigate_elemental_damage(10.0, BaseElement::Water, huge_weak) - 15.0).abs() < 1e-4);
    }

    #[test]
    fn focus_environmental_effects_and_discounts() {
        let cfg = Config::default();
        assert_eq!(focus_discount(ElemancySchool::Tempest, BaseElement::Water, &cfg), 0.25);
        assert_eq!(focus_discount(ElemancySchool::Tempest, BaseElement::Fire, &cfg), 0.0);
        assert_eq!(focus_amplification(ElemancySchool::Elemancer, BaseElement::Earth, &cfg), 2.0);
        assert_eq!(focus_knockback_resistance(ElemancySchool::Mire), 0.2);
        assert_eq!(focus_knockback_resistance(ElemancySchool::Cinder), 0.0);

        let fire_env = EnvironmentalState { on_fire: true, ..Default::default() };
        let fx = focus_environmental_effects(ElemancySchool::Lava, fire_env, &cfg);
        assert_eq!(fx, vec![EnvEffect::SpellDamage { duration_ticks: 200, amplifier: 1 }]);

        let swim_env = EnvironmentalState {
            in_water_or_rain: true,
            is_swimming: true,
            ..Default::default()
        };
        let fx = focus_environmental_effects(ElemancySchool::Tempest, swim_env, &cfg);
        assert_eq!(
            fx,
            vec![
                EnvEffect::DolphinsGrace { duration_ticks: 200, amplifier: 1 },
                EnvEffect::ManaRegen { duration_ticks: 120, amplifier: 1 },
            ]
        );

        let deep_env = EnvironmentalState { pos_y: -16.0, ..Default::default() };
        let fx = focus_environmental_effects(ElemancySchool::Silt, deep_env, &cfg);
        assert_eq!(fx, vec![EnvEffect::ManaRegen { duration_ticks: 120, amplifier: 0 }]);

        let high_env = EnvironmentalState { pos_y: 220.0, ..Default::default() };
        let fx = focus_environmental_effects(ElemancySchool::Silt, high_env, &cfg);
        assert_eq!(fx, vec![EnvEffect::ManaRegen { duration_ticks: 120, amplifier: 0 }]);

        let mut no_regen = Config::default();
        no_regen.enable_regen_bonus = false;
        assert!(focus_environmental_effects(ElemancySchool::Silt, deep_env, &no_regen).is_empty());
    }

    #[test]
    fn bangle_modifiers_match_upstream() {
        let cold = bangle_modifiers(ElemancySchool::Lava, 0.5);
        assert_eq!(cold.movement_speed, 0.0);
        assert_eq!(cold.knockback_resistance, 0.3);

        let hot = bangle_modifiers(ElemancySchool::Lava, 2.0);
        assert!((hot.movement_speed - 0.035).abs() < 1e-6);

        let quad = bangle_modifiers(ElemancySchool::Elemancer, 2.0);
        assert!((quad.movement_speed - 0.095).abs() < 1e-6);
        assert!((quad.attack_knockback - 1.2).abs() < 1e-6);
        assert!((quad.knockback_resistance - 0.3).abs() < 1e-6);
        assert!((quad.swim_speed - 0.5).abs() < 1e-6);

        let wet_tempest = bangle_modifiers_with_env(ElemancySchool::Tempest, 0.8, true);
        assert!((wet_tempest.movement_speed - 0.095).abs() < 1e-6);
        assert!((wet_tempest.swim_speed - 0.5).abs() < 1e-6);

        let quad_hot_wet = bangle_modifiers_with_env(ElemancySchool::Elemancer, 2.0, true);
        assert!((quad_hot_wet.movement_speed - 0.13).abs() < 1e-6);
    }

    #[test]
    fn damage_edge_cases_and_quad_focus_combined_env() {
        let cfg = Config::default();
        let full_def = ElementalStats { defense: [100.0; 4], power: [0.0; 4] };
        assert_eq!(mitigate_elemental_damage(0.0, BaseElement::Fire, full_def), 0.0);
        assert_eq!(mitigate_elemental_damage(-5.0, BaseElement::Fire, full_def), 0.0);
        assert_eq!(mitigate_elemental_damage(f32::NAN, BaseElement::Fire, full_def), 0.0);
        assert!(mitigate_elemental_damage(f32::INFINITY, BaseElement::Fire, full_def).is_infinite());
        assert_eq!(classify_damage_type("ars_nouveau:spell_frost"), Some(BaseElement::Water));
        assert_eq!(classify_damage_type("sauce:shock_burst"), Some(BaseElement::Air));
        assert_eq!(classify_damage_type("ars_elemancy:crush_stone"), Some(BaseElement::Earth));
        assert_eq!(classify_damage_type("ars_elemancy:flame_wave"), Some(BaseElement::Fire));

        let shocked = EnvironmentalState { is_shocked: true, ..Default::default() };
        assert_eq!(
            focus_environmental_effects(ElemancySchool::Cinder, shocked, &cfg),
            vec![
                EnvEffect::ManaRegen { duration_ticks: 60, amplifier: 1 },
                EnvEffect::SpellDamage { duration_ticks: 60, amplifier: 1 },
            ]
        );

        let extreme = EnvironmentalState {
            on_fire: true,
            in_water_or_rain: true,
            is_swimming: true,
            is_shocked: true,
            pos_y: -10.0,
            ..Default::default()
        };
        let fx = focus_environmental_effects(ElemancySchool::Elemancer, extreme, &cfg);
        assert_eq!(fx.len(), 6);
    }

    #[test]
    fn mana_pool_refresh_tick_and_spend() {
        let cfg = Config::default();
        let mut m = PlayerManaState::default();
        m.refresh(4, Some(1), &cfg);
        assert_eq!(m.max, 500.0);
        assert_eq!(m.regen_per_second, 10.0 + 16.0 + 10.0);

        let spent = m.spend(100.0, 0.25).unwrap();
        assert_eq!(spent, 75.0);
        assert_eq!(m.current, 25.0);

        m.tick_second();
        assert_eq!(m.current, 61.0);

        assert!(matches!(m.spend(200.0, 0.0), Err(ManaError::Insufficient { .. })));
    }

    #[test]
    fn command_parser_and_perk_slots() {
        assert_eq!(parse_command(&["ars_elemancy"], None, None), CommandAction::Info);
        assert_eq!(
            parse_command(&["ars_elemancy", "give"], Some("tempest"), Some("heavy")),
            CommandAction::GiveSet {
                school: ElemancySchool::Tempest,
                tier: ArmorTier::Heavy
            }
        );
        assert_eq!(
            parse_command(&["ars_elemancy", "give"], Some("lava"), Some("focus")),
            CommandAction::GiveSingle {
                school: ElemancySchool::Lava,
                kind: "focus"
            }
        );
        assert!(matches!(
            parse_command(&["ars_elemancy", "give"], Some("bogus"), Some("heavy")),
            CommandAction::Invalid(_)
        ));
        assert_eq!(perk_slots(false, false), [1, 2, 3]);
        assert_eq!(perk_slots(false, true), [2, 3, 4]);
        assert_eq!(perk_slots(true, true), [3, 4, 5]);
    }

    #[test]
    fn tooltips_describe_all_item_kinds() {
        let cfg = Config::default();
        for kind in [
            ItemKind::Essence,
            ItemKind::Focus,
            ItemKind::Bangle,
            ItemKind::Armor { tier: ArmorTier::Medium, slot: ArmorSlot::Chest },
        ] {
            let lines = item_tooltip_lines(ElemancyItem { school: ElemancySchool::Mire, kind }, &cfg);
            assert!(!lines.is_empty());
            assert!(lines[0].text.contains("Mire"));
        }
    }
}
