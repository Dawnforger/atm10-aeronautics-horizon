//! Thin helpers bridging Apothic Attributes rules and Horizon host traits.

use mod_api::*;

use crate::rules::{AttrSentiment, DisplayKind, ModOp};

/// Convert pure `DisplayKind` to Horizon `AttributeTooltip`.
pub fn tooltip_for(display: DisplayKind) -> AttributeTooltip {
    AttributeTooltip {
        display: match display {
            DisplayKind::Ranged => AttributeDisplay::Ranged,
            DisplayKind::Percentage => AttributeDisplay::Percentage,
            DisplayKind::Boolean => AttributeDisplay::Boolean,
        },
        base_modifier: None,
    }
}

/// Convert pure `AttrSentiment` to Horizon `Sentiment`.
pub fn sentiment_for(sentiment: AttrSentiment) -> Sentiment {
    match sentiment {
        AttrSentiment::Positive => Sentiment::Positive,
        AttrSentiment::Negative => Sentiment::Negative,
        AttrSentiment::Neutral => Sentiment::Neutral,
    }
}

/// Convert pure `ModOp` to Horizon `AttributeOperation`.
pub fn op_for(op: ModOp) -> AttributeOperation {
    match op {
        ModOp::AddValue => AttributeOperation::AddValue,
        ModOp::AddMultipliedBase => AttributeOperation::AddMultipliedBase,
        ModOp::AddMultipliedTotal => AttributeOperation::AddMultipliedTotal,
    }
}

/// Read an attribute value from a `LivingRef`, falling back to `default`.
pub fn attr_or(host: &dyn ServerHost, living: LivingRef, id: &str, default: f64) -> f64 {
    living.attribute_value(host, id).unwrap_or(default)
}

/// Resolve an entity network id (`i32`) to a `LivingRef`.
pub fn living_by_id(host: &dyn ServerHost, id: i32) -> Option<LivingRef> {
    if id <= 0 {
        return None;
    }
    let e = host.entity(id as u32)?;
    host.living(e)
}
