//! Thin helpers bridging pure `rules` and Horizon host traits.

use crate::rules::{self, SOURCE_JAR_COMPONENT, SOURCE_JAR_NBT_KEY, SourceJarState};
use mod_api::*;

/// Wrapper for reading/writing custom mod data components as raw NBT tags.
pub struct NbtComponent(pub &'static str);

impl Component for NbtComponent {
    type Value = Tag;

    fn id(&self) -> &str {
        self.0
    }

    fn decode(&self, value: &Tag) -> Option<Tag> {
        Some(value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Resolve an item stack's string ID (`namespace:path`).
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Resolve a block state's owning block ID (`namespace:path`).
pub fn block_id(host: &dyn Host, state: BlockState) -> String {
    state.block().id(host)
}

/// Read the stored Source amount from an item stack's `atmcompat:source_contents` component.
pub fn read_stack_source(stack: &ItemStack) -> i32 {
    match stack.get(&NbtComponent(SOURCE_JAR_COMPONENT)) {
        Some(Tag::Int(v)) => rules::clamp_source(v),
        Some(Tag::Long(v)) => rules::clamp_source(v.clamp(0, i32::MAX as i64) as i32),
        _ => 0,
    }
}

/// Write the stored Source amount onto an item stack's `atmcompat:source_contents` component.
pub fn write_stack_source(stack: &mut ItemStack, amount: i32) {
    let clamped = rules::clamp_source(amount);
    if clamped > 0 {
        let _ = stack.set(&NbtComponent(SOURCE_JAR_COMPONENT), Tag::Int(clamped));
    }
}

/// Read the stored Source amount from a block entity NBT compound.
pub fn read_be_source(data: &Compound) -> i32 {
    match data.get(&SOURCE_JAR_NBT_KEY.into()) {
        Some(Tag::Int(v)) => rules::clamp_source(*v),
        Some(Tag::Long(v)) => rules::clamp_source((*v).clamp(0, i32::MAX as i64) as i32),
        _ => 0,
    }
}

/// Build a block entity NBT compound containing the clamped Source integer.
pub fn source_be_compound(amount: i32) -> Compound {
    let mut nbt = Compound::new();
    nbt.insert(SOURCE_JAR_NBT_KEY.into(), Tag::Int(rules::clamp_source(amount)));
    nbt
}

/// Sync the Source Jar block's `fill` state property (`"0"`..=`"11"`) to match `state`.
pub fn sync_jar_fill_state(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    jar: SourceJarState,
) -> bool {
    let Some(current) = level.block_state(host, pos) else {
        return false;
    };
    let Some(next) = current
        .with(&host.block_states(), "fill", jar.fill_property_str())
        .ok()
    else {
        return false;
    };
    if next == current {
        return false;
    }
    level
        .set_block(host, pos, next, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}
