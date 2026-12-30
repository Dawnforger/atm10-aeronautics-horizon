//! Thin helpers bridging Shiny! rules and Horizon 26.4.1 host traits.

use crate::rules;
use mod_api::*;

/// Data map definition matching `data/shiny/data_maps/entity_type/spawn_chance_map.json`.
///
/// Accepts either `{ "spawnChance": 0.05 }` or a bare numeric float/double/int.
pub struct SpawnChanceMap;

impl DataMap for SpawnChanceMap {
    type Entry = EntityTypeKey;
    type Value = f64;

    fn id(&self) -> &str {
        rules::SPAWN_CHANCE_MAP_ID
    }

    fn decode(&self, value: &Tag) -> Option<f64> {
        let decode_num = |t: &Tag| match t {
            Tag::Double(bits) => rules::validate_chance(f64::from_bits(*bits)),
            Tag::Float(bits) => rules::validate_chance(f64::from(f32::from_bits(*bits))),
            Tag::Int(v) => rules::validate_chance(f64::from(*v)),
            Tag::Long(v) => rules::validate_chance(*v as f64),
            _ => None,
        };
        match value {
            Tag::Compound(map) => {
                let entry = map
                    .iter()
                    .find(|(k, _)| k.to_string_lossy() == "spawnChance")
                    .map(|(_, v)| v)?;
                decode_num(entry)
            }
            other => decode_num(other),
        }
    }
}

/// Convert Horizon's `SpawnReason` into our pure-Rust `rules::ShinySpawnKind`.
pub fn map_spawn_reason(reason: SpawnReason) -> rules::ShinySpawnKind {
    match reason {
        SpawnReason::Natural => rules::ShinySpawnKind::Natural,
        SpawnReason::ChunkGeneration => rules::ShinySpawnKind::ChunkGeneration,
        SpawnReason::SpawnItemUse => rules::ShinySpawnKind::SpawnEgg,
        SpawnReason::Structure => rules::ShinySpawnKind::Structure,
        SpawnReason::Spawner => rules::ShinySpawnKind::Spawner,
        SpawnReason::TrialSpawner => rules::ShinySpawnKind::TrialSpawner,
        SpawnReason::Reinforcement => rules::ShinySpawnKind::Reinforcement,
        SpawnReason::Patrol => rules::ShinySpawnKind::Patrol,
        SpawnReason::Event => rules::ShinySpawnKind::Event,
        SpawnReason::Command => rules::ShinySpawnKind::Command,
        SpawnReason::MobSummoned => rules::ShinySpawnKind::MobSummoned,
        _ => rules::ShinySpawnKind::Other,
    }
}

/// Send feedback to a command source (player chat or console/command feedback).
pub fn reply(host: &mut dyn ServerHost, source: &CommandSource, text: impl Into<String>) {
    let msg = text.into();
    match source {
        CommandSource::Player { player, .. } => {
            let _ = player.tell(host, Text::literal(msg));
        }
        _ => {
            let _ = host.commands().feedback(Text::literal(msg));
        }
    }
}

/// Look up an item key by full resource id (e.g. `"shiny:shiny_axolotl_bucket"`).
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    let ident = Identifier::parse(id).ok()?;
    host.item_key(&ident)
}

/// Return `true` if `entity` already carries the `shiny:shiny` tag.
pub fn is_entity_shiny(host: &dyn Host, entity: EntityRef) -> bool {
    entity
        .tags(host)
        .is_some_and(|tags| rules::has_shiny_tag(&tags))
}

/// Return the canonical entity type id for `entity`.
pub fn entity_kind_id(host: &dyn Host, entity: EntityRef) -> Option<String> {
    entity.kind(host).map(|k| k.id(host))
}

/// Extracts a resource identifier string from a `<kind:id>` command argument,
/// accepting both `CommandArgumentValue::Id` and `CommandArgumentValue::String`.
pub fn command_id_arg(value: &CommandArgumentValue) -> Option<String> {
    match value {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

/// Mark an existing entity as shiny: adds `shiny:shiny` tag, sets/updates display name
/// unless a player-given custom name is present, enables glowing, and optionally chimes.
pub fn mark_shiny(
    host: &mut dyn ServerHost,
    entity: EntityRef,
    kind: &str,
    play_chime: bool,
) -> bool {
    let added = entity.add_tag(host, rules::SHINY_TAG);
    let existing_name = entity
        .custom_name(host)
        .ok()
        .flatten()
        .map(|t| t.plain());
    if rules::should_update_shiny_name(existing_name.as_deref()) {
        let name = rules::display_name_for_kind(kind);
        let _ = entity.set_custom_name(host, Some(Text::literal(name)));
    }
    let _ = entity.set_glowing(host, true);
    if play_chime {
        let _ = entity.play_sound(host, "minecraft:block.amethyst_block.chime", 0.7, 1.35);
    }
    added
}

/// Remove shiny status from an existing entity.
pub fn clear_shiny(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let removed = entity.remove_tag(host, rules::SHINY_TAG);
    if let Ok(Some(name)) = entity.custom_name(host)
        && rules::is_shiny_name(&name.plain())
    {
        let _ = entity.set_custom_name(host, None);
    }
    let _ = entity.set_glowing(host, false);
    removed
}

/// Replace the acting player's held item (survival only; in creative leaves stack unchanged
/// unless empty so creative testing works smoothly).
pub fn replace_held_item(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    new_item_id: &str,
    only_in_survival: bool,
) -> bool {
    if only_in_survival && player.is_creative(host).unwrap_or(false) {
        return true;
    }
    let Some(new_key) = item_key(host, new_item_id) else {
        return false;
    };
    let Some(new_stack) = ItemStack::new(new_key, 1) else {
        return false;
    };
    let slot: u32 = match hand {
        Hand::Main => match player.selected_slot(host) {
            Some(s) => s as u32,
            None => return false,
        },
        Hand::Off => 40,
    };
    player.set_inventory_slot(host, slot, Some(new_stack)).is_ok()
}

/// Compute the center position of the block adjacent to `pos` along `face`.
pub fn adjacent_spawn_pos(pos: [i32; 3], face: [i32; 3]) -> [f64; 3] {
    [
        f64::from(pos[0] + face[0]) + 0.5,
        f64::from(pos[1] + face[1]) + 0.1,
        f64::from(pos[2] + face[2]) + 0.5,
    ]
}
