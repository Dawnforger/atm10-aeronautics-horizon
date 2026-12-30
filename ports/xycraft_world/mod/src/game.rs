//! Thin helpers bridging pure `rules` and Horizon host traits.

use crate::rules::{self, BlockKind, BlockSpec, ItemSpec, MOD_ID};
use mod_api::*;
use std::collections::BTreeMap;

/// All six facing directions for sided lamps and poles.
const DIRECTIONS: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
/// Three block axes for pillars and poles.
const AXES: [&str; 3] = ["x", "y", "z"];

/// Set a block state by id at `pos`.
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else {
        return false;
    };
    level
        .set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        )
        .unwrap_or(false)
}

/// Convert a pure [`BlockSpec`] into a Horizon [`Block`] declaration.
pub fn to_horizon_block(spec: &BlockSpec) -> Block {
    let mut b = Block::new(spec.id.clone(), spec.template).with_item(spec.has_item);
    b.properties = BlockProperties {
        hardness: Some(spec.hardness),
        explosion_resistance: Some(spec.explosion_resistance),
        light: Some(spec.light),
        requires_tool: Some(spec.requires_tool),
        sounds: Some(spec.sounds.to_owned()),
        occludes: Some(spec.occludes),
        ..BlockProperties::default()
    };
    b.redstone_conductor = spec.redstone_conductor;
    b.wall_block = spec.wall_block.clone();
    b.pick_item = spec.pick_item.clone();

    match spec.kind {
        BlockKind::Geyser => {
            let box_shape = vec![rules::GEYSER_SHAPE];
            let shapes = BlockShapes {
                properties: Vec::new(),
                values: BTreeMap::new(),
                default: Some(box_shape),
            };
            b.shapes = Some(shapes.clone());
            b.collision_shapes = Some(shapes);
        }
        BlockKind::PhantomGlass => {
            // Non-colliding decorative glass (walk-through)
            b.collision_shapes = Some(BlockShapes {
                properties: Vec::new(),
                values: BTreeMap::new(),
                default: Some(Vec::new()),
            });
        }
        BlockKind::AluminumPillar | BlockKind::KiviPillar | BlockKind::RgbGlass => {
            // Add `allow_spawns` boolean state property (pillars inherit `axis` from quartz_pillar;
            // RGBGlassBlock mirrors CoreStateProperties.Spawnable).
            b.state_properties
                .insert("allow_spawns".into(), BlockStateProperty::Boolean);
            b.default_state.insert("allow_spawns".into(), "false".into());
        }
        BlockKind::SidedLamp => {
            b.state_properties.insert(
                "direction".into(),
                BlockStateProperty::Enum {
                    values: DIRECTIONS.iter().map(|s| (*s).to_owned()).collect(),
                },
            );
            b.state_properties
                .insert("xl".into(), BlockStateProperty::Boolean);
            b.default_state.insert("direction".into(), "down".into());
            b.default_state.insert("xl".into(), "false".into());
        }
        BlockKind::PillarLamp => {
            b.state_properties.insert(
                "axis".into(),
                BlockStateProperty::Enum {
                    values: AXES.iter().map(|s| (*s).to_owned()).collect(),
                },
            );
            b.state_properties.insert(
                "direction".into(),
                BlockStateProperty::Enum {
                    values: DIRECTIONS.iter().map(|s| (*s).to_owned()).collect(),
                },
            );
            b.state_properties
                .insert("xl".into(), BlockStateProperty::Boolean);
            b.default_state.insert("axis".into(), "y".into());
            b.default_state.insert("direction".into(), "down".into());
            b.default_state.insert("xl".into(), "false".into());
        }
        BlockKind::LampPole => {
            b.state_properties.insert(
                "axis".into(),
                BlockStateProperty::Enum {
                    values: AXES.iter().map(|s| (*s).to_owned()).collect(),
                },
            );
            b.state_properties.insert(
                "direction".into(),
                BlockStateProperty::Enum {
                    values: DIRECTIONS.iter().map(|s| (*s).to_owned()).collect(),
                },
            );
            b.default_state.insert("axis".into(), "y".into());
            b.default_state.insert("direction".into(), "down".into());
        }
        BlockKind::RgbLamp => {
            let light_values: Vec<String> = (0..=15).map(|v| v.to_string()).collect();
            let default_light = if spec.inverted { 15u8 } else { 0u8 };
            b.state_properties.insert(
                "light_value".into(),
                BlockStateProperty::Enum {
                    values: light_values,
                },
            );
            b.state_properties
                .insert("allow_spawns".into(), BlockStateProperty::Boolean);
            b.default_state
                .insert("light_value".into(), default_light.to_string());
            b.default_state.insert("allow_spawns".into(), "false".into());

            let mut values = BTreeMap::new();
            for v in 0u8..=15 {
                values.insert(v.to_string(), v);
            }
            b.state_light = Some(StateLight {
                properties: vec!["light_value".into()],
                values,
                default: Some(default_light),
            });
            b.properties.light = Some(default_light);
        }
        _ => {}
    }

    b
}

/// Convert a pure [`ItemSpec`] into a Horizon [`Item`] declaration.
pub fn to_horizon_item(spec: &ItemSpec) -> Item {
    let mut item = Item::new(spec.id.clone(), spec.template);
    item.max_stack_size = Some(spec.max_stack_size);
    item
}

/// Declare all 7 overworld ore biome modifiers matching `xycraft_world-0.7.53.jar`.
pub fn register_ore_biome_modifiers(r: &mut dyn Registrar) {
    for ore in rules::ORE_FEATURES {
        let modifier = BiomeModifier {
            biomes: vec!["#minecraft:is_overworld".to_owned()],
            operation: BiomeModifierOperation::AddFeatures {
                features: vec![format!("{MOD_ID}:{}", ore.name)],
                step: ore.step.to_owned(),
            },
        };
        let _ = r.declare_biome_modifier(ore.name, modifier);
    }
}
