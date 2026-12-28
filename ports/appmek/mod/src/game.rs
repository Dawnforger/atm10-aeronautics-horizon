//! Thin helpers bridging `rules` and Horizon host traits.

use crate::rules::{CellSpec, ChemicalCellState, format_amount};
use mod_api::*;

/// Component storing custom mod data on an `ItemStack` (`minecraft:custom_data`).
pub const CUSTOM_DATA: &str = "minecraft:custom_data";

/// Key inside `minecraft:custom_data` holding encoded chemical cell contents.
pub const CHEMICALS_KEY: &str = "appmek_chemicals";

/// NBT component accessor matching `occultism-port/mod/src/game.rs`.
pub struct Nbt(pub &'static str);

impl Component for Nbt {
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

/// Resolve an `ItemStack`'s registry id (`"appmek:chemical_storage_cell_1k"`).
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Resolve an `ItemKey` by registry id.
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    let parsed = Identifier::parse(id).ok()?;
    host.item_key(&parsed)
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Read a stack's `minecraft:custom_data` compound, or an empty one if absent.
pub fn custom_data(stack: &ItemStack) -> Compound {
    match stack.get(&Nbt(CUSTOM_DATA)) {
        Some(Tag::Compound(c)) => c,
        _ => Compound::new(),
    }
}

/// Load a `ChemicalCellState` from an `ItemStack` if it is one of the 10 chemical cells.
pub fn load_cell(host: &dyn Host, stack: &ItemStack) -> Option<ChemicalCellState> {
    let id = item_id(host, stack);
    let spec = CellSpec::from_item_id(&id)?;
    let data = custom_data(stack);
    let raw = match data.get(&CHEMICALS_KEY.into()) {
        Some(Tag::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    };
    Some(ChemicalCellState::decode(spec, &raw))
}

/// Write a `ChemicalCellState` back onto an `ItemStack`'s `minecraft:custom_data`.
pub fn save_cell(stack: &mut ItemStack, cell: &ChemicalCellState) {
    let mut data = custom_data(stack);
    let encoded = cell.encode();
    if encoded.is_empty() {
        data.remove(&CHEMICALS_KEY.into());
    } else {
        data.insert(CHEMICALS_KEY.into(), Tag::String(encoded.as_str().into()));
    }
    if data.is_empty() {
        stack.remove(&Nbt(CUSTOM_DATA));
    } else {
        let _ = stack.set(&Nbt(CUSTOM_DATA), Tag::Compound(data));
    }
}

/// Format a concise single-line summary of a chemical cell for chat/command feedback.
pub fn summarize_cell(cell: &ChemicalCellState) -> String {
    let kind = if cell.spec.portable {
        "Portable Chemical Cell"
    } else {
        "ME Chemical Storage Cell"
    };
    let header = format!(
        "{} ({}) | {} / {} bytes | {} / {} types | {:.1} AE/t",
        kind,
        cell.spec.tier.label(),
        cell.used_bytes(),
        cell.spec.total_bytes(),
        cell.used_types(),
        cell.spec.total_types(),
        cell.spec.idle_drain(),
    );
    if cell.is_empty() {
        return format!("{header} | Empty");
    }
    let contents = cell
        .entries()
        .into_iter()
        .map(|(k, v)| format!("{k}: {}", format_amount(v)))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{header} | {contents}")
}
