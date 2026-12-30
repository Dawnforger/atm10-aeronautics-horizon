#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_validation() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(TOME_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("BadId"));
        assert!(!is_valid_id("a b"));
    }

    #[test]
    fn defaults_match_upstream_config_handler() {
        let cfg = Config::default();
        assert!(!cfg.all_items);
        assert!(!cfg.hide_book_render);
        assert_eq!(cfg.whitelisted_items.len(), 17);
        assert_eq!(cfg.whitelisted_names.len(), 15);
        assert_eq!(cfg.blacklisted_items.len(), 2);
        assert_eq!(cfg.blacklisted_mods.len(), 0);
        assert_eq!(cfg.mod_aliases.len(), 18);
        assert!(cfg.whitelisted_items.contains(&"occultism:dictionary_of_spirits".to_string()));
        assert!(cfg.blacklisted_items.contains(&"primalmagick:lore_tablet_dirty".to_string()));
    }

    #[test]
    fn namespace_and_path_helpers() {
        assert_eq!(namespace_of("botania:lexica_botania"), "botania");
        assert_eq!(path_of("botania:lexica_botania"), "lexica_botania");
        assert_eq!(namespace_of("book"), "minecraft");
        assert_eq!(path_of("book"), "book");
        assert_eq!(namespace_of(":weird"), "minecraft");
    }

    #[test]
    fn alias_resolution_matches_upstream() {
        let cfg = Config::default();
        assert_eq!(get_mod_or_alias(&cfg, "thermalexpansion"), "thermalfoundation");
        assert_eq!(get_mod_or_alias(&cfg, "THERMALDYNAMICS"), "thermalfoundation");
        assert_eq!(get_mod_or_alias(&cfg, "mekanismgenerators"), "mekanism");
        assert_eq!(get_mod_or_alias(&cfg, "rftoolsdim"), "rftools");
        assert_eq!(get_mod_or_alias(&cfg, "xnet"), "rftools");
        assert_eq!(get_mod_or_alias(&cfg, "nautralpledge"), "botania");
        assert_eq!(get_mod_or_alias(&cfg, "unknownmod"), "unknownmod");
        assert_eq!(parse_alias_entry("Foo=Bar"), Some(("foo".into(), "bar".into())));
        assert_eq!(parse_alias_entry("=bar"), None);
        assert_eq!(parse_alias_entry("foo="), None);
        assert_eq!(parse_alias_entry("foobar"), None);
    }

    #[test]
    fn is_target_follows_exact_precedence() {
        let mut cfg = Config::default();
        // Reject empty, tome, morphed, vanilla.
        assert!(!is_target(&cfg, "", 0, false, false));
        assert!(!is_target(&cfg, TOME_ID, 0, true, false));
        assert!(!is_target(&cfg, "botania:lexica_botania", 0, false, true));
        assert!(!is_target(&cfg, "minecraft:book", 0, false, false));
        assert!(!is_target(&cfg, "minecraft:writable_book", 0, false, false));

        // Accept whitelisted items (plain and damage-qualified).
        assert!(is_target(&cfg, "occultism:dictionary_of_spirits", 0, false, false));
        assert!(is_target(&cfg, "immersiveengineering:tool", 3, false, false));
        assert!(!is_target(&cfg, "immersiveengineering:tool", 0, false, false));

        // Reject blacklisted items even though "tablet" is a whitelisted name substring.
        assert!(!is_target(&cfg, "primalmagick:lore_tablet_dirty", 0, false, false));
        assert!(!is_target(&cfg, "primalmagick:lore_tablet_fragment", 0, false, false));
        assert!(is_target(&cfg, "primalmagick:lore_tablet_clean", 0, false, false));

        // Accept whitelisted name substrings (case-insensitive).
        assert!(is_target(&cfg, "somemod:GuideBook", 0, false, false));
        assert!(is_target(&cfg, "somemod:field_journal", 0, false, false));
        assert!(!is_target(&cfg, "somemod:iron_sword", 0, false, false));

        // Blacklisted mod overrides whitelist & names.
        cfg.blacklisted_mods.push("occultism".to_string());
        assert!(!is_target(&cfg, "occultism:dictionary_of_spirits", 0, false, false));

        // all_items accepts non-minecraft non-tome items regardless of blacklist.
        cfg.all_items = true;
        assert!(is_target(&cfg, "somemod:iron_sword", 0, false, false));
        assert!(is_target(&cfg, "occultism:dictionary_of_spirits", 0, false, false));
        assert!(!is_target(&cfg, "minecraft:iron_sword", 0, false, false));
        assert!(!is_target(&cfg, TOME_ID, 0, true, false));
    }

    #[test]
    fn unique_defined_mod_suffixes_collisions() {
        let mut existing = Vec::new();
        let m1 = unique_defined_mod(&existing, "botania");
        assert_eq!(m1, "botania");
        existing.push(m1);

        let m2 = unique_defined_mod(&existing, "botania");
        assert_eq!(m2, "botania0");
        existing.push(m2);

        let m3 = unique_defined_mod(&existing, "botania");
        assert_eq!(m3, "botania1");
    }

    #[test]
    fn tome_state_machine_attach_morph_unmorph_extract() {
        let cfg = Config::default();
        let mut tome = TomeState::new();
        tome.custom_tome_name = Some("Arcane Library".to_string());
        assert!(!tome.is_morphed());
        assert_eq!(tome.display_name(), "Arcane Library");

        let d1 = tome.attach(&cfg, "botania:lexicon", 0, "Lexica Botania").unwrap();
        let d2 = tome.attach(&cfg, "occultism:dictionary_of_spirits", 0, "Dictionary of Spirits").unwrap();
        let d3 = tome.attach(&cfg, "botania:petal_book", 0, "Petal Guide").unwrap();
        assert_eq!(d1, "botania");
        assert_eq!(d2, "occultism");
        assert_eq!(d3, "botania0");
        assert_eq!(tome.stored.len(), 3);

        // Cannot attach vanilla item.
        assert!(tome.attach(&cfg, "minecraft:book", 0, "Book").is_err());

        // Morph to occultism.
        assert!(tome.morph_to(&cfg, "occultism"));
        assert!(tome.is_morphed());
        assert_eq!(tome.current_mod(), "occultism");
        assert_eq!(tome.stored.len(), 2);
        assert_eq!(tome.display_name(), "Arcane Library (§aDictionary of Spirits§r)");

        // Cannot attach while morphed.
        assert!(tome.attach(&cfg, "modx:codex", 0, "Codex").is_err());

        // No-op morph to same mod.
        assert!(!tome.morph_to(&cfg, "occultism"));

        // Direct morph to another book.
        assert!(tome.morph_to(&cfg, "botania0"));
        assert_eq!(tome.current_mod(), "botania0");
        assert_eq!(tome.stored.len(), 2);

        // Extract active removes it cleanly without re-inserting.
        let extracted = tome.extract_active().unwrap();
        assert_eq!(extracted.item_id, "botania:petal_book");
        assert!(!tome.is_morphed());
        assert_eq!(tome.stored.len(), 2);

        // Morphing to a missing mod falls back to unmorphed base tome.
        assert!(tome.morph_to(&cfg, "botania"));
        assert!(tome.unmorph(&cfg));
        assert!(!tome.is_morphed());
        assert!(tome.morph_to(&cfg, "botania"));
        assert!(tome.morph_to(&cfg, "nonexistent"));
        assert!(!tome.is_morphed());
        assert_eq!(tome.stored.len(), 2);
    }

    #[test]
    fn tooltip_grouping_and_shift_gate() {
        let entries = vec![
            ("botania".into(), "Lexica Botania".into()),
            ("botania".into(), "Petal Guide".into()),
            ("occultism".into(), "Dictionary of Spirits".into()),
        ];
        assert!(build_tooltip_lines(&[], false).is_empty());
        assert!(build_tooltip_lines(&[], true).is_empty());

        let closed = build_tooltip_lines(&entries, false);
        assert_eq!(closed.len(), 1);
        assert!(closed[0].0.contains("SHIFT"));

        let open = build_tooltip_lines(&entries, true);
        assert_eq!(open.len(), 5);
        assert_eq!(open[0], ("Botania".into(), COLOR_AQUA));
        assert_eq!(open[1], ("  - Lexica Botania".into(), COLOR_WHITE));
        assert_eq!(open[2], ("  - Petal Guide".into(), COLOR_WHITE));
        assert_eq!(open[3], ("Occultism".into(), COLOR_AQUA));
        assert_eq!(open[4], ("  - Dictionary of Spirits".into(), COLOR_WHITE));
    }

    #[test]
    fn picker_layout_centers_rows_cleanly() {
        assert!(compute_picker_layout(0, [100.0, 100.0], 24.0, 6.0).is_empty());
        let one = compute_picker_layout(1, [100.0, 50.0], 24.0, 6.0);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0], [88.0, 38.0]);

        let four = compute_picker_layout(4, [200.0, 100.0], 24.0, 6.0);
        assert_eq!(four.len(), 4);
        assert_eq!(four[0][1], four[1][1]);
        assert_eq!(four[2][1], four[3][1]);
        assert!(four[2][1] > four[0][1]);
    }

    #[test]
    fn morph_payload_roundtrip_and_bounds() {
        let enc = encode_morph_payload("occultism");
        assert_eq!(decode_morph_payload(&enc).as_deref(), Some("occultism"));
        assert_eq!(decode_morph_payload(&[]), None);
        assert_eq!(decode_morph_payload(&[0, 0]), None);
        assert_eq!(decode_morph_payload(&[5, 0, b'a', b'b']), None);
        let too_long = "a".repeat(MAX_MOD_ID_BYTES + 10);
        let capped = encode_morph_payload(&too_long);
        assert_eq!(decode_morph_payload(&capped).unwrap().len(), MAX_MOD_ID_BYTES);
    }

    #[test]
    fn can_craft_in_dimensions_matches_upstream() {
        assert!(!can_craft_in_dimensions(1, 1));
        assert!(can_craft_in_dimensions(2, 1));
        assert!(can_craft_in_dimensions(2, 2));
        assert!(can_craft_in_dimensions(3, 3));
    }

    #[test]
    fn tooltip_localized_shift_hint_and_empty_name_skip() {
        let entries = vec![
            ("botania".into(), "".into()),
            ("botania".into(), "Lexica Botania".into()),
        ];
        let closed = build_tooltip_lines_localized(&entries, false, Some("Appuyez sur MAJ"));
        assert_eq!(closed, vec![("Appuyez sur MAJ".into(), COLOR_GRAY)]);

        let fallback = build_tooltip_lines_localized(&entries, false, Some(""));
        assert!(fallback[0].0.contains("SHIFT"));

        let open = build_tooltip_lines_localized(&entries, true, Some("Appuyez sur MAJ"));
        assert_eq!(
            open,
            vec![
                ("Botania".into(), COLOR_AQUA),
                ("  - Lexica Botania".into(), COLOR_WHITE),
            ]
        );
    }

    #[test]
    fn resolve_defined_mod_key_ignores_empty_string() {
        let cfg = Config::default();
        assert_eq!(
            resolve_defined_mod_key(&cfg, Some("botania0"), "botania:lexicon"),
            "botania0"
        );
        assert_eq!(
            resolve_defined_mod_key(&cfg, Some(""), "thermalexpansion:guide_book"),
            "thermalfoundation"
        );
        assert_eq!(
            resolve_defined_mod_key(&cfg, None, "occultism:dictionary_of_spirits"),
            "occultism"
        );
    }

    #[test]
    fn find_index_for_mod_prefers_exact_defined_mod() {
        let cfg = Config::default();
        let tome = TomeState {
            active: None,
            stored: vec![
                BookEntry {
                    item_id: "botania:petal_book".into(),
                    defined_mod: "botania0".into(),
                    display_name: "Petal Guide".into(),
                },
                BookEntry {
                    item_id: "botania:lexicon".into(),
                    defined_mod: "botania".into(),
                    display_name: "Lexica Botania".into(),
                },
            ],
            custom_tome_name: None,
        };
        assert_eq!(tome.find_index_for_mod(&cfg, "botania"), Some(1));
        assert_eq!(tome.find_index_for_mod(&cfg, "botania0"), Some(0));
        assert_eq!(tome.find_index_for_mod(&cfg, "occultism"), None);
    }

    #[test]
    fn unique_defined_mod_stops_after_99_suffixes() {
        let mut existing = vec!["botania".to_string()];
        for i in 0..100 {
            existing.push(format!("botania{i}"));
        }
        assert_eq!(unique_defined_mod(&existing, "botania"), "botania98");
    }

    #[test]
    fn picker_layout_caps_columns_at_seven() {
        let slots = compute_picker_layout(10, [200.0, 200.0], 20.0, 4.0);
        assert_eq!(slots.len(), 10);
        // ceil(sqrt(10)) = 4 -> 3 rows (4, 4, 2)
        assert_eq!(slots[0][1], slots[3][1]);
        assert!(slots[4][1] > slots[0][1]);
        assert!(slots[8][1] > slots[4][1]);

        let many = compute_picker_layout(64, [200.0, 200.0], 16.0, 2.0);
        assert_eq!(many.len(), 64);
        // Capped at 7 columns: slot 0..6 on row 0, slot 7 on row 1.
        assert_eq!(many[0][1], many[6][1]);
        assert!(many[7][1] > many[0][1]);
    }

    #[test]
    fn edge_cases_for_unmorph_extract_and_display_name() {
        let cfg = Config::default();
        let mut tome = TomeState::new();
        assert!(!tome.unmorph(&cfg));
        assert!(tome.extract_active().is_none());
        assert_eq!(tome.display_name(), "Akashic Tome");
        assert_eq!(format_mod_display_name(""), "");
        assert_eq!(format_mod_display_name("applied-energistics_2"), "Applied Energistics 2");
        assert_eq!(format_morphed_name(Some(""), "Lexica Botania"), "Akashic Tome (§aLexica Botania§r)");
    }

    #[test]
    fn all_default_whitelisted_items_and_blacklists_match_upstream() {
        let cfg = Config::default();
        for &id in DEFAULT_WHITELISTED_ITEMS {
            let (base, dmg) = match id.rsplit_once(':') {
                Some((rest, d)) if d.chars().all(|c| c.is_ascii_digit()) => {
                    (rest, d.parse::<u32>().unwrap())
                }
                _ => (id, 0),
            };
            assert!(is_target(&cfg, base, dmg, false, false), "expected whitelisted: {id}");
        }
        for &id in DEFAULT_BLACKLISTED_ITEMS {
            assert!(!is_target(&cfg, id, 0, false, false), "expected blacklisted: {id}");
        }
        for &(alias, target) in DEFAULT_MOD_ALIASES {
            assert_eq!(get_mod_or_alias(&cfg, alias), target);
        }
    }
}
