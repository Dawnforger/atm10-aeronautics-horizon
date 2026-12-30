#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::HashSet;

    #[test]
    fn mod_id_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BAD_ID"));
    }

    #[test]
    fn catalog_matches_exact_upstream_counts() {
        let stats = catalog_stats();
        assert_eq!(stats.glass_types, 4);
        assert_eq!(stats.total_blocks, 119);
        assert_eq!(stats.full_blocks, 68);
        assert_eq!(stats.panes, 51);
        assert_eq!(stats.tinted_blocks, 17);
        assert_eq!(stats.beacon_beam_blocks, 112);
        assert_eq!(stats.colorless_blocks, 7);
        assert_eq!(GlassType::from_id("borderless_glass"), Some(GlassType::BorderlessGlass));
        assert_eq!(GlassType::from_id("unknown"), None);
        assert_eq!(GlassType::BorderlessGlass.variant_count(), 34);
        assert_eq!(GlassType::TintedBorderlessGlass.variant_count(), 17);
        assert_eq!(GlassVariant::HARDNESS, 0.3);
    }

    #[test]
    fn all_119_variant_ids_unique_and_round_trip() {
        let all = all_variants();
        assert_eq!(all.len(), 119);
        let mut seen = HashSet::new();
        for v in all {
            let full = v.full_id();
            assert!(is_valid_id(&full), "invalid id: {full}");
            assert!(seen.insert(full.clone()), "duplicate id: {full}");
            assert_eq!(lookup_variant(&full), Some(v), "full round-trip failed for {full}");
            assert_eq!(
                lookup_variant(&v.block_path()),
                Some(v),
                "bare round-trip failed for {}",
                v.block_path()
            );
        }
    }

    #[test]
    fn lookup_rejects_foreign_namespace_and_tinted_panes() {
        assert_eq!(lookup_variant("minecraft:glass"), None);
        assert_eq!(lookup_variant("connectedglass:tinted_borderless_glass_pane"), None);
        assert_eq!(lookup_variant("connectedglass:tinted_borderless_glass_red_pane"), None);
        assert_eq!(lookup_variant("connectedglass:nonexistent"), None);
    }

    #[test]
    fn templates_match_vanilla_behavior_classes() {
        let b = lookup_variant("connectedglass:borderless_glass").unwrap();
        assert_eq!(b.template(), "minecraft:glass");
        assert!(!b.is_tinted());
        assert!(b.requires_silk_touch());
        assert!(b.propagates_skylight_down());
        assert_eq!(b.light_block(), 0);
        assert_eq!(b.beacon_color_rgb(), None);

        let cr = lookup_variant("connectedglass:clear_glass_red_pane").unwrap();
        assert_eq!(cr.template(), "minecraft:red_stained_glass_pane");
        assert!(cr.is_pane);
        assert!(cr.requires_silk_touch());
        assert_eq!(cr.beacon_color_rgb(), Some(0xB0_2E26));

        let t = lookup_variant("connectedglass:tinted_borderless_glass").unwrap();
        assert_eq!(t.template(), "minecraft:tinted_glass");
        assert!(t.is_tinted());
        assert!(!t.requires_silk_touch());
        assert!(!t.propagates_skylight_down());
        assert_eq!(t.light_block(), 15);
        assert_eq!(t.beacon_color_rgb(), None);

        let tb = lookup_variant("connectedglass:tinted_borderless_glass_blue").unwrap();
        assert_eq!(tb.template(), "minecraft:tinted_glass");
        assert!(tb.is_tinted());
        assert!(!tb.requires_silk_touch());
        assert_eq!(tb.light_block(), 15);
        assert!(tb.is_beacon_beam());
        assert_eq!(tb.beacon_color_rgb(), Some(0x3C_44AA));
    }

    #[test]
    fn crafting_2x2_cycle_matches_upstream() {
        let b = lookup_variant("connectedglass:borderless_glass_cyan").unwrap();
        assert_eq!(b.cycle_next_id(), "connectedglass:clear_glass_cyan");

        let c = lookup_variant("connectedglass:clear_glass_cyan").unwrap();
        assert_eq!(c.cycle_next_id(), "connectedglass:scratched_glass_cyan");

        let s = lookup_variant("connectedglass:scratched_glass_cyan").unwrap();
        assert_eq!(s.cycle_next_id(), "minecraft:cyan_stained_glass");

        let sp = lookup_variant("connectedglass:scratched_glass_pane").unwrap();
        assert_eq!(sp.cycle_next_id(), "minecraft:glass_pane");

        let t = lookup_variant("connectedglass:tinted_borderless_glass").unwrap();
        assert_eq!(t.cycle_next_id(), "minecraft:tinted_glass");
    }

    #[test]
    fn dye_colors_cover_all_16_with_unique_rgb() {
        assert_eq!(DyeColor::ALL.len(), 16);
        let mut rgbs = HashSet::new();
        for c in DyeColor::ALL {
            assert_eq!(DyeColor::from_name(c.name()), Some(c));
            assert!(rgbs.insert(c.beacon_rgb()));
            assert!(c.dye_tag().starts_with("#c:dyes/"));
            assert_eq!(c.dye_item(), format!("minecraft:{}_dye", c.name()));
        }
    }

    #[test]
    fn every_variant_invariants_and_full_cycle_returns_to_vanilla() {
        for v in all_variants() {
            if v.is_tinted() {
                assert!(!v.is_pane, "tinted glass must not have panes: {:?}", v);
                assert!(!v.requires_silk_touch());
                assert!(!v.propagates_skylight_down());
                assert_eq!(v.light_block(), 15);
                assert_eq!(v.template(), "minecraft:tinted_glass");
                assert_eq!(v.cycle_next_id(), "minecraft:tinted_glass");
            } else {
                assert!(v.requires_silk_touch());
                assert!(v.propagates_skylight_down());
                assert_eq!(v.light_block(), 0);
            }
            assert_eq!(v.is_beacon_beam(), v.color.is_some());
            assert_eq!(v.beacon_color_rgb(), v.color.map(DyeColor::beacon_rgb));

            // Walk 2x2 cycle up to 4 steps and assert it reaches a vanilla minecraft: block.
            let mut cur = v;
            let mut reached_vanilla = false;
            for _ in 0..3 {
                let next = cur.cycle_next_id();
                if next.starts_with("minecraft:") {
                    assert_eq!(next, v.template());
                    reached_vanilla = true;
                    break;
                }
                cur = lookup_variant(&next).expect("cycle step must exist");
                assert_eq!(cur.color, v.color);
                assert_eq!(cur.is_pane, v.is_pane);
            }
            assert!(reached_vanilla, "cycle did not return to vanilla for {:?}", v);
        }
    }

    #[test]
    fn beacon_color_mixing_matches_vanilla_half_and_half() {
        assert_eq!(mix_beacon_colors(0xFF_0000, 0x00_00FF), 0x7F_007F);
        assert_eq!(mix_beacon_colors(0xB0_2E26, 0xB0_2E26), 0xB0_2E26);
        assert_eq!(beacon_color_for_block("connectedglass:borderless_glass_white"), Some(0xF9_FFFE));
        assert_eq!(beacon_color_for_block("connectedglass:borderless_glass"), None);
    }

    #[test]
    fn pane_connects_rule() {
        assert!(should_pane_connect(true, false, "minecraft:stone"));
        assert!(should_pane_connect(false, true, "minecraft:iron_bars"));
        assert!(should_pane_connect(false, false, "connectedglass:clear_glass_pane"));
        assert!(!should_pane_connect(false, false, "connectedglass:clear_glass"));
        assert!(!should_pane_connect(false, false, "minecraft:air"));
    }

    #[test]
    fn connection_mask_bits() {
        assert_eq!(connection_mask([false; 8]), 0);
        assert_eq!(connection_mask([true; 8]), 0xFF);
        assert_eq!(
            connection_mask([true, false, true, false, false, false, false, false]),
            0b0000_0101
        );
    }

    #[test]
    fn display_names_match_upstream_en_us() {
        assert_eq!(
            lookup_variant("borderless_glass").unwrap().display_name(),
            "Connecting Glass"
        );
        assert_eq!(
            lookup_variant("borderless_glass_white_pane").unwrap().display_name(),
            "Connecting White Stained Glass Pane"
        );
        assert_eq!(
            lookup_variant("clear_glass_light_blue").unwrap().display_name(),
            "Clear Light Blue Stained Glass"
        );
        assert_eq!(
            lookup_variant("tinted_borderless_glass_red").unwrap().display_name(),
            "Connecting Tinted Red Stained Glass"
        );
    }

    #[test]
    fn format_helpers_produce_informative_output() {
        let info = format_info_line();
        assert!(info.contains("119 blocks"));
        assert!(info.contains("112 beacon-tinting"));

        let ok = format_inspect_line("connectedglass:tinted_borderless_glass");
        assert!(ok.contains("tinted=true"));
        assert!(ok.contains("light_block=15"));
        assert!(ok.contains("silk_touch=false"));

        let missing = format_inspect_line("connectedglass:nope");
        assert!(missing.contains("unknown block"));

        let colorless = format_inspect_line("connectedglass:borderless_glass");
        assert!(colorless.contains("beacon=none"));
        assert!(colorless.contains("silk_touch=true"));
    }
}
