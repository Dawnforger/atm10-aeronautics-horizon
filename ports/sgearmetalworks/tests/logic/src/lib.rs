#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::HashSet;

    #[test]
    fn mod_id_and_constants_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BAD_ID"));
        assert_eq!(METAL_NUGGET_MB * 9, METAL_INGOT_MB);
        assert_eq!(METAL_INGOT_MB * 9, METAL_BLOCK_MB);
        assert_eq!(GEM_UNIT_MB * 9, GEM_BLOCK_MB);
        assert_eq!(CAST_CREATION_STEEL_MB, 360);
        assert_eq!(GOLDEN_BANANA_GOLD_MB, 720);
        assert_eq!(MOLTEN_TICK_DELAY, 30);
        assert_eq!(MOLTEN_DROP_OFF, 2);
        assert_eq!(MOLTEN_SLOPE_FIND_DISTANCE, 4);
    }

    #[test]
    fn catalog_counts_match_upstream_jar() {
        assert_eq!(MOLTEN_FLUIDS.len(), 28);
        assert_eq!(MOLTEN_FLUIDS.iter().filter(|f| !f.from_silent_gems).count(), 7);
        assert_eq!(MOLTEN_FLUIDS.iter().filter(|f| f.from_silent_gems).count(), 21);
        assert_eq!(GEAR_CASTS.len(), 35);
        assert_eq!(GEAR_CASTS.iter().filter(|c| c.is_mod_cast).count(), 34);
        assert_eq!(GEAR_CASTS.iter().filter(|c| c.has_uru_override).count(), 33);
        assert_eq!(ALLOY_RECIPES.len(), 6);
        assert_eq!(BLUEPRINT_OVERRIDES.len(), 35);
        assert_eq!(MATERIAL_CATEGORIES.len(), 62);
    }

    #[test]
    fn fluid_and_cast_ids_are_unique_and_valid() {
        let mut fluid_ids = HashSet::new();
        for f in MOLTEN_FLUIDS {
            assert!(is_valid_id(&f.full_id()), "invalid fluid id {}", f.full_id());
            assert!(is_valid_id(&f.bucket_id()), "invalid bucket id {}", f.bucket_id());
            assert!(fluid_ids.insert(f.path), "duplicate fluid {}", f.path);
            assert_eq!(f.color >> 24, 0xFF, "fluid {} should be opaque ARGB", f.path);
        }
        let mut cast_ids = HashSet::new();
        for c in GEAR_CASTS {
            assert!(is_valid_id(c.cast_id), "invalid cast id {}", c.cast_id);
            assert!(is_valid_id(c.result_part), "invalid part id {}", c.result_part);
            assert!(cast_ids.insert(c.cast_id), "duplicate cast {}", c.cast_id);
            assert!(c.material_count >= 1 && c.material_count <= 8);
        }
    }

    #[test]
    fn exact_uru_and_metal_colors_from_bytecode() {
        assert_eq!(find_fluid("molten_crimson_iron").unwrap().color, 0xFFF0_466E);
        assert_eq!(find_fluid("molten_crimson_steel").unwrap().color, 0xFFD9_143B);
        assert_eq!(find_fluid("molten_blaze_gold").unwrap().color, 0xFFD9_4708);
        assert_eq!(find_fluid("molten_azure_silver").unwrap().color, 0xFFCF_A0F3);
        assert_eq!(find_fluid("molten_azure_electrum").unwrap().color, 0xFF0C_21DD);
        assert_eq!(find_fluid("molten_tyrian_steel").unwrap().color, 0xFFAE_107E);
        assert_eq!(find_fluid("molten_uru_metal").unwrap().color, 0xFF0B_2037);
        assert_eq!(find_fluid("ruby").unwrap().color, 0xFFE6_1D1D);
        assert_eq!(find_fluid("c:molten_sapphire").unwrap().kind, FluidKind::Gem);
    }

    #[test]
    fn melting_temperature_ranges() {
        let uru = find_fluid("uru_metal").unwrap();
        assert!(!uru.meets_melting_temp(1000));
        assert!(!uru.meets_melting_temp(2999));
        assert!(uru.meets_melting_temp(3000));
        assert!(uru.meets_melting_temp(30_000));
        assert!(!uru.meets_melting_temp(30_001));

        let steel = find_fluid("crimson_steel").unwrap();
        assert!(!steel.meets_melting_temp(999));
        assert!(steel.meets_melting_temp(1000));
        assert!(steel.meets_melting_temp(50_000));
    }

    #[test]
    fn fluid_unit_ratios() {
        assert_eq!(FluidKind::Metal.nugget_mb(), Some(10));
        assert_eq!(FluidKind::Metal.unit_mb(), 90);
        assert_eq!(FluidKind::Metal.block_mb(), 810);
        assert_eq!(FluidKind::Gem.nugget_mb(), None);
        assert_eq!(FluidKind::Gem.unit_mb(), 100);
        assert_eq!(FluidKind::Gem.block_mb(), 900);
    }

    #[test]
    fn bucket_lookup_roundtrip() {
        for f in MOLTEN_FLUIDS {
            let found = find_fluid_by_bucket(&f.bucket_id()).expect("bucket must resolve");
            assert_eq!(found.path, f.path);
        }
        assert!(find_fluid_by_bucket("minecraft:lava_bucket").is_none());
        assert!(find_fluid_by_bucket("sgearmetalworks:sword_cast").is_none());
    }

    #[test]
    fn casting_recipe_matching_metal_and_gem() {
        let ok = match_casting_recipe("sgearmetalworks:pickaxe_cast", "molten_crimson_steel", 270, true).unwrap();
        assert_eq!(ok.result_item, "silentgear:pickaxe_head");
        assert_eq!(ok.fluid_consumed_mb, 270);
        assert_eq!(ok.material_count, 3);
        assert!(!ok.consume_cast);

        let gem = match_casting_recipe("chestplate_cast", "sgearmetalworks:molten_ruby", 800, true).unwrap();
        assert_eq!(gem.result_item, "silentgear:chestplate_plates");
        assert_eq!(gem.fluid_consumed_mb, 800);
        assert_eq!(gem.material_count, 8);

        let err = match_casting_recipe("sgearmetalworks:pickaxe_cast", "molten_crimson_steel", 269, true).unwrap_err();
        assert_eq!(err, CastingError::InsufficientFluid { required_mb: 270, provided_mb: 269 });

        // Mod casts require a casting table.
        assert_eq!(
            match_casting_recipe("sgearmetalworks:sword_cast", "molten_blaze_gold", 180, false).unwrap_err(),
            CastingError::NotCastingTable
        );

        // Heavy core bypasses the is_table guard and is consumed.
        let mace = match_casting_recipe("minecraft:heavy_core", "molten_tyrian_steel", 270, false).unwrap();
        assert_eq!(mace.result_item, "silentgear:mace_core");
        assert!(mace.consume_cast);

        // Uru metal is infusing-only and rejected on generic casts.
        assert_eq!(
            match_casting_recipe("sgearmetalworks:sword_cast", "molten_uru_metal", 1000, true).unwrap_err(),
            CastingError::RequiresInfusingCast
        );
    }

    #[test]
    fn uru_special_casting_and_cast_creation() {
        let uru = match_uru_casting("silentgear:sword_blade", "silentgear:tyrian_steel", 180).unwrap();
        assert_eq!(uru.fluid_consumed_mb, 180);
        assert!(uru.consume_cast);
        assert_eq!(
            match_uru_casting("silentgear:sword_blade", "silentgear:iron", 180).unwrap_err(),
            CastingError::RequiresInfusingCast
        );
        let uru_ring = match_uru_casting("silentgear:ring_shank", "silentgear:tyrian_steel", 180).unwrap();
        assert_eq!(uru_ring.fluid_consumed_mb, 180);
        assert!(uru_ring.consume_cast);
        let uru_bracelet = match_uru_casting("silentgear:bracelet_band", "silentgear:tyrian_steel", 270).unwrap();
        assert_eq!(uru_bracelet.fluid_consumed_mb, 270);
        let uru_necklace = match_uru_casting("silentgear:necklace_chain", "silentgear:tyrian_steel", 270).unwrap();
        assert_eq!(uru_necklace.fluid_consumed_mb, 270);
        assert_eq!(
            match_uru_casting("silentgear:rod", "silentgear:tyrian_steel", 180).unwrap_err(),
            CastingError::RequiresInfusingCast
        );
        assert_eq!(
            match_uru_casting("silentgear:tip", "silentgear:tyrian_steel", 180).unwrap_err(),
            CastingError::RequiresInfusingCast
        );

        let cast = match_cast_creation("silentgear:axe_head", "c:molten_steel", 360).unwrap();
        assert_eq!(cast.result_item, "sgearmetalworks:axe_cast");
        assert_eq!(cast.fluid_consumed_mb, 360);
        assert!(cast.consume_cast);

        let banana = match_golden_nether_banana("silentgear:nether_banana", "c:molten_gold", 720).unwrap();
        assert_eq!(banana.result_item, "silentgear:golden_nether_banana");
        assert_eq!(banana.fluid_consumed_mb, 720);
    }

    #[test]
    fn alloy_recipes_and_atm_gating() {
        let atm = active_alloy_recipes(true);
        let non_atm = active_alloy_recipes(false);
        assert_eq!(atm.len(), 5);
        assert_eq!(non_atm.len(), 5);
        assert!(atm.iter().any(|a| a.id == "molten_uru_metal_atm"));
        assert!(!atm.iter().any(|a| a.id == "molten_uru_metal"));
        assert!(non_atm.iter().any(|a| a.id == "molten_uru_metal"));
        assert!(!non_atm.iter().any(|a| a.id == "molten_uru_metal_atm"));

        let tyrian = find_alloy("molten_tyrian_steel").unwrap();
        assert_eq!(tyrian.result_mb, 360);
        assert_eq!(tyrian.inputs.len(), 4);

        let matched = match_alloy_inputs(
            &[("c:molten_gold", 90), ("c:molten_blaze", 200)],
            false,
        )
        .unwrap();
        assert_eq!(matched.id, "molten_blaze_gold");

        let uru_atm = match_alloy_inputs(
            &[
                ("c:molten_heavy_core", 180),
                ("c:meat", 180),
                ("c:molten_tyrian_steel", 90),
                ("allthemodium:molten_allthemodium", 90),
                ("allthemodium:molten_vibranium", 90),
                ("allthemodium:molten_unobtainium", 90),
            ],
            true,
        )
        .unwrap();
        assert_eq!(uru_atm.id, "molten_uru_metal_atm");
        assert!(match_alloy_inputs(&[("c:molten_gold", 90)], false).is_none());
    }

    #[test]
    fn material_categories_and_blueprint_overrides() {
        assert_eq!(material_category("sgearmetalworks:uru_metal"), CastingMaterialCategory::Infusing);
        assert_eq!(material_category("meat"), CastingMaterialCategory::Casting);
        assert_eq!(material_category("silentgear:iron"), CastingMaterialCategory::Casting);
        assert_eq!(material_category("silentgems:ruby"), CastingMaterialCategory::Casting);
        assert_eq!(material_category("silentgear:bone"), CastingMaterialCategory::Crude);
        assert_eq!(material_category("silentgear:flint"), CastingMaterialCategory::Standard);
        assert_eq!(material_category("silentgear:wood"), CastingMaterialCategory::Standard);

        assert!(is_blueprint_override("silentgear:pickaxe_blueprint"));
        assert!(is_blueprint_override("silentgear:mace_blueprint"));
        assert!(!is_blueprint_override("minecraft:iron_pickaxe"));
    }

    #[test]
    fn sting_resist_and_fireproof_defense() {
        assert_eq!(apply_sting_resist("minecraft:sting", 10.0, 0), 10.0);
        assert!((apply_sting_resist("minecraft:sting", 10.0, 1) - 7.5).abs() < 1e-5);
        assert!((apply_sting_resist("minecraft:sting", 10.0, 2) - 5.0).abs() < 1e-5);
        assert!((apply_sting_resist("minecraft:sting", 10.0, 3) - 2.5).abs() < 1e-5);
        assert_eq!(apply_sting_resist("minecraft:sting", 10.0, 4), 0.0);
        assert_eq!(apply_sting_resist("minecraft:sting", 10.0, 9), 0.0);
        // Non-sting damage untouched by sting_resist alone
        assert_eq!(apply_sting_resist("minecraft:arrow", 10.0, 4), 10.0);
        // Fireproof negates fire damage types
        assert_eq!(evaluate_uru_defense("minecraft:lava", 4.0, 0, true), 0.0);
        assert_eq!(evaluate_uru_defense("minecraft:on_fire", 1.0, 0, true), 0.0);
        assert_eq!(evaluate_uru_defense("minecraft:hot_floor", 1.0, 0, true), 0.0);
        assert_eq!(evaluate_uru_defense("minecraft:fireball", 6.0, 0, true), 0.0);
        assert_eq!(evaluate_uru_defense("minecraft:unattributed_fireball", 6.0, 0, true), 0.0);
        assert_eq!(evaluate_uru_defense("minecraft:lava", 4.0, 4, false), 4.0);
    }

    #[test]
    fn cache_key_and_argb_formatting() {
        assert_eq!(
            recipe_cache_key("sgearmetalworks:sword_cast", "sgearmetalworks:molten_blaze_gold"),
            "sgearmetalworks:sword_cast|sgearmetalworks:molten_blaze_gold"
        );
        assert_eq!(format_argb(0xFF0B_2037), "#FF0B2037");
        assert!(!MOD_VERSION.is_empty());
        assert_eq!(URU_BEE_EGG_MB, 810);
        assert_eq!(MOLTEN_LIGHT_LEVEL, 15);
        assert!(BLUEPRINT_TOOLTIP_TEXT.contains("foundry"));
        let uru = find_fluid("uru_metal").unwrap();
        assert_eq!(uru.kind.label(), "metal");
        assert_eq!(uru.fluid_tag(), "c:molten_uru_metal");
        assert_eq!(uru.amount_for_units(3), 270);
        assert_eq!(uru.amount_for_units(0), 0);
        assert_eq!(CastingMaterialCategory::Infusing.as_str(), "infusing");
    }
}
