//! Thin Horizon host helpers bridging `rules` and Horizon's mod API traits.

use crate::rules::{
    AlmostUnifiedConfig, DebugConfig, DuplicateConfig, DuplicateReport, PlaceholderConfig,
    RecipeRecord, StartupConfig, StripJob, TagConfig, UnificationConfig, UnificationLookup,
    STRIP_BLOCKS_PER_TICK, detect_duplicates, is_ore_block_id_heuristic, is_ore_block_tag_name,
    should_strip_block,
};
use mod_api::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};

const CFG_UNIFY: &str = "unify.json";
const CFG_DUPLICATES: &str = "duplicates.json";
const CFG_TAGS: &str = "tags.json";
const CFG_PLACEHOLDERS: &str = "placeholders.json";
const CFG_STARTUP: &str = "startup.json";
const CFG_DEBUG: &str = "debug.json";

/// Send a plain chat message to a player.
#[allow(dead_code)]
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Send command success feedback to the originating command source.
pub fn feedback(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

/// Load or initialize all six AlmostUnified JSON config files under `config/almostunified/`.
/// Gracefully falls back to defaults if `config_files()` is unavailable or returns an error.
pub fn load_or_create_configs(host: &dyn Host) -> AlmostUnifiedConfig {
    let fs = host.config_files();
    AlmostUnifiedConfig {
        unify: read_or_write_json::<UnificationConfig>(fs, CFG_UNIFY),
        duplicates: read_or_write_json::<DuplicateConfig>(fs, CFG_DUPLICATES),
        tags: read_or_write_json::<TagConfig>(fs, CFG_TAGS),
        placeholders: read_or_write_json::<PlaceholderConfig>(fs, CFG_PLACEHOLDERS),
        startup: read_or_write_json::<StartupConfig>(fs, CFG_STARTUP),
        debug: read_or_write_json::<DebugConfig>(fs, CFG_DEBUG),
    }
}

fn read_or_write_json<T>(fs: &dyn ConfigFiles, name: &str) -> T
where
    T: serde::Serialize + for<'de> serde::Deserialize<'de> + Default,
{
    let Ok(path) = ConfigPath::new(name) else {
        return T::default();
    };
    match fs.read(&path) {
        Ok(bytes) => {
            if let Ok(text) = std::str::from_utf8(&bytes) {
                AlmostUnifiedConfig::parse_or_default(text)
            } else {
                T::default()
            }
        }
        Err(_) => {
            let value = T::default();
            if let Some(pretty) = AlmostUnifiedConfig::to_pretty_json(&value) {
                let _ = fs.write(&path, pretty.as_bytes());
            }
            value
        }
    }
}

/// Load or initialize only `tags.json` (used during `data_pack_files` before tags are bound).
pub fn load_tags_config(host: &dyn Host) -> TagConfig {
    read_or_write_json::<TagConfig>(host.config_files(), CFG_TAGS)
}

/// Collect all bound item tags and their member item ids from the host's `Tags` service.
pub fn collect_item_tags(host: &dyn Host) -> BTreeMap<String, BTreeSet<String>> {
    let mut out = BTreeMap::new();
    let tags = host.tags();
    let Some(names) = tags.item_tag_names() else {
        return out;
    };
    for name in names {
        let Some(key) = tags.key(&name) else {
            continue;
        };
        let Some(items) = tags.items(key) else {
            continue;
        };
        let mut members = BTreeSet::new();
        for item_key in items {
            let id = item_key.id(host);
            if !id.is_empty() {
                members.insert(id);
            }
        }
        if !members.is_empty() {
            out.insert(name.to_string(), members);
        }
    }
    out
}

/// Collect all bound block tags relevant to stone variants (`c:ores_in_ground/*`) from `Tags`.
pub fn collect_ore_in_ground_block_tags(host: &dyn Host) -> BTreeMap<String, BTreeSet<String>> {
    let mut out = BTreeMap::new();
    let tags = host.tags();
    let Some(names) = tags.block_tag_names() else {
        return out;
    };
    for name in names {
        let name_str = name.to_string();
        if !name_str.starts_with("c:ores_in_ground/") {
            continue;
        }
        let Some(key) = tags.key(&name) else {
            continue;
        };
        let Some(blocks) = tags.blocks(key) else {
            continue;
        };
        let mut members = BTreeSet::new();
        for block_key in blocks {
            let id = block_key.id(host);
            if !id.is_empty() {
                members.insert(id);
            }
        }
        if !members.is_empty() {
            out.insert(name_str, members);
        }
    }
    out
}

/// Snapshot `ItemKey -> canonical item id` and reverse `item id -> ItemKey` for host-less hooks
/// (`crafting_recipe_choice`, `container_loot_filled`, `item_tooltip`).
pub fn collect_item_key_maps(host: &dyn Host) -> (HashMap<ItemKey, String>, HashMap<String, ItemKey>) {
    let mut key_to_name = HashMap::new();
    let mut name_to_key = HashMap::new();
    for key in host.item_keys() {
        let id = key.id(host);
        if !id.is_empty() {
            name_to_key.insert(id.clone(), key);
            key_to_name.insert(key, id);
        }
    }
    (key_to_name, name_to_key)
}

/// Convert a `mod_api::serde_json::Value` from the prebuilt Horizon dylib boundary into
/// this crate's `::serde_json::Value` (different compiled crate instances in `sdk-whole`).
pub fn from_api_json(value: &mod_api::serde_json::Value) -> Option<::serde_json::Value> {
    let text = mod_api::serde_json::to_string(value).ok()?;
    ::serde_json::from_str(&text).ok()
}

/// Convert this crate's `::serde_json::Value` back into `mod_api::serde_json::Value`.
pub fn to_api_json(value: &::serde_json::Value) -> Option<mod_api::serde_json::Value> {
    let text = ::serde_json::to_string(value).ok()?;
    mod_api::serde_json::from_str(&text).ok()
}

/// Run duplicate recipe analysis over every recipe currently loaded on `host`.
pub fn audit_duplicates(
    host: &dyn Host,
    cfg: &AlmostUnifiedConfig,
    lookup: &UnificationLookup,
) -> DuplicateReport {
    let mut records = Vec::new();
    for kind in host.recipe_types().iter() {
        for recipe in host.recipes_of_type(kind).iter() {
            let Some(json) = from_api_json(&recipe.json) else {
                continue;
            };
            records.push(RecipeRecord {
                id: recipe.id.clone(),
                recipe_type: recipe.kind.clone(),
                json,
            });
        }
    }
    detect_duplicates(&records, &cfg.duplicates, lookup.priorities())
}

/// Remap an `ItemStack` to a new item id while preserving its count and data components.
pub fn remap_stack(host: &dyn Host, stack: &ItemStack, target_id: &str) -> Option<ItemStack> {
    let mut nbt = stack.to_nbt(host)?;
    nbt.insert("id".into(), Tag::String(target_id.into()));
    ItemStack::from_nbt(host, &nbt)
}

/// Remap an `ItemStack` to a pre-resolved `ItemKey` without needing `&dyn Host`
/// (used in `container_loot_filled`), preserving count, damage, and component patch.
pub fn remap_stack_with_key(stack: &ItemStack, target_key: ItemKey) -> Option<ItemStack> {
    let mut replaced = ItemStack::new(target_key, stack.count())?;
    if let Some(components) = stack.components() {
        replaced.apply_components(components.as_nbt()).ok()?;
    }
    if let Some(damage) = stack.damage_component() {
        replaced.set_damage(damage);
    }
    Some(replaced)
}

/// Write debug dump text files under `config/almostunified/dumps/`.
/// Returns the number of files written.
pub fn write_debug_dumps(
    host: &dyn Host,
    cfg: &DebugConfig,
    overview: &str,
    tags: &str,
    duplicates: &str,
    unification: &str,
    force: bool,
) -> usize {
    let fs = host.config_files();
    let entries = [
        (force || cfg.dump_overview, "dumps/overview.txt", overview),
        (force || cfg.dump_tags, "dumps/tags.txt", tags),
        (force || cfg.dump_duplicates, "dumps/duplicates.txt", duplicates),
        (force || cfg.dump_unification, "dumps/unification.txt", unification),
    ];
    let mut written = 0usize;
    for (enabled, rel_path, body) in entries {
        if !enabled {
            continue;
        }
        if let Ok(path) = ConfigPath::new(rel_path)
            && fs.write(&path, body.as_bytes()).is_ok()
        {
            written += 1;
        }
    }
    written
}

/// Return whether a block key is in any `c:ores*` tag family or matches the ore heuristic.
pub fn is_ore_block(host: &dyn Host, block_key: BlockKey, block_id: &str) -> bool {
    if let Some(tag_keys) = host.tags().block_tags(block_key) {
        for tk in tag_keys {
            if let Some(ident) = host.tags().name(tk)
                && is_ore_block_tag_name(&ident.to_string())
            {
                return true;
            }
        }
    }
    is_ore_block_id_heuristic(block_id)
}

/// Per-Y-layer cache of block entity positions used by `step_stripper` so we issue
/// one `level.block_entities` box query per Y layer instead of per block.
#[derive(Default)]
pub struct StripLayerCache {
    cached_y: Option<i32>,
    be_positions: BTreeSet<[i32; 3]>,
}

/// Advance an active `StripJob` by up to `STRIP_BLOCKS_PER_TICK` blocks.
/// Returns `(finished, newly_removed)`.
pub fn step_stripper(
    host: &mut dyn ServerHost,
    job: &mut StripJob,
    cache: &mut StripLayerCache,
) -> (bool, u64) {
    let Some(level) = host
        .levels()
        .list_levels()
        .into_iter()
        .find(|l| l.dimension_id() == job.dimension)
    else {
        return (true, 0);
    };
    let Some(air_state) = host.block_state_id("minecraft:air") else {
        return (true, 0);
    };

    let mut newly_removed = 0u64;
    for _ in 0..STRIP_BLOCKS_PER_TICK {
        let Some(pos) = job.next_pos() else {
            return (true, newly_removed);
        };
        if !level.is_loaded(host, pos) {
            continue;
        }
        if cache.cached_y != Some(pos[1]) {
            cache.cached_y = Some(pos[1]);
            cache.be_positions.clear();
            if let Some(entities) = level.block_entities(
                host,
                [job.min_x, pos[1], job.min_z],
                [job.max_x, pos[1], job.max_z],
            ) {
                for be in entities {
                    cache.be_positions.insert(be.pos);
                }
            }
        }
        let Some(block_key) = level.block(host, pos) else {
            continue;
        };
        let block_id = block_key.id(host);
        let is_air = block_id == "minecraft:air"
            || block_id == "minecraft:cave_air"
            || block_id == "minecraft:void_air";
        let is_bedrock = block_id == "minecraft:bedrock";
        let is_ore = is_ore_block(host, block_key, &block_id);
        let has_be = !is_air && !is_bedrock && !is_ore && cache.be_positions.contains(&pos);

        if should_strip_block(is_air, is_bedrock, has_be, is_ore)
            && level
                .set_block(
                    host,
                    pos,
                    air_state,
                    BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
                )
                .unwrap_or(false)
        {
            job.removed += 1;
            newly_removed += 1;
        }
    }
    (job.is_done(), newly_removed)
}
