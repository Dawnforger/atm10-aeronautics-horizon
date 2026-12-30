//! Thin helpers bridging `rules` and Horizon host traits.

use mod_api::*;

use crate::rules;

/// Extract a namespaced identifier argument as a `String`.
pub fn arg_id(cmd: &CommandInvocation, name: &str) -> Option<String> {
    match cmd.argument(name)? {
        CommandArgumentValue::Id(id) => Some(format!("{}:{}", id.namespace(), id.path())),
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

/// Extract an integer argument as `i32`.
pub fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    match cmd.argument(name)? {
        CommandArgumentValue::Integer(n) => Some(*n),
        CommandArgumentValue::Long(n) => i32::try_from(*n).ok(),
        _ => None,
    }
}

/// Read `(sting_resist_level, fireproof)` from a stack's `minecraft:custom_data` NBT patch.
pub fn read_uru_defense_tag(stack: &ItemStack) -> (u8, bool) {
    let Some(comps) = stack.components() else { return (0, false) };
    let nbt = comps.as_nbt();
    let custom_key = "minecraft:custom_data".into();
    let custom = match nbt.get(&custom_key) {
        Some(Tag::Compound(c)) => c,
        _ => nbt,
    };
    let level_key = "sgearmetalworks:sting_resist_level".into();
    let level = match custom.get(&level_key) {
        Some(Tag::Byte(b)) => (*b).max(0) as u8,
        Some(Tag::Int(i)) => (*i).clamp(0, i32::from(u8::MAX)) as u8,
        Some(Tag::Short(s)) => (*s).clamp(0, i16::from(u8::MAX)) as u8,
        _ => 0,
    };
    let fire_key = "sgearmetalworks:fireproof".into();
    let fireproof = match custom.get(&fire_key) {
        Some(Tag::Byte(b)) => *b != 0,
        Some(Tag::Int(i)) => *i != 0,
        _ => false,
    };
    (level, fireproof)
}

/// Append clean-room tooltip lines for a molten fluid (shared by buckets and `fluid_tooltip`).
/// Returns the number of lines appended.
pub fn append_fluid_tooltip(fluid: &rules::MoltenFluidDef, lines: &mut Vec<(Text, u32)>) -> usize {
    let before = lines.len();
    let temp_str = if fluid.max_temp == 0 {
        format!("{}+ C", fluid.min_temp)
    } else {
        format!("{}-{} C", fluid.min_temp, fluid.max_temp)
    };
    lines.push((
        Text::literal(format!(
            "Molten {} | Temp: {} | {} ({} mB/unit, {} mB/block)",
            fluid.kind.label(),
            temp_str,
            rules::format_argb(fluid.color),
            fluid.kind.unit_mb(),
            fluid.kind.block_mb(),
        )),
        0xFFFF_AA00,
    ));
    if fluid.infusing_only {
        lines.push((
            Text::literal("Requires infusing onto a Tyrian Steel cast"),
            0xFFAA_00FF,
        ));
    }
    lines.len() - before
}

/// Append clean-room tooltip lines for blueprints, casts, molten buckets, and Uru Metal items.
/// Returns the number of lines appended.
pub fn append_item_tooltip(item_id: &str, lines: &mut Vec<(Text, u32)>) -> usize {
    let before = lines.len();
    if rules::is_blueprint_override(item_id) {
        // Red warning matching EventHandler.itemTooltip (ChatFormatting.RED = 0xFFFF5555).
        lines.push((Text::literal(rules::BLUEPRINT_TOOLTIP_TEXT), 0xFFFF_5555));
    } else if let Some(cast) = rules::find_cast(item_id) {
        if cast.is_mod_cast {
            lines.push((
                Text::literal(format!(
                    "Casts: {} ({}x unit: {} mB metal / {} mB gem)",
                    cast.result_part,
                    cast.material_count,
                    cast.fluid_required_mb(rules::FluidKind::Metal),
                    cast.fluid_required_mb(rules::FluidKind::Gem),
                )),
                0xFFAA_AAAA,
            ));
            lines.push((
                Text::literal(format!(
                    "Gear: {} | Part: {} | Reusable cast",
                    cast.gear_type, cast.part_type
                )),
                0xFF55_FFFF,
            ));
        }
    } else if let Some(fluid) = rules::find_fluid_by_bucket(item_id) {
        append_fluid_tooltip(fluid, lines);
    } else if matches!(
        item_id,
        "sgearmetalworks:uru_metal_ingot"
            | "sgearmetalworks:uru_metal_nugget"
            | "sgearmetalworks:uru_metal_block"
    ) {
        lines.push((
            Text::literal("Melting temp: 3000-30000 C | Trait: Sting Resist & Fireproof"),
            0xFF55_FF55,
        ));
    }
    lines.len() - before
}
