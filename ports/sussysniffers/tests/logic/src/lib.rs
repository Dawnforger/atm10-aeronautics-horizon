//! Standalone unit tests for pure-Rust `sussysniffers` rules.

#[path = "../../../mod/src/rules.rs"]
#[allow(dead_code)]
mod rules;

#[cfg(test)]
use rules::{
    BiomeFlags, FAKE_PLAYER_NAME, FAKE_PLAYER_UUID, InteractAction, InteractContext, MOD_ID,
    SnifferData, SnifferVariant, can_dig_when_vehicle, dig_target_block, format_mod_info,
    format_variant_info, head_block, is_default_tame_item, is_valid_id,
    resolve_sniffer_interaction, ridden_input, ridden_rotation, ridden_speed, scaled_dimensions,
    select_variant, suspicious_turns_into, tame_roll_from_seed, tame_roll_succeeds,
    variant_rolls_from_seed,
};

#[test]
fn valid_mod_id_and_fake_player_uuid_match_upstream() {
    assert_eq!(MOD_ID, "sussysniffers");
    assert!(is_valid_id(MOD_ID));
    assert!(!is_valid_id(""));
    assert!(!is_valid_id("Bad ID"));
    assert_eq!(FAKE_PLAYER_NAME, "sussy_sniffer");
    // Exact Java UUID.nameUUIDFromBytes("sussy_sniffer".getBytes(UTF_8))
    assert_eq!(FAKE_PLAYER_UUID, 0x34e6_6ce1_9047_3af1_ae70_b2a4_48ea_e53c);
}

#[test]
fn all_nine_variants_have_exact_upstream_sizes_and_textures() {
    let expected = [
        (SnifferVariant::Default, "default", "sussysniffers:default", 1.0_f32, "minecraft:textures/entity/sniffer/sniffer.png"),
        (SnifferVariant::Dark, "dark", "sussysniffers:dark", 1.02, "sussysniffers:textures/entity/sniffer/dark.png"),
        (SnifferVariant::Purple, "purple", "sussysniffers:purple", 0.8, "sussysniffers:textures/entity/sniffer/purple.png"),
        (SnifferVariant::Azalea, "azalea", "sussysniffers:azalea", 0.95, "sussysniffers:textures/entity/sniffer/azalea.png"),
        (SnifferVariant::Cherry, "cherry", "sussysniffers:cherry", 0.78, "sussysniffers:textures/entity/sniffer/cherry.png"),
        (SnifferVariant::Nether, "nether", "sussysniffers:nether", 0.6, "sussysniffers:textures/entity/sniffer/nether.png"),
        (SnifferVariant::End, "end", "sussysniffers:end", 0.98, "sussysniffers:textures/entity/sniffer/end.png"),
        (SnifferVariant::Sculk, "sculk", "sussysniffers:sculk", 1.1, "sussysniffers:textures/entity/sniffer/sculk.png"),
        (SnifferVariant::Bedrock, "bedrock", "sussysniffers:bedrock", 1.0, "sussysniffers:textures/entity/sniffer/bedrock.png"),
    ];
    assert_eq!(SnifferVariant::ALL.len(), expected.len());
    for (variant, short, full, size, texture) in expected {
        assert_eq!(variant.short_name(), short);
        assert_eq!(variant.id(), full);
        assert!((variant.size() - size).abs() < 1e-6);
        assert_eq!(variant.texture(), texture);
        assert_eq!(SnifferVariant::parse(short), Some(variant));
        assert_eq!(SnifferVariant::parse(full), Some(variant));
        assert!((variant.scale_modifier_amount() - (f64::from(size) - 1.0)).abs() < 1e-6);
    }
    assert_eq!(SnifferVariant::parse("nonexistent"), None);
}

#[test]
fn variant_selection_follows_exact_upstream_priority() {
    let none = BiomeFlags::default();
    let lush = BiomeFlags { is_lush: true, ..none };
    let nether = BiomeFlags { is_nether: true, ..none };
    let end = BiomeFlags { is_end: true, ..none };

    // Bedrock below overrides every biome!
    assert_eq!(
        select_variant("minecraft:bedrock", "minecraft:cherry_grove", lush, true, 0.01, true),
        SnifferVariant::Bedrock
    );
    assert_eq!(
        select_variant("bedrock", "minecraft:deep_dark", nether, true, 0.01, true),
        SnifferVariant::Bedrock
    );

    // Lush biome: 50% azalea, otherwise continues to cherry/deep_dark/etc.
    assert_eq!(
        select_variant("minecraft:moss_block", "minecraft:lush_caves", lush, true, 0.5, false),
        SnifferVariant::Azalea
    );
    assert_eq!(
        select_variant("minecraft:moss_block", "minecraft:cherry_grove", lush, false, 0.5, false),
        SnifferVariant::Cherry
    );

    // Specific biomes
    assert_eq!(
        select_variant("minecraft:grass_block", "minecraft:cherry_grove", none, false, 0.0, false),
        SnifferVariant::Cherry
    );
    assert_eq!(
        select_variant("minecraft:sculk", "minecraft:deep_dark", none, false, 0.0, false),
        SnifferVariant::Sculk
    );
    assert_eq!(
        select_variant("minecraft:netherrack", "minecraft:nether_wastes", nether, false, 0.0, false),
        SnifferVariant::Nether
    );
    assert_eq!(
        select_variant("minecraft:end_stone", "minecraft:the_end", end, false, 0.0, false),
        SnifferVariant::End
    );

    // Rare purple (< 0.05) beats dark/default
    assert_eq!(
        select_variant("minecraft:grass_block", "minecraft:plains", none, false, 0.0499, true),
        SnifferVariant::Purple
    );
    // At exact 0.05 threshold, purple does NOT trigger (strict `< 0.05`)
    assert_eq!(
        select_variant("minecraft:grass_block", "minecraft:plains", none, false, 0.05, true),
        SnifferVariant::Dark
    );
    assert_eq!(
        select_variant("minecraft:grass_block", "minecraft:plains", none, false, 0.5, false),
        SnifferVariant::Default
    );
}

#[test]
fn sniffer_data_tag_roundtrip_and_saddleable_rules() {
    let owner = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210;
    let data = SnifferData {
        variant: SnifferVariant::Sculk,
        owner: Some(owner),
        saddled: true,
    };
    let tags = data.to_tags();
    assert!(tags.contains(&"sussysniffers:variant:sculk".to_string()));
    assert!(tags.contains(&"sussysniffers:saddled".to_string()));

    let (decoded, has_variant) = SnifferData::from_tags(&tags);
    assert!(has_variant);
    assert_eq!(decoded, data);
    assert!(decoded.is_owned_by(owner));
    assert!(!decoded.is_owned_by(owner + 1));

    // isSaddleable: alive && !baby && owner.is_some()
    assert!(decoded.is_saddleable(true, false));
    assert!(!decoded.is_saddleable(false, false));
    assert!(!decoded.is_saddleable(true, true));
    assert!(!SnifferData::default().is_saddleable(true, false));

    let (empty, has_v) = SnifferData::from_tags(&[]);
    assert!(!has_v);
    assert_eq!(empty, SnifferData::default());
}

#[test]
fn interaction_decision_engine_matches_mixin_sniffer() {
    let p1 = 111_u128;
    let p2 = 222_u128;

    // Untamed + tame item in survival -> consume
    assert_eq!(
        resolve_sniffer_interaction(InteractContext {
            data: SnifferData::default(),
            player_uuid: p1,
            alive: true,
            is_baby: false,
            is_creative: false,
            is_tame_item: true,
            is_shears: false,
            is_saddle: false,
        }),
        InteractAction::TameAttempt { consume: true }
    );

    // Untamed + tame item in creative -> do not consume
    assert_eq!(
        resolve_sniffer_interaction(InteractContext {
            data: SnifferData::default(),
            player_uuid: p1,
            alive: true,
            is_baby: false,
            is_creative: true,
            is_tame_item: true,
            is_shears: false,
            is_saddle: false,
        }),
        InteractAction::TameAttempt { consume: false }
    );

    // Untamed + non-tame item -> pass
    assert_eq!(
        resolve_sniffer_interaction(InteractContext {
            data: SnifferData::default(),
            player_uuid: p1,
            alive: true,
            is_baby: false,
            is_creative: false,
            is_tame_item: false,
            is_shears: false,
            is_saddle: true,
        }),
        InteractAction::Pass
    );

    let owned = SnifferData {
        variant: SnifferVariant::Cherry,
        owner: Some(p1),
        saddled: false,
    };

    // Non-owner cannot saddle, unsaddle, or mount
    assert_eq!(
        resolve_sniffer_interaction(InteractContext {
            data: owned,
            player_uuid: p2,
            alive: true,
            is_baby: false,
            is_creative: false,
            is_tame_item: false,
            is_shears: false,
            is_saddle: true,
        }),
        InteractAction::Pass
    );

    // Owner cannot saddle a baby
    assert_eq!(
        resolve_sniffer_interaction(InteractContext {
            data: owned,
            player_uuid: p1,
            alive: true,
            is_baby: true,
            is_creative: false,
            is_tame_item: false,
            is_shears: false,
            is_saddle: true,
        }),
        InteractAction::Pass
    );

    // Owner can saddle an alive adult
    assert_eq!(
        resolve_sniffer_interaction(InteractContext {
            data: owned,
            player_uuid: p1,
            alive: true,
            is_baby: false,
            is_creative: false,
            is_tame_item: false,
            is_shears: false,
            is_saddle: true,
        }),
        InteractAction::EquipSaddle { consume: true }
    );

    let saddled = SnifferData { saddled: true, ..owned };

    // Owner with shears removes saddle & damages shears in survival
    assert_eq!(
        resolve_sniffer_interaction(InteractContext {
            data: saddled,
            player_uuid: p1,
            alive: true,
            is_baby: false,
            is_creative: false,
            is_tame_item: false,
            is_shears: true,
            is_saddle: false,
        }),
        InteractAction::Unsaddle {
            damage_shears: true,
            drop_saddle: true
        }
    );

    // Owner without shears mounts saddled sniffer
    assert_eq!(
        resolve_sniffer_interaction(InteractContext {
            data: saddled,
            player_uuid: p1,
            alive: true,
            is_baby: false,
            is_creative: false,
            is_tame_item: false,
            is_shears: false,
            is_saddle: false,
        }),
        InteractAction::Mount
    );
}

#[test]
fn suspicious_blocks_and_riding_math_match_upstream() {
    assert_eq!(suspicious_turns_into("minecraft:suspicious_sand"), Some("minecraft:sand"));
    assert_eq!(suspicious_turns_into("suspicious_gravel"), Some("minecraft:gravel"));
    assert_eq!(suspicious_turns_into("allthemodium:suspicious_soul_sand"), Some("minecraft:soul_sand"));
    assert_eq!(suspicious_turns_into("allthemodium:suspicious_clay"), Some("minecraft:clay"));
    assert_eq!(suspicious_turns_into("minecraft:dirt"), None);

    assert!(is_default_tame_item("minecraft:pitcher_plant"));
    assert!(is_default_tame_item("torchflower"));
    assert!(!is_default_tame_item("minecraft:wheat"));

    assert!(tame_roll_succeeds(0));
    assert!(!tame_roll_succeeds(1));
    assert!(!tame_roll_succeeds(2));
    assert!(tame_roll_succeeds(3));

    assert!(can_dig_when_vehicle(true, false));
    assert!(!can_dig_when_vehicle(true, true));
    assert!(!can_dig_when_vehicle(false, false));

    // Ridden input: xxa * 0.5, zza > 0 unchanged, zza <= 0 scaled by 0.25
    assert_eq!(ridden_input(1.0, 1.0), [0.5, 0.0, 1.0]);
    assert_eq!(ridden_input(-1.0, -1.0), [-0.5, 0.0, -0.25]);
    assert_eq!(ridden_input(0.0, 0.0), [0.0, 0.0, 0.0]);

    // Speed & rotation
    assert!((ridden_speed(0.1) - 0.12).abs() < 1e-6);
    assert_eq!(ridden_rotation(90.0, 40.0), (90.0, 20.0));

    // Scaling
    let vanilla = [1.9_f32, 1.75, 1.05];
    let nether = scaled_dimensions(vanilla, SnifferVariant::Nether);
    assert!((nether[0] - 1.9 * 0.6).abs() < 1e-5);
    assert!((nether[1] - 1.75 * 0.6).abs() < 1e-5);
    assert!((nether[2] - 1.05 * 0.6).abs() < 1e-5);

    // Head block & dig target (facing south, yaw=0 -> +Z by 2.25)
    assert_eq!(head_block([0.5, 64.0, 0.5], 0.0, 0.0), [0, 64, 2]);
    assert_eq!(dig_target_block([0.5, 64.0, 0.5], 0.0, 0.0), [0, 63, 2]);

    // Command formatting
    let info = format_mod_info(5, 2, 1);
    assert!(info.contains("9 variants"));
    assert!(info.contains("tracked=5"));
    assert!(format_variant_info(SnifferVariant::Sculk).contains("scale=1.10"));
}

#[test]
fn deterministic_rolls_stay_in_range() {
    for seed in 0..1000_u64 {
        let (_lush, purple, _dark) = variant_rolls_from_seed(seed);
        assert!((0.0..1.0).contains(&purple));
        let tame = tame_roll_from_seed(seed);
        assert!(tame < 3);
    }
}
