#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::HashMap;

    #[test]
    fn mod_id_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id("forbidden_arcanus:eternal_stella"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad:ID"));
        assert!(!is_valid_id("has space"));
    }

    #[test]
    fn deterministic_rng_reproducible_and_bounded() {
        let mut a = DeterministicRng::new(42);
        let mut b = DeterministicRng::new(42);
        let mut z = DeterministicRng::new(0);
        assert_ne!(z.next_u64(), 0);
        for _ in 0..100 {
            let va = a.next_unit_f64();
            let vb = b.next_unit_f64();
            assert_eq!(va, vb);
            assert!((0.0..1.0).contains(&va));
        }
        assert!(!a.roll(0.0));
        assert!(a.roll(1.0));
    }

    #[test]
    fn essence_pool_clamps_covers_and_subtracts() {
        let mut pool = EssencePool::ZERO;
        assert_eq!(pool.add_clamped(EssenceType::Aureal, 800, 1000), 800);
        assert_eq!(pool.add_clamped(EssenceType::Aureal, 500, 1000), 200);
        assert_eq!(pool.aureal, 1000);
        pool.set(EssenceType::Blood, 5000);
        pool.set(EssenceType::Souls, 10);
        let cost = EssencePool::new(500, 10, 4000, 0);
        assert!(pool.covers(cost));
        assert!(pool.subtract(cost));
        assert_eq!(pool, EssencePool::new(500, 0, 1000, 0));
        assert!(!pool.subtract(EssencePool::new(600, 0, 0, 0)));
        assert_eq!(EssenceType::parse("xp"), Some(EssenceType::Experience));
        assert_eq!(EssenceType::parse("soul"), Some(EssenceType::Souls));
    }

    #[test]
    fn player_aureal_corruption_and_wardstone() {
        let mut pa = PlayerAureal::default();
        assert_eq!(pa.aureal, 100);
        assert!(pa.spend_aureal(60));
        assert!(!pa.spend_aureal(50));
        assert_eq!(pa.aureal, 40);
        pa.passive_tick();
        assert_eq!(pa.aureal, 41);

        pa.add_corruption(30);
        assert_eq!(pa.corruption_stage(), 1);
        pa.wardstone_active = true;
        pa.add_corruption(40); // halved to +20
        assert_eq!(pa.corruption, 50);
        assert_eq!(pa.corruption_stage(), 2);
        pa.passive_tick(); // wardstone reduces corruption to 49, then recovers +1 aureal
        assert_eq!(pa.corruption, 49);
        assert_eq!(pa.aureal, 42);
        pa.add_corruption(100);
        assert_eq!(pa.corruption, 99);
        assert_eq!(pa.corruption_stage(), 3);
    }

    #[test]
    fn aureal_tank_combine_and_fill_stages() {
        let a = AurealTank::new(50, 100);
        let b = AurealTank::new(200, 500);
        let c = a.combine(b);
        assert_eq!(c.amount, 250);
        assert_eq!(c.capacity, 600);
        assert!(!c.is_max_tier());

        let maxed = AurealTank::new(2500, 2500).combine(AurealTank::new(1000, 1000));
        assert_eq!(maxed.capacity, AUREAL_TANK_MAX_CAPACITY);
        assert_eq!(maxed.amount, AUREAL_TANK_MAX_CAPACITY);
        assert!(maxed.is_max_tier());

        assert_eq!(AurealTank::new(0, 100).fill_stage(), 0);
        assert_eq!(AurealTank::new(30, 100).fill_stage(), 1);
        assert_eq!(AurealTank::new(70, 100).fill_stage(), 2);
        assert_eq!(AurealTank::new(100, 100).fill_stage(), 3);
    }

    #[test]
    fn blood_test_tube_and_mob_yields() {
        let mut tube = BloodTestTube::new(0);
        assert_eq!(tube.fill_stage(), 0);
        assert_eq!(tube.add(mob_blood_yield("minecraft:ender_dragon")), 500);
        assert_eq!(tube.add(mob_blood_yield("minecraft:armor_stand")), 0);
        assert_eq!(tube.drain_up_to(200), 200);
        assert_eq!(tube.blood, 300);
        assert_eq!(tube.add(5000), 2700);
        assert_eq!(tube.blood, BLOOD_TEST_TUBE_MAX);
        assert_eq!(tube.fill_stage(), 5);
    }

    #[test]
    fn soul_extractor_distribution_and_soulless_rejection() {
        let mut rng = DeterministicRng::new(7);
        assert!(soul_extractor_result("forbidden_arcanus:soulless_sand", &mut rng).is_none());
        assert!(soul_extractor_result("minecraft:stone", &mut rng).is_none());
        let (mut s, mut c, mut e) = (0, 0, 0);
        for _ in 0..500 {
            match soul_extractor_result("minecraft:soul_sand", &mut rng).unwrap() {
                SoulKind::Soul => s += 1,
                SoulKind::CorruptSoul => c += 1,
                SoulKind::EnchantedSoul => e += 1,
            }
        }
        assert!(s > c && c > e && e > 0);
        assert_eq!(SoulKind::Soul.forge_essence_value(), 1);
        assert_eq!(SoulKind::CorruptSoul.forge_essence_value(), 2);
        assert_eq!(SoulKind::EnchantedSoul.forge_essence_value(), 5);
    }

    #[test]
    fn forge_tiers_and_enhancer_discounts_match_jar() {
        assert_eq!(ForgeTier::One.max_essences(), EssencePool::new(1000, 10, 10000, 900));
        assert_eq!(ForgeTier::Two.max_essences(), EssencePool::new(3000, 50, 15000, 1350));
        assert_eq!(ForgeTier::Three.max_essences(), EssencePool::new(5000, 100, 30000, 2500));
        assert_eq!(ForgeTier::Four.max_essences(), EssencePool::new(10000, 500, 50000, 5000));
        assert_eq!(ForgeTier::Five.max_essences(), EssencePool::new(20000, 1000, 100000, 7500));
        assert_eq!(ForgeTier::from_u8(6), None);

        let base = EssencePool::new(1000, 20, 4000, 200);
        let day = apply_enhancer_discounts(base, &[Enhancer::ArtisanRelic, Enhancer::CrescentMoon, Enhancer::CrimsonStone], 6000);
        assert_eq!(day, EssencePool::new(900, 10, 4000, 150));

        let night = apply_enhancer_discounts(base, &[Enhancer::CrescentMoon], 15000);
        assert_eq!(night.aureal, 990);

        let free = apply_enhancer_discounts(base, &[Enhancer::SoulCrimsonStone], 6000);
        assert_eq!(free, EssencePool::ZERO);
        assert_eq!(Enhancer::CrimsonStone.soul_duration_multiplier(), 1.3);
    }

    #[test]
    fn all_22_rituals_present_and_state_machine_upgrades_and_creates() {
        assert_eq!(RITUALS.len(), 22);
        assert!(find_ritual("upgrade_tier_2").is_some());
        assert!(find_ritual("upgrade_tier_5").is_some());
        assert!(find_ritual("soul_binding_crystal").is_some());
        assert!(find_ritual("tyr_chestplate").is_some());

        // Exact tier enforcement for upgrade_tier_2
        let mut f = ForgeState::new(ForgeTier::One);
        f.essences = ForgeTier::One.max_essences();
        f.main_item = Some("forbidden_arcanus:edelwood_planks".into());
        let peds = vec![
            "forbidden_arcanus:arcane_crystal".into(),
            "forbidden_arcanus:arcane_crystal".into(),
            "forbidden_arcanus:arcane_crystal".into(),
            "forbidden_arcanus:arcane_crystal".into(),
            "forbidden_arcanus:spawner_scrap".into(),
            "forbidden_arcanus:spawner_scrap".into(),
            "forbidden_arcanus:spawner_scrap".into(),
            "forbidden_arcanus:spawner_scrap".into(),
        ];
        assert_eq!(f.try_start_ritual(&peds, 6000).map(|r| r.id), Some("upgrade_tier_2"));
        assert!(f.try_start_ritual(&peds, 6000).is_none()); // already active
        let mut finished = None;
        for _ in 0..RITUAL_LIGHTNING_THRESHOLD {
            finished = f.tick().or(finished);
        }
        assert_eq!(finished, Some(RitualResult::UpgradeTier { target_tier: ForgeTier::Two }));
        assert_eq!(f.tier, ForgeTier::Two);

        // Enhancer-gated ritual requires Elementarium
        let mut f3 = ForgeState::new(ForgeTier::Three);
        f3.essences = ForgeTier::Three.max_essences();
        f3.main_item = Some("minecraft:heart_of_the_sea".into());
        let sea_peds = vec![
            "minecraft:prismarine_shard".into(),
            "minecraft:prismarine_shard".into(),
            "minecraft:turtle_scute".into(),
            "minecraft:turtle_scute".into(),
            "minecraft:lapis_lazuli".into(),
            "minecraft:lapis_lazuli".into(),
        ];
        assert!(f3.match_ritual(&sea_peds, 6000).is_none());
        f3.enhancers.push(Enhancer::Elementarium);
        assert_eq!(f3.match_ritual(&sea_peds, 6000).map(|(r, _)| r.id), Some("sea_prism"));
    }

    #[test]
    fn multiblock_patterns_resolve_with_mundabitur() {
        let mut world: HashMap<[i32; 3], String> = HashMap::new();
        let center = [0, 64, 0];
        world.insert(center, "minecraft:smithing_table".into());
        for (rz, row) in HEPHAESTUS_BASE_PATTERN.iter().enumerate() {
            for (rx, &sym) in row.as_bytes().iter().enumerate() {
                if let Some(b) = hephaestus_symbol_block(sym) {
                    world.insert([rx as i32 - 4, 63, rz as i32 - 4], b.into());
                }
            }
        }
        assert_eq!(
            resolve_mundabitur(center, |p| world.get(&p).cloned().unwrap_or_else(|| "minecraft:air".into())),
            Some(MundabiturAction::CreateHephaestusForge)
        );

        // Arcane Crystal Obelisk clicked from top block
        world.clear();
        world.insert([5, 60, 5], "forbidden_arcanus:arcane_polished_darkstone".into());
        world.insert([5, 61, 5], "forbidden_arcanus:arcane_crystal_block".into());
        world.insert([5, 62, 5], "forbidden_arcanus:arcane_crystal_block".into());
        assert_eq!(
            resolve_mundabitur([5, 62, 5], |p| world.get(&p).cloned().unwrap_or_else(|| "minecraft:air".into())),
            Some(MundabiturAction::CreateObelisk { base_pos: [5, 60, 5] })
        );

        // Clibano 3x3x3 pattern
        world.clear();
        let core = [10, 70, 10];
        for (ly, layer) in CLIBANO_BASE_LAYERS.iter().enumerate() {
            for (rz, row) in layer.iter().enumerate() {
                for (rx, &sym) in row.as_bytes().iter().enumerate() {
                    if let Some(b) = clibano_symbol_block(sym) {
                        world.insert([core[0] + rx as i32 - 1, core[1] + ly as i32 - 2, core[2] + rz as i32 - 1], b.into());
                    }
                }
            }
        }
        assert_eq!(
            resolve_mundabitur(core, |p| world.get(&p).cloned().unwrap_or_else(|| "minecraft:air".into())),
            Some(MundabiturAction::CreateClibano { core_pos: core })
        );
    }

    #[test]
    fn clibano_recipes_fire_types_and_residues_match_jar() {
        assert_eq!(CLIBANO_RECIPES.len(), 15);
        assert_eq!(ResidueType::ALL.len(), 11);

        // Exact jar values for arcane_crystal_dust_from_clibano_combustion
        let dust = match_clibano_recipe("forbidden_arcanus:arcane_crystal", None, None).unwrap();
        assert_eq!(dust.cooking_time, 80);
        assert_eq!(dust.experience, 0.4);
        assert_eq!(dust.residue_chance, 0.1);

        // Dual input requires Artisan Relic and is order independent
        assert!(match_clibano_recipe("minecraft:raw_iron", Some("minecraft:obsidian"), None).is_none());
        let obs = match_clibano_recipe("minecraft:obsidian", Some("minecraft:raw_iron"), Some(Enhancer::ArtisanRelic)).unwrap();
        assert_eq!(obs.result_item, "forbidden_arcanus:obsidiansteel_ingot");

        // Fire speeds & light levels
        assert_eq!(ClibanoFireType::Fire.light_level(), 13);
        assert_eq!(ClibanoFireType::SoulFire.light_level(), 9);
        assert_eq!(ClibanoFireType::EnchantedFire.light_level(), 14);
        assert_eq!(clibano_fire_upgrade("forbidden_arcanus:soul"), Some(ClibanoFireType::SoulFire));
        assert_eq!(clibano_fire_upgrade("forbidden_arcanus:enchanted_soul"), Some(ClibanoFireType::EnchantedFire));

        let mut c = ClibanoState::new(99);
        c.fire_type = ClibanoFireType::EnchantedFire;
        assert_eq!(c.effective_cooking_time(dust), 32); // 80 / 2.5
        c.fuel_ticks = 100;
        let mut out = None;
        for _ in 0..32 {
            out = c.tick_smelt("forbidden_arcanus:arcane_crystal", None).or(out);
        }
        assert_eq!(out.map(|(id, n, _)| (id, n)), Some(("forbidden_arcanus:arcane_crystal_dust", 1)));

        let mut storage = ResidueStorage::default();
        storage.add(ResidueType::Deorum, 2);
        storage.add(ResidueType::Diamond, 10);
        assert_eq!(
            storage.combine_all(),
            vec![
                ("forbidden_arcanus:deorum_nugget", 4),
                ("minecraft:diamond_block", 1),
            ]
        );
        assert_eq!(storage.get(ResidueType::Diamond), 1);
        assert_eq!(storage.get(ResidueType::Deorum), 0);
    }

    #[test]
    fn item_modifiers_and_fiery_auto_smelt_match_jar() {
        assert_eq!(ItemModifier::ALL.len(), 6);
        assert!(ItemModifier::Demolishing.applies_to("minecraft:diamond_pickaxe"));
        assert!(ItemModifier::Demolishing.applies_to("minecraft:netherite_shovel"));
        assert!(ItemModifier::Demolishing.applies_to("minecraft:iron_axe"));
        assert!(ItemModifier::Fiery.applies_to("minecraft:iron_hoe"));
        assert!(!ItemModifier::Fiery.applies_to("minecraft:iron_helmet"));
        assert!(ItemModifier::Aquatic.applies_to("minecraft:netherite_helmet"));
        assert!(ItemModifier::Magnetized.applies_to("minecraft:diamond_boots"));
        assert!(ItemModifier::Eternal.applies_to("forbidden_arcanus:draco_arcanus_sword"));
        assert!(!ItemModifier::Eternal.applies_to("minecraft:elytra")); // eternal_incompatible.json
        assert!(ItemModifier::Soulbound.applies_to("minecraft:elytra"));
        assert_eq!(fiery_smelt_drop("minecraft:raw_iron"), Some("minecraft:iron_ingot"));
        assert_eq!(fiery_smelt_drop("minecraft:oak_log"), Some("minecraft:charcoal"));
        assert_eq!(fiery_smelt_drop("minecraft:diamond"), None);
    }

    #[test]
    fn tool_tiers_armor_materials_and_special_items_match_jar() {
        assert_eq!(TOOL_TIERS.len(), 4);
        assert_eq!(TOOL_TIERS[0].durability, 2661);
        assert_eq!(TOOL_TIERS[0].attack_damage_bonus, 7.0);
        assert_eq!(ARMOR_MATERIALS.len(), 3);
        assert_eq!(ARMOR_MATERIALS[0].toughness, 2.0);
        assert_eq!(ARMOR_MATERIALS[1].defense, [7, 10, 12, 8]);
        assert_eq!(ARMOR_MATERIALS[1].toughness, 3.0);
        assert_eq!(ARMOR_MATERIALS[2].toughness, 1.0);

        let mut bh = BlackHoleState::default();
        assert_eq!(bh.consume_items(10), 0);
        assert_eq!(bh.consume_items(25), 2);
        assert_eq!(bh.stored_items, 3);

        assert!(is_quantum_catcher("forbidden_arcanus:quantum_catcher"));
        assert!(is_quantum_catcher("forbidden_arcanus:red_quantum_catcher"));
        assert!(is_quantum_catcher("forbidden_arcanus:boss_catcher"));
        assert!(!is_quantum_catcher("minecraft:ender_pearl"));
        assert!(can_quantum_catch("forbidden_arcanus:quantum_catcher", "minecraft:cow"));
        assert!(!can_quantum_catch("forbidden_arcanus:quantum_catcher", "minecraft:wither"));
        assert!(can_quantum_catch("forbidden_arcanus:boss_catcher", "minecraft:warden"));
        assert!(!can_quantum_catch("forbidden_arcanus:boss_catcher", "minecraft:player"));

        assert_eq!(use_eternal_stella(3), Some(2));
        assert_eq!(use_eternal_stella(0), None);
    }

    #[test]
    fn modifier_smithing_additions_and_obsidian_skulls_match_jar() {
        assert_eq!(modifier_from_addition("forbidden_arcanus:sea_prism"), Some(ItemModifier::Aquatic));
        assert_eq!(modifier_from_addition("forbidden_arcanus:terrastomp_prism"), Some(ItemModifier::Demolishing));
        assert_eq!(modifier_from_addition("forbidden_arcanus:eternal_stella"), Some(ItemModifier::Eternal));
        assert_eq!(modifier_from_addition("forbidden_arcanus:smelter_prism"), Some(ItemModifier::Fiery));
        assert_eq!(modifier_from_addition("forbidden_arcanus:ferrognetic_mixture"), Some(ItemModifier::Magnetized));
        assert_eq!(modifier_from_addition("forbidden_arcanus:soul_binding_crystal"), Some(ItemModifier::Soulbound));
        assert_eq!(modifier_from_addition("minecraft:diamond"), None);

        for skull in [
            "forbidden_arcanus:obsidian_skull",
            "forbidden_arcanus:aurealic_obsidian_skull",
            "forbidden_arcanus:cracked_obsidian_skull",
            "forbidden_arcanus:eternal_obsidian_skull",
            "forbidden_arcanus:fading_obsidian_skull",
            "forbidden_arcanus:fragmented_obsidian_skull",
        ] {
            assert!(is_obsidian_skull(skull), "expected obsidian skull: {skull}");
        }
        assert!(!is_obsidian_skull("forbidden_arcanus:obsidian_wall_skull"));
        assert!(!is_obsidian_skull("minecraft:skeleton_skull"));
    }
}
