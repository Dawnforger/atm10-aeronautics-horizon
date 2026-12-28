#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    #[test]
    fn mod_id_is_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("INVALID_ID"));
        assert!(!is_valid_id("bad id"));
    }

    #[test]
    fn catalog_has_140_unique_valid_blocks() {
        assert_eq!(ALL_BLOCKS.len(), 140);
        let mut seen = BTreeSet::new();
        for def in ALL_BLOCKS {
            assert!(is_valid_id(def.path), "invalid block id: {}", def.path);
            assert!(seen.insert(def.path), "duplicate block id: {}", def.path);
            assert_eq!(block_def(def.path), Some(def));
            assert_eq!(block_def(&format!("mcwlights:{}", def.path)), Some(def));
        }
    }

    #[test]
    fn category_counts_match_original_jar() {
        assert_eq!(count_by_kind(LightKind::Lamp), 16);
        assert_eq!(count_by_kind(LightKind::CeilingLight), 16);
        assert_eq!(count_by_kind(LightKind::PaperLamp), 16);
        assert_eq!(count_by_kind(LightKind::TikiTorch), 11);
        assert_eq!(count_by_kind(LightKind::SoulTikiTorch), 11);
        assert_eq!(count_by_kind(LightKind::ClassicStreet), 1);
        assert_eq!(count_by_kind(LightKind::SoulClassicStreet), 1);
        assert_eq!(count_by_kind(LightKind::DoubleStreet), 1);
        assert_eq!(count_by_kind(LightKind::SoulDoubleStreet), 1);
        assert_eq!(count_by_kind(LightKind::CeilingFanLight), 10);
        assert_eq!(count_by_kind(LightKind::GardenLight), 6);
        assert_eq!(count_by_kind(LightKind::LavaLamp), 1);
        assert_eq!(count_by_kind(LightKind::WallLamp), 1);
        assert_eq!(count_by_kind(LightKind::SquareWallLamp), 1);
        assert_eq!(count_by_kind(LightKind::LowCandleHolder), 3);
        assert_eq!(count_by_kind(LightKind::CandleHolder), 3);
        assert_eq!(count_by_kind(LightKind::DoubleCandle), 3);
        assert_eq!(count_by_kind(LightKind::TripleCandle), 3);
        assert_eq!(count_by_kind(LightKind::WallCandle), 3);
        assert_eq!(count_by_kind(LightKind::Chandelier), 3);
        assert_eq!(count_by_kind(LightKind::SmallChandelier), 3);
        assert_eq!(count_by_kind(LightKind::Lantern), 7);
        assert_eq!(count_by_kind(LightKind::WallLantern), 8);
        assert_eq!(count_by_kind(LightKind::Torch), 5);
        assert_eq!(count_by_kind(LightKind::Slab), 4);
        assert_eq!(count_by_kind(LightKind::Chain), 2);
    }

    #[test]
    fn tall_standing_stacking_matches_light_base_tall() {
        assert_eq!(compute_tall_state(LightKind::Lamp, false, false, true), (TallPart::Base, true));
        assert_eq!(compute_tall_state(LightKind::Lamp, false, false, false), (TallPart::Base, false));
        assert_eq!(compute_tall_state(LightKind::Lamp, true, false, true), (TallPart::Bottom, false));
        assert_eq!(compute_tall_state(LightKind::Lamp, true, true, true), (TallPart::Middle, false));
        assert_eq!(compute_tall_state(LightKind::Lamp, false, true, true), (TallPart::Top, true));
        assert_eq!(compute_tall_state(LightKind::Lamp, false, true, false), (TallPart::Top, false));
    }

    #[test]
    fn tall_hanging_stacking_matches_ceiling_light() {
        assert_eq!(compute_tall_state(LightKind::CeilingLight, false, false, true), (TallPart::Base, true));
        assert_eq!(compute_tall_state(LightKind::CeilingLight, false, true, true), (TallPart::Top, false));
        assert_eq!(compute_tall_state(LightKind::CeilingLight, true, true, true), (TallPart::Middle, false));
        assert_eq!(compute_tall_state(LightKind::CeilingLight, true, false, true), (TallPart::Bottom, true));
        assert_eq!(compute_tall_state(LightKind::CeilingLight, true, false, false), (TallPart::Bottom, false));
    }

    #[test]
    fn tall_part_round_trips_strings() {
        for p in [TallPart::Base, TallPart::Bottom, TallPart::Middle, TallPart::Top] {
            assert_eq!(TallPart::parse(p.as_str()), Some(p));
        }
        assert_eq!(TallPart::parse("invalid"), None);
    }

    #[test]
    fn toggle_rules_respect_part_and_held_same_item() {
        // Standing lamp: base & top toggleable, bottom & middle are not; holding self passes through.
        assert!(can_toggle_lit(LightKind::Lamp, Some(TallPart::Base), false));
        assert!(can_toggle_lit(LightKind::Lamp, Some(TallPart::Top), false));
        assert!(!can_toggle_lit(LightKind::Lamp, Some(TallPart::Bottom), false));
        assert!(!can_toggle_lit(LightKind::Lamp, Some(TallPart::Middle), false));
        assert!(!can_toggle_lit(LightKind::Lamp, Some(TallPart::Base), true));

        // Hanging ceiling light: base & bottom toggleable, top & middle are not.
        assert!(can_toggle_lit(LightKind::CeilingLight, Some(TallPart::Base), false));
        assert!(can_toggle_lit(LightKind::CeilingLight, Some(TallPart::Bottom), false));
        assert!(!can_toggle_lit(LightKind::CeilingLight, Some(TallPart::Top), false));
        assert!(!can_toggle_lit(LightKind::CeilingLight, Some(TallPart::Middle), false));

        // Non-toggleable blocks never toggle.
        assert!(!can_toggle_lit(LightKind::Lantern, None, false));
        assert!(!can_toggle_lit(LightKind::WallLantern, None, false));
        assert!(!can_toggle_lit(LightKind::Torch, None, false));
        assert!(!can_toggle_lit(LightKind::Slab, None, false));
        assert!(!can_toggle_lit(LightKind::Chain, None, false));

        // Candles always toggle even when holding same item (not redstone/stackable).
        assert!(can_toggle_lit(LightKind::CandleHolder, None, false));
        assert!(can_toggle_lit(LightKind::CandleHolder, None, true));
    }

    #[test]
    fn toggle_sounds_match_original_classes() {
        assert_eq!(toggle_sound(LightKind::Lamp, true), ToggleSound::LeverClick);
        assert_eq!(toggle_sound(LightKind::PaperLamp, false), ToggleSound::LeverClick);
        assert_eq!(toggle_sound(LightKind::TikiTorch, true), ToggleSound::FlintAndSteel);
        assert_eq!(toggle_sound(LightKind::TikiTorch, false), ToggleSound::FireExtinguish);
        assert_eq!(toggle_sound(LightKind::SoulTikiTorch, true), ToggleSound::FlintAndSteel);
        assert_eq!(toggle_sound(LightKind::Chandelier, false), ToggleSound::FireExtinguish);
        assert_eq!(toggle_sound(LightKind::Lantern, true), ToggleSound::None);
    }

    #[test]
    fn toggle_pitch_bounds() {
        assert!((toggle_pitch(0.0) - 0.8).abs() < 1e-6);
        assert!((toggle_pitch(1.0) - 0.9).abs() < 1e-6);
        assert!((toggle_pitch(-5.0) - 0.8).abs() < 1e-6);
        assert!((toggle_pitch(9.0) - 0.9).abs() < 1e-6);
    }

    #[test]
    fn redstone_updates_match_light_base_short() {
        assert_eq!(redstone_update(true, false, false), None);
        assert_eq!(redstone_update(false, true, true), None);
        assert_eq!(redstone_update(true, false, true), Some((true, true, false)));
        assert_eq!(redstone_update(false, false, true), Some((true, true, true)));
        assert_eq!(redstone_update(true, true, false), Some((false, false, true)));
        assert_eq!(redstone_update(false, true, false), Some((false, false, false)));
    }

    #[test]
    fn light_emission_handles_normal_soul_and_unlit() {
        let white_lamp = block_def("mcwlights:white_lamp").unwrap();
        assert_eq!(light_emission(white_lamp, true), 15);
        assert_eq!(light_emission(white_lamp, false), 0);

        let soul_tiki = block_def("soul_oak_tiki_torch").unwrap();
        assert_eq!(light_emission(soul_tiki, true), 10);
        assert_eq!(light_emission(soul_tiki, false), 0);

        let soul_street = block_def("soul_double_street_lamp").unwrap();
        assert_eq!(light_emission(soul_street, true), 10);
        assert_eq!(light_emission(soul_street, false), 0);

        let chain = block_def("copper_chain").unwrap();
        assert_eq!(light_emission(chain, true), 0);
        assert_eq!(light_emission(chain, false), 0);

        let lantern = block_def("bell_lantern").unwrap();
        assert_eq!(light_emission(lantern, false), 15);
    }

    #[test]
    fn dye_item_parsing_covers_all_16_colors() {
        assert_eq!(DyeColor::ALL.len(), 16);
        for color in DyeColor::ALL {
            let item = format!("minecraft:{}_dye", color.as_str());
            assert_eq!(DyeColor::from_dye_item_id(&item), Some(color));
        }
        assert_eq!(DyeColor::from_dye_item_id("minecraft:stick"), None);
        assert_eq!(DyeColor::from_dye_item_id("minecraft:white_wool"), None);
    }

    #[test]
    fn fuel_burn_times_and_tooltips_match_item_init() {
        assert_eq!(fuel_item_count(), 38); // 16 paper lamps + 22 tiki torches
        assert_eq!(burn_time_ticks("white_paper_lamp"), Some(300));
        assert_eq!(burn_time_ticks("mcwlights:soul_bamboo_tiki_torch"), Some(300));
        assert_eq!(burn_time_ticks("white_lamp"), None);
        assert_eq!(burn_time_ticks("lava_lamp"), None);

        assert!(tooltip_text("white_lamp").is_some());
        assert!(tooltip_text("white_ceiling_light").is_some());
        assert!(tooltip_text("classic_street_lamp").is_some());
        assert!(tooltip_text("wall_lamp").is_some());
        assert!(tooltip_text("square_wall_lamp").is_some());
        assert!(tooltip_text("oak_tiki_torch").is_some());
        assert!(tooltip_text("bell_lantern").is_none());
        assert!(tooltip_text("glowstone_slab").is_none());
    }

    #[test]
    fn tiki_survival_and_torch_placement_rules() {
        assert!(tiki_can_survive(false, false));
        assert!(tiki_can_survive(true, true));
        assert!(!tiki_can_survive(true, false));

        assert_eq!(torch_placement("up", Facing::East), (AttachFace::Floor, Facing::East));
        assert_eq!(torch_placement("down", Facing::West), (AttachFace::Ceiling, Facing::West));
        assert_eq!(torch_placement("north", Facing::South), (AttachFace::Wall, Facing::North));

        assert_eq!(wall_facing("east", Facing::South), Facing::East);
        assert_eq!(wall_facing("up", Facing::South), Facing::North);
    }
}
