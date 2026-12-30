#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules;

    #[test]
    fn valid_and_invalid_ids() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id("cobblestone_1x"));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Cobblestone"));
        assert!(!rules::is_valid_id("bad id"));
    }

    #[test]
    fn parses_valid_compressed_ids() {
        for tier in 1u8..=9 {
            let id = format!("allthecompressed:cobblestone_{tier}x");
            let parsed = rules::parse_compressed_id(&id).expect("must parse");
            assert_eq!(parsed.base, "cobblestone");
            assert_eq!(parsed.tier, tier);
        }
        let multi = rules::parse_compressed_id("allthecompressed:raw_unobtainium_block_9x")
            .expect("multi-underscore");
        assert_eq!(multi.base, "raw_unobtainium_block");
        assert_eq!(multi.tier, 9);
    }

    #[test]
    fn rejects_invalid_compressed_ids() {
        for bad in [
            "minecraft:cobblestone_1x",
            "allthecompressed:cobblestone_0x",
            "allthecompressed:cobblestone_10x",
            "allthecompressed:cobblestone",
            "allthecompressed:flint_block",
            "allthecompressed:_1x",
            "cobblestone_1x",
            "allthecompressed:BAD_1x",
            "",
        ] {
            assert_eq!(rules::parse_compressed_id(bad), None, "should reject {bad}");
        }
    }

    #[test]
    fn identifies_base_blocks() {
        assert!(rules::is_base_block("allthecompressed:flint_block"));
        assert!(rules::is_base_block("allthecompressed:blaze_rod_block"));
        assert!(rules::is_base_block("allthecompressed:antimatter_block"));
        assert!(rules::is_base_block("flint_block"));
        assert!(!rules::is_base_block("allthecompressed:flint_block_1x"));
        assert!(!rules::is_base_block("minecraft:stone"));
    }

    #[test]
    fn exact_powers_of_nine_and_formatting() {
        let expected: [(u8, u64, &str); 9] = [
            (1, 9, "9"),
            (2, 81, "81"),
            (3, 729, "729"),
            (4, 6_561, "6,561"),
            (5, 59_049, "59,049"),
            (6, 531_441, "531,441"),
            (7, 4_782_969, "4,782,969"),
            (8, 43_046_721, "43,046,721"),
            (9, 387_420_489, "387,420,489"),
        ];
        for (tier, count, formatted) in expected {
            assert_eq!(rules::total_blocks(tier), Some(count));
            assert_eq!(rules::formatted_quantity(tier).as_deref(), Some(formatted));
            assert_eq!(
                rules::quantity_tooltip_en(tier).as_deref(),
                Some(format!("Total blocks: {formatted}").as_str())
            );
        }
        assert_eq!(rules::QUANTITY_TOOLTIP_KEY, "tooltip.allthecompressed.quantity");
        assert_eq!(rules::total_blocks(0), None);
        assert_eq!(rules::total_blocks(10), None);
        assert_eq!(rules::format_with_commas(0), "0");
        assert_eq!(rules::format_with_commas(1_000), "1,000");
        assert_eq!(rules::format_with_commas(1_417_176_000), "1,417,176,000");
    }

    #[test]
    fn furnace_burn_times_match_neoforge_data_map() {
        assert_eq!(rules::furnace_burn_time("allthecompressed:blaze_rod_block"), Some(24_000));
        assert_eq!(rules::furnace_burn_time("allthecompressed:blaze_rod_block_1x"), Some(216_000));
        assert_eq!(rules::furnace_burn_time("allthecompressed:blaze_rod_block_2x"), Some(1_944_000));
        assert_eq!(rules::furnace_burn_time("allthecompressed:blaze_rod_block_3x"), Some(17_496_000));
        assert_eq!(rules::furnace_burn_time("allthecompressed:blaze_rod_block_4x"), Some(157_464_000));
        assert_eq!(
            rules::furnace_burn_time("allthecompressed:blaze_rod_block_5x"),
            Some(1_417_176_000)
        );
        assert_eq!(rules::furnace_burn_time("allthecompressed:blaze_rod_block_6x"), None);

        assert_eq!(rules::furnace_burn_time("allthecompressed:coal_block_1x"), Some(144_000));
        assert_eq!(rules::furnace_burn_time("allthecompressed:coal_block_2x"), Some(1_296_000));
        assert_eq!(rules::furnace_burn_time("allthecompressed:coal_block_3x"), Some(11_664_000));
        assert_eq!(rules::furnace_burn_time("allthecompressed:coal_block_4x"), Some(104_976_000));
        assert_eq!(rules::furnace_burn_time("allthecompressed:coal_block_5x"), Some(944_784_000));
        assert_eq!(rules::furnace_burn_time("allthecompressed:coal_block_6x"), None);
        assert_eq!(rules::furnace_burn_time("allthecompressed:cobblestone_1x"), None);
    }

    #[test]
    fn compress_and_decompress_steps() {
        assert_eq!(
            rules::compress_step("allthecompressed:flint_block").as_deref(),
            Some("allthecompressed:flint_block_1x")
        );
        assert_eq!(
            rules::compress_step("allthecompressed:cobblestone_1x").as_deref(),
            Some("allthecompressed:cobblestone_2x")
        );
        assert_eq!(rules::compress_step("allthecompressed:cobblestone_9x"), None);
        assert_eq!(
            rules::decompress_step("allthecompressed:cobblestone_2x").as_deref(),
            Some("allthecompressed:cobblestone_1x")
        );
        assert_eq!(
            rules::decompress_step("allthecompressed:flint_block_1x").as_deref(),
            Some("allthecompressed:flint_block")
        );
        assert_eq!(rules::decompress_step("allthecompressed:cobblestone_1x"), None);
    }

    #[test]
    fn summary_formatting() {
        let s = rules::compression_summary("coal_block_3x").expect("valid");
        assert!(s.contains("allthecompressed:coal_block_3x"));
        assert!(s.contains("tier 3x"));
        assert!(s.contains("729 base blocks"));
        assert!(s.contains("11,664,000 ticks"));
        assert!(s.contains("next: allthecompressed:coal_block_4x"));
        assert_eq!(rules::compression_summary("minecraft:dirt"), None);

        let base = rules::compression_summary("  antimatter_block  ").expect("base valid");
        assert!(base.contains("allthecompressed:antimatter_block"));
        assert!(base.contains("base block"));
        assert!(base.contains("next: allthecompressed:antimatter_block_1x"));

        let max = rules::compression_summary("allthecompressed:cobblestone_9x").expect("max valid");
        assert!(max.contains("387,420,489 base blocks"));
        assert!(!max.contains("next:"));
    }

    #[test]
    fn normalize_and_prefix_edge_cases() {
        assert_eq!(rules::strip_mod_prefix("allthecompressed:"), None);
        assert_eq!(rules::strip_mod_prefix("minecraft:stone"), None);
        assert_eq!(rules::normalize_mod_id("   "), None);
        assert_eq!(
            rules::normalize_mod_id("flint_block").as_deref(),
            Some("allthecompressed:flint_block")
        );
        assert_eq!(
            rules::normalize_mod_id("allthecompressed:xychorium_storage_blue_3x").as_deref(),
            Some("allthecompressed:xychorium_storage_blue_3x")
        );
        assert_eq!(rules::normalize_mod_id("minecraft:cobblestone_1x"), None);
        assert_eq!(rules::normalize_mod_id("allthecompressed:cobblestone_0x"), None);
        assert_eq!(rules::normalize_mod_id("allthecompressed:cobblestone_10x"), None);
    }

    #[test]
    fn fuel_burn_time_tier_progression() {
        let mut prev = rules::furnace_burn_time("allthecompressed:blaze_rod_block").unwrap();
        for tier in 1u8..=5 {
            let cur = rules::furnace_burn_time(&format!("allthecompressed:blaze_rod_block_{tier}x"))
                .unwrap();
            assert_eq!(cur, prev * 9, "blaze_rod_block_{tier}x should be 9x previous");
            prev = cur;
        }
        let mut prev_coal = 16_000i32; // vanilla minecraft:coal_block
        for tier in 1u8..=5 {
            let cur = rules::furnace_burn_time(&format!("allthecompressed:coal_block_{tier}x"))
                .unwrap();
            assert_eq!(cur, prev_coal * 9, "coal_block_{tier}x should be 9x previous");
            prev_coal = cur;
        }
    }
}
