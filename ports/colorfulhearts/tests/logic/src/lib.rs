#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    fn base_snap() -> HudSnapshot {
        HudSnapshot {
            tick: 100,
            millis: 2000,
            health: 20.0,
            max_health: 20.0,
            absorption: 0.0,
            armor: 10,
            food: 20,
            saturation: 5.0,
            effect: HeartEffect::Normal,
            regeneration: false,
            hunger: false,
            hardcore: false,
            damage_cooldown: false,
            air: 300,
            max_air: 300,
            under_water: false,
            vehicle_hearts: 0,
        }
    }

    #[test]
    fn mod_id_and_default_palettes_match_upstream() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("UPPER"));
        assert_eq!(DEFAULT_HEALTH_COLORS.len(), 10);
        assert_eq!(DEFAULT_HEALTH_COLORS[0], 0xF06E14);
        assert_eq!(DEFAULT_HEALTH_COLORS[9], 0xEBEBFF);
        assert_eq!(DEFAULT_ABSORPTION_COLORS.len(), 10);
        assert_eq!(DEFAULT_ABSORPTION_COLORS[0], 0xE1FA9B);
        assert_eq!(DEFAULT_ABSORPTION_COLORS[9], 0xEBFFFA);
        assert_eq!(DEFAULT_HEALTH_POISONED_COLOR, 0x739B00);
        assert_eq!(DEFAULT_HEALTH_WITHERED_COLOR, 0x0F0F0F);
        assert_eq!(DEFAULT_HEALTH_FROZEN_COLOR, 0x3E70E6);
        assert_eq!(DEFAULT_ABSORPTION_POISONED_COLORS, [0xBFF230, 0x7AA15A]);
        assert_eq!(DEFAULT_ABSORPTION_WITHERED_COLORS, [0x787061, 0x73625C]);
        assert_eq!(DEFAULT_ABSORPTION_FROZEN_COLORS, [0x90D136, 0x36D183]);
    }

    #[test]
    fn hex_color_parse_and_format() {
        assert_eq!(parse_hex_color("#F06E14"), Some(0xF06E14));
        assert_eq!(parse_hex_color("f06e14"), Some(0xF06E14));
        assert_eq!(parse_hex_color(" #0a0b0c "), Some(0x0A0B0C));
        assert_eq!(parse_hex_color("#12345"), None);
        assert_eq!(parse_hex_color("#1234567"), None);
        assert_eq!(parse_hex_color("#GGGGGG"), None);
        assert_eq!(format_hex_color(0x000F0F), "#000F0F");
        assert_eq!(format_hex_color(0xFFF06E14), "#F06E14");
    }

    #[test]
    fn toml_roundtrip_and_resilience() {
        let mut cfg = ColorfulConfig::default();
        cfg.enabled = false;
        cfg.health_vanilla_hearts = false;
        cfg.absorption_vanilla_hearts = false;
        cfg.health_colors[0] = 0x123456;
        cfg.health_poisoned_colors = vec![0xAA0000, 0x00AA00];
        let toml = cfg.to_toml();
        let parsed = ColorfulConfig::parse_toml(&toml);
        assert_eq!(parsed, cfg);

        // Multi-line array + comments + invalid hex entries ignored cleanly
        let messy = r##"
            # top comment
            enabled = true
            [health]
            vanillaHearts = false # inline comment
            colors = [
                "#FF0000",
                "#BADHEX",
                "#00FF00",
            ]
        "##;
        let p2 = ColorfulConfig::parse_toml(messy);
        assert!(p2.enabled);
        assert!(!p2.health_vanilla_hearts);
        assert_eq!(p2.health_colors, vec![0xFF0000, 0x00FF00]);
    }

    #[test]
    fn max_absorption_row_matches_upstream() {
        assert_eq!(max_absorption_row(20), 20);
        assert_eq!(max_absorption_row(19), 20);
        assert_eq!(max_absorption_row(40), 20);
        assert_eq!(max_absorption_row(18), 22);
        assert_eq!(max_absorption_row(17), 22);
        assert_eq!(max_absorption_row(10), 30);
        assert_eq!(max_absorption_row(1), 38);
    }

    #[test]
    fn calculate_hearts_normal_and_tier_wrap() {
        let cfg = ColorfulConfig::default();

        // 20/20 HP -> 10 container-backed vanilla red full hearts
        let s20 = calculate_hearts(&cfg, HeartEffect::Normal, 20, 20, 0);
        for i in 0..10 {
            let st = s20[i].as_ref().unwrap();
            assert_eq!(st.layers.len(), 2);
            assert_eq!(st.layers[0].paint, HeartPaint::Container);
            assert_eq!(
                st.layers[1].paint,
                HeartPaint::Vanilla {
                    effect: HeartEffect::Normal,
                    absorbing: false
                }
            );
            assert!(!st.layers[1].half);
        }
        assert!(s20[10].is_none());

        // 25/40 HP -> 2 full orange (tier 1), 1 half orange over red, 7 full red (all container-backed)
        let s25 = calculate_hearts(&cfg, HeartEffect::Normal, 25, 40, 0);
        let orange = HeartPaint::BakedSprite {
            slug: "health",
            index: 0,
        };
        let red = HeartPaint::Vanilla {
            effect: HeartEffect::Normal,
            absorbing: false,
        };
        assert_eq!(s25[0].as_ref().unwrap().layers[0].paint, HeartPaint::Container);
        assert_eq!(s25[0].as_ref().unwrap().layers[1].paint, orange);
        assert_eq!(s25[1].as_ref().unwrap().layers[1].paint, orange);
        assert_eq!(s25[2].as_ref().unwrap().layers.len(), 3);
        assert_eq!(s25[2].as_ref().unwrap().layers[0].paint, HeartPaint::Container);
        assert_eq!(s25[2].as_ref().unwrap().layers[1].paint, red);
        assert_eq!(s25[2].as_ref().unwrap().layers[2].paint, orange);
        assert!(s25[2].as_ref().unwrap().layers[2].half);
        assert_eq!(s25[3].as_ref().unwrap().layers[1].paint, red);
        assert_eq!(s25[9].as_ref().unwrap().layers[1].paint, red);

        // 40/40 HP -> all 10 baked orange over containers
        let s40 = calculate_hearts(&cfg, HeartEffect::Normal, 40, 40, 0);
        for i in 0..10 {
            assert_eq!(s40[i].as_ref().unwrap().layers[0].paint, HeartPaint::Container);
            assert_eq!(s40[i].as_ref().unwrap().layers[1].paint, orange);
        }

        // Wrapping past all 11 entries (220 HP = last color, 222 HP = wraps back to vanilla red on top)
        let s222 = calculate_hearts(&cfg, HeartEffect::Normal, 222, 240, 0);
        let last = HeartPaint::BakedSprite {
            slug: "health",
            index: 9,
        };
        assert_eq!(s222[0].as_ref().unwrap().layers[0].paint, HeartPaint::Container);
        assert_eq!(s222[0].as_ref().unwrap().layers[1].paint, red);
        assert_eq!(s222[1].as_ref().unwrap().layers[1].paint, last);
    }

    #[test]
    fn calculate_hearts_without_vanilla_first_row() {
        let mut cfg = ColorfulConfig::default();
        cfg.health_vanilla_hearts = false;
        let s20 = calculate_hearts(&cfg, HeartEffect::Normal, 20, 20, 0);
        assert_eq!(s20[0].as_ref().unwrap().layers[0].paint, HeartPaint::Container);
        assert_eq!(
            s20[0].as_ref().unwrap().layers[1].paint,
            HeartPaint::BakedSprite {
                slug: "health",
                index: 0
            }
        );
    }

    #[test]
    fn calculate_hearts_half_health_and_half_container() {
        let cfg = ColorfulConfig::default();
        let s = calculate_hearts(&cfg, HeartEffect::Normal, 15, 19, 0);
        // Slot 7 has 15th HP (half red over full container)
        let slot7 = s[7].as_ref().unwrap();
        assert_eq!(slot7.layers.len(), 2);
        assert_eq!(slot7.layers[0].paint, HeartPaint::Container);
        assert!(slot7.layers[1].half);
        // Slot 8 is empty full container
        assert_eq!(s[8].as_ref().unwrap().layers.len(), 1);
        assert_eq!(s[8].as_ref().unwrap().layers[0].paint, HeartPaint::Container);
        // Slot 9 is empty half container (19 max HP)
        assert_eq!(s[9].as_ref().unwrap().layers.len(), 1);
        assert_eq!(
            s[9].as_ref().unwrap().layers[0].paint,
            HeartPaint::ContainerHalf
        );

        // Full health on odd max HP (19/19) -> slot 9 has ContainerHalf behind half heart!
        let s19 = calculate_hearts(&cfg, HeartEffect::Normal, 19, 19, 3);
        let slot9 = s19[9].as_ref().unwrap();
        assert_eq!(slot9.layers.len(), 2);
        assert_eq!(slot9.layers[0].paint, HeartPaint::ContainerHalf);
        assert!(slot9.layers[1].half);
        // Odd absorption (3) -> slot 11 has ContainerHalf behind half gold heart!
        let aslot1 = s19[11].as_ref().unwrap();
        assert_eq!(aslot1.layers.len(), 2);
        assert_eq!(aslot1.layers[0].paint, HeartPaint::ContainerHalf);
        assert!(aslot1.layers[1].half);
    }

    #[test]
    fn calculate_hearts_absorption_and_low_max_health() {
        let cfg = ColorfulConfig::default();
        // 20 max HP + 24 absorption -> absorption starts at slot 10, wraps tier 1 over vanilla gold
        let s = calculate_hearts(&cfg, HeartEffect::Normal, 20, 20, 24);
        let gold = HeartPaint::Vanilla {
            effect: HeartEffect::Normal,
            absorbing: true,
        };
        let tier1 = HeartPaint::BakedSprite {
            slug: "absorbing",
            index: 0,
        };
        assert_eq!(s[10].as_ref().unwrap().layers[0].paint, HeartPaint::Container);
        assert_eq!(s[10].as_ref().unwrap().layers[1].paint, tier1);
        assert_eq!(s[11].as_ref().unwrap().layers[1].paint, tier1);
        assert_eq!(s[12].as_ref().unwrap().layers[1].paint, gold);
        assert_eq!(s[19].as_ref().unwrap().layers[1].paint, gold);

        // 10 max HP -> absorption starts right after slot 4 (at slot 5 on row 0!)
        let s10 = calculate_hearts(&cfg, HeartEffect::Normal, 10, 10, 8);
        assert!(s10[4].is_some());
        assert_eq!(s10[5].as_ref().unwrap().layers[1].paint, gold);
        assert_eq!(s10[8].as_ref().unwrap().layers[1].paint, gold);
        assert!(s10[9].is_none());
    }

    #[test]
    fn status_effect_palettes_use_vanilla_or_baked_or_tinted() {
        let mut cfg = ColorfulConfig::default();
        // Default single poisoned health color -> vanilla poisoned sprite
        assert_eq!(
            cfg.health_drawings(HeartEffect::Poisoned),
            vec![HeartPaint::Vanilla {
                effect: HeartEffect::Poisoned,
                absorbing: false
            }]
        );
        // Default poisoned absorption -> 2 baked alternating sprites
        assert_eq!(
            cfg.absorption_drawings(HeartEffect::Poisoned),
            vec![
                HeartPaint::BakedSprite {
                    slug: "absorbing_poisoned",
                    index: 0
                },
                HeartPaint::BakedSprite {
                    slug: "absorbing_poisoned",
                    index: 1
                },
            ]
        );
        // Custom health withered color -> TintedTexture
        cfg.health_withered_colors = vec![0x445566];
        assert_eq!(
            cfg.health_drawings(HeartEffect::Withered),
            vec![HeartPaint::TintedTexture {
                category: "health/withered",
                rgb: 0x445566
            }]
        );
    }

    #[test]
    fn hud_layout_keeps_armor_row_compact_at_high_hp() {
        let cfg = ColorfulConfig::default();
        let mut hud = HealthHudState::new();
        let mut snap = base_snap();
        snap.health = 100.0;
        snap.max_health = 100.0;
        snap.absorption = 0.0;
        snap.armor = 20;

        let elems = hud.layout(&cfg, &snap, 427, 240);
        // y_base = 240 - 39 = 201; compact 1-row hearts -> armor at 191!
        let armor_ys: Vec<i32> = elems
            .iter()
            .filter_map(|e| match &e.draw {
                ResolvedDraw::Sprite { sprite, .. } if sprite.starts_with("hud/armor_") => Some(e.y),
                _ => None,
            })
            .collect();
        assert_eq!(armor_ys.len(), 10);
        assert!(armor_ys.iter().all(|&y| y == 191));

        // Add absorption -> 2 compact rows -> armor at 181!
        snap.absorption = 10.0;
        let elems2 = hud.layout(&cfg, &snap, 427, 240);
        let armor_y2 = elems2
            .iter()
            .find_map(|e| match &e.draw {
                ResolvedDraw::Sprite { sprite, .. } if sprite.starts_with("hud/armor_") => Some(e.y),
                _ => None,
            })
            .unwrap();
        assert_eq!(armor_y2, 181);
    }

    #[test]
    fn hud_layout_regen_bounce_hardcore_and_bubbles() {
        let cfg = ColorfulConfig::default();
        let mut hud = HealthHudState::new();
        let mut snap = base_snap();
        snap.tick = 3; // regen_idx = 3 % 25 = 3
        snap.regeneration = true;
        snap.hardcore = true;
        snap.under_water = true;
        snap.air = 150;

        let elems = hud.layout(&cfg, &snap, 427, 240);
        assert!(elems.iter().any(|e| matches!(
            &e.draw,
            ResolvedDraw::Sprite { sprite, .. } if sprite.contains("hardcore")
        )));
        // Heart slot 3 (x = 427/2 - 91 + 24 = 146) should bounce to y_base - 2 = 199
        let slot3_y = elems
            .iter()
            .find(|e| e.x == 146 && matches!(&e.draw, ResolvedDraw::Sprite { sprite, .. } if sprite.starts_with("hud/heart/")))
            .map(|e| e.y)
            .unwrap();
        assert_eq!(slot3_y, 199);
        assert!(elems.iter().any(|e| matches!(
            &e.draw,
            ResolvedDraw::Sprite { sprite, .. } if sprite.starts_with("hud/air")
        )));
    }

    #[test]
    fn hud_blink_triggers_on_damage() {
        let mut hud = HealthHudState::new();
        let mut snap = base_snap();
        hud.tick_health(&snap);
        snap.tick = 101;
        snap.health = 16.0;
        snap.damage_cooldown = true;
        hud.tick_health(&snap);
        assert_eq!(hud.health_blink_time, 121);
        assert!(hud.heart_blink(104)); // (121 - 104) / 3 % 2 == 5 % 2 == 1
        assert!(!hud.heart_blink(101)); // (121 - 101) / 3 % 2 == 6 % 2 == 0
    }

    #[test]
    fn overlay_and_screen_blend_match_image_utils() {
        assert_eq!(overlay_blend_pixel([120, 120, 120, 0], 0xFF0000), [120, 120, 120, 0]);
        assert_eq!(overlay_blend_pixel([128, 128, 128, 255], 0xF06E14), [241, 111, 21, 255]);
        assert_eq!(overlay_blend_pixel([64, 64, 64, 255], 0xFFFFFF), [128, 128, 128, 255]);
        // Exact upstream ImageUtils order: 2 * ((c * k) / 255), NOT (2 * c * k) / 255.
        // c=100, k=100 => (10000 / 255) * 2 = 39 * 2 = 78 (not 20000 / 255 = 78)
        // c=127, k=100 => (12700 / 255) * 2 = 49 * 2 = 98 (not 25400 / 255 = 99)
        assert_eq!(overlay_blend_pixel([127, 127, 127, 255], 0x646464), [98, 98, 98, 255]);
        assert_eq!(screen_blend_pixel([0, 0, 0, 0], [10, 20, 30, 255]), [10, 20, 30, 255]);
        assert_eq!(screen_blend_pixel([100, 100, 100, 255], [10, 20, 30, 0]), [100, 100, 100, 255]);
        assert_eq!(screen_blend_pixel([100, 100, 100, 255], [255, 0, 128, 255]), [255, 100, 178, 255]);
    }

    #[test]
    fn bubble_pop_sound_fires_once_per_popping_bubble_and_resets_above_water() {
        let cfg = ColorfulConfig::default();
        let mut hud = HealthHudState::new();
        let mut snap = base_snap();
        snap.under_water = true;
        snap.air = 210; // popping = ceil(2100/300) = 7, full = ceil(2080/300) = 7 -> no pop yet
        hud.layout(&cfg, &snap, 427, 240);
        assert_eq!(hud.bubble_pop_sound, None);

        snap.air = 180; // full = ceil(1780/300) = 6, popping = 6
        snap.air = 182; // full = ceil(1800/300) = 6, popping = ceil(1820/300) = 7 -> pop!
        hud.layout(&cfg, &snap, 427, 240);
        assert!(hud.bubble_pop_sound.is_some());
        assert_eq!(hud.last_bubble_pop_sound, 7);

        // Same popping bubble on next tick must not re-fire.
        hud.layout(&cfg, &snap, 427, 240);
        assert_eq!(hud.bubble_pop_sound, None);

        // Surfacing while air is still refilling resets tracker.
        snap.under_water = false;
        snap.air = 250;
        hud.layout(&cfg, &snap, 427, 240);
        assert_eq!(hud.last_bubble_pop_sound, 0);
    }

    #[test]
    fn hud_layout_handles_zero_food_and_vehicle_riding() {
        let cfg = ColorfulConfig::default();
        let mut hud = HealthHudState::new();
        let mut snap = base_snap();
        snap.food = 0;
        snap.saturation = 0.0;
        snap.tick = 0;
        let elems = hud.layout(&cfg, &snap, 427, 240);
        assert!(elems.iter().any(|e| matches!(&e.draw, ResolvedDraw::Sprite { sprite, .. } if sprite == "hud/food_empty")));

        // Riding a living vehicle hides food row and lifts air bubbles above vehicle hearts.
        snap.vehicle_hearts = 20;
        snap.under_water = true;
        snap.air = 150;
        let elems_riding = hud.layout(&cfg, &snap, 427, 240);
        assert!(!elems_riding.iter().any(|e| matches!(&e.draw, ResolvedDraw::Sprite { sprite, .. } if sprite.starts_with("hud/food_"))));
        assert!(elems_riding.iter().any(|e| matches!(&e.draw, ResolvedDraw::Sprite { sprite, .. } if sprite.starts_with("hud/air"))));
    }

    #[test]
    fn config_helpers_and_preview_strings() {
        assert_eq!(CONFIG_FILE, "colorfulhearts.toml");
        assert_eq!(HeartEffect::Poisoned.as_str(), "poisoned");
        let mut cfg = ColorfulConfig::default();
        assert!(cfg.set_color(false, HeartEffect::Normal, 0, 0xFF12_3456));
        assert_eq!(cfg.health_colors[0], 0x12_3456);
        assert!(!cfg.set_color(false, HeartEffect::Normal, 99, 0x000000));
        assert!(cfg.summary().contains("enabled=true"));
        let preview = format_preview(&cfg, HeartEffect::Normal, 45, 60, 12);
        assert!(preview.contains("rows=2"));
        assert!(preview.contains("over20=5"));
    }

    #[test]
    fn command_parser_handles_all_subcommands() {
        assert!(parse_command_line("say hi").is_none());
        assert_eq!(parse_command_line("colorfulhearts"), Some(Ok(CommandAction::Status)));
        assert_eq!(parse_command_line("ch toggle"), Some(Ok(CommandAction::Toggle)));
        assert_eq!(parse_command_line("colorfulhearts reset"), Some(Ok(CommandAction::Reset)));
        assert_eq!(
            parse_command_line("colorfulhearts vanilla health false"),
            Some(Ok(CommandAction::SetVanilla {
                absorption: false,
                enabled: false
            }))
        );
        assert_eq!(
            parse_command_line("colorfulhearts color absorption poisoned 2 #112233"),
            Some(Ok(CommandAction::SetColor {
                absorption: true,
                effect: HeartEffect::Poisoned,
                index: 1,
                rgb: 0x112233
            }))
        );
        assert_eq!(
            parse_command_line("colorfulhearts preview 85 100 16"),
            Some(Ok(CommandAction::Preview {
                health: 85,
                max_health: 100,
                absorption: 16
            }))
        );
        assert!(parse_command_line("colorfulhearts color health normal 0 #FFFFFF").unwrap().is_err());
        assert!(parse_command_line("colorfulhearts bogus").unwrap().is_err());
    }

    #[test]
    fn air_row_y_positions_for_foot_and_mounted_states() {
        let cfg = ColorfulConfig::default();
        let mut hud = HealthHudState::new();
        let mut snap = base_snap();
        snap.under_water = true;
        snap.air = 150;

        // On foot: food at 201, air at 191
        snap.vehicle_hearts = 0;
        let elems = hud.layout(&cfg, &snap, 427, 240);
        let air_y = elems
            .iter()
            .find_map(|e| match &e.draw {
                ResolvedDraw::Sprite { sprite, .. } if sprite.starts_with("hud/air") => Some(e.y),
                _ => None,
            })
            .unwrap();
        assert_eq!(air_y, 191);

        // Riding 10-heart mount: vehicle row at 201, air at 191
        snap.vehicle_hearts = 10;
        let elems = hud.layout(&cfg, &snap, 427, 240);
        let air_y = elems
            .iter()
            .find_map(|e| match &e.draw {
                ResolvedDraw::Sprite { sprite, .. } if sprite.starts_with("hud/air") => Some(e.y),
                _ => None,
            })
            .unwrap();
        assert_eq!(air_y, 191);

        // Riding 20-heart mount: vehicle rows at 201 and 191, air at 181
        snap.vehicle_hearts = 20;
        let elems = hud.layout(&cfg, &snap, 427, 240);
        let air_y = elems
            .iter()
            .find_map(|e| match &e.draw {
                ResolvedDraw::Sprite { sprite, .. } if sprite.starts_with("hud/air") => Some(e.y),
                _ => None,
            })
            .unwrap();
        assert_eq!(air_y, 181);
    }

    #[test]
    fn blinking_applies_to_all_containers_and_only_old_health_slots() {
        let cfg = ColorfulConfig::default();
        let mut hud = HealthHudState::new();
        let mut snap = base_snap();
        snap.health = 20.0;
        snap.max_health = 20.0;
        snap.absorption = 4.0;
        hud.tick_health(&snap); // sets display_health = 20

        // Take 10 damage -> blink runs until tick + 20
        snap.tick = 101;
        snap.health = 10.0;
        snap.damage_cooldown = true;
        hud.tick_health(&snap);

        // Tick 104: (121 - 104) / 3 % 2 == 1 -> blink=true
        snap.tick = 104;
        snap.damage_cooldown = false;
        let elems = hud.layout(&cfg, &snap, 427, 240);
        let blinking_containers = elems
            .iter()
            .filter(|e| matches!(&e.draw, ResolvedDraw::Sprite { sprite, .. } if sprite == "hud/heart/container_blinking"))
            .count();
        // All 10 health slots + 2 absorption slots should have blinking containers!
        assert_eq!(blinking_containers, 12);

        // Absorption hearts (slots 10..11) must NOT use blinking heart sprite.
        assert!(!elems.iter().any(|e| matches!(
            &e.draw,
            ResolvedDraw::Sprite { sprite, .. } if sprite.starts_with("hud/heart/absorbing_") && sprite.contains("blinking")
        )));
    }
}
