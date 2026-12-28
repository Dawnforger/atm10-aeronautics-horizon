//! Thin helpers bridging `rules.rs` and Horizon host traits.

use crate::rules::{self, ChiselingIndex, IndexStats, CHIPPED_NAMESPACE, RECHISELED_NAMESPACE, RECIPE_TYPE};
use mod_api::*;

/// Runtime snapshot of peer mods and live recipes observed from Horizon.
#[derive(Clone, Debug, Default)]
pub struct SyncSnapshot {
    /// Whether `chipped` is loaded in this process.
    pub chipped_loaded: bool,
    /// Whether `rechiseled` is loaded in this process.
    pub rechiseled_loaded: bool,
    /// Number of `rechiseled:chiseling` recipes returned by `host.recipes_of_type`.
    pub recipes_seen: usize,
    /// Number of recipes that failed to parse as valid chiseling JSON.
    pub recipes_invalid: usize,
    /// Number of registered items in the `chipped:` namespace visible on the host.
    pub chipped_items_registered: usize,
    /// Aggregated index stats after loading live recipes.
    pub stats: IndexStats,
}

/// Inspect the host's loaded mods, items, and `rechiseled:chiseling` recipes and rebuild `index`.
pub fn sync_from_host(host: &dyn Host, index: &mut ChiselingIndex) -> SyncSnapshot {
    let mods = host.loaded_mod_ids();
    let chipped_loaded = mods.iter().any(|m| m == CHIPPED_NAMESPACE);
    let rechiseled_loaded = mods.iter().any(|m| m == RECHISELED_NAMESPACE);
    let chipped_items_registered = host
        .item_ids()
        .iter()
        .filter(|id| id.namespace() == CHIPPED_NAMESPACE)
        .count();

    let mut recipes_seen = 0usize;
    let mut recipes_invalid = 0usize;
    index.clear();

    if rechiseled_loaded {
        for recipe in host.recipes_of_type(RECIPE_TYPE).iter() {
            recipes_seen += 1;
            let raw = recipe.json.to_string();
            match rules::parse_chiseling_recipe_json(&recipe.id, &raw) {
                Ok(parsed) => index.insert_recipe(parsed),
                Err(_) => recipes_invalid += 1,
            }
        }
    }

    SyncSnapshot {
        chipped_loaded,
        rechiseled_loaded,
        recipes_seen,
        recipes_invalid,
        chipped_items_registered,
        stats: index.stats(),
    }
}

/// Send a feedback line to the current command source.
pub fn feedback(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

/// Format a concise single-line status report for `/rechiseled_chipped status`.
pub fn format_status(snap: &SyncSnapshot) -> String {
    format!(
        "rechiseled_chipped: jar_layer=data/rechiseled_chipped/chiseling_recipes ({} upstream recipes, {} chipped items) | chipped={} ({} items) rechiseled={} | seen={} loaded_groups={} unique_items={} duplicates_merged={} invalid={}",
        rules::UPSTREAM_RECIPE_COUNT,
        rules::UPSTREAM_UNIQUE_CHIPPED_ITEMS,
        if snap.chipped_loaded { "yes" } else { "no" },
        snap.chipped_items_registered,
        if snap.rechiseled_loaded { "yes" } else { "no" },
        snap.recipes_seen,
        snap.stats.groups,
        snap.stats.unique_items,
        snap.stats.duplicates_merged,
        snap.recipes_invalid,
    )
}

/// Format a lookup result for `/rechiseled_chipped lookup <item>`.
pub fn format_lookup(item_id: &str, index: &ChiselingIndex) -> String {
    let variants = index.variants_for(item_id, false);
    if variants.is_empty() {
        return format!("rechiseled_chipped: no chiseling variants indexed for {item_id}");
    }
    let preview: Vec<&str> = variants.iter().take(8).map(String::as_str).collect();
    let suffix = if variants.len() > preview.len() {
        format!(" (+{} more)", variants.len() - preview.len())
    } else {
        String::new()
    };
    format!(
        "rechiseled_chipped: {} variant(s) for {item_id}: {}{}",
        variants.len(),
        preview.join(", "),
        suffix
    )
}

/// Format a conversion check result for `/rechiseled_chipped check <from> <to>`.
pub fn format_check(from_item: &str, to_item: &str, index: &ChiselingIndex) -> String {
    if index.can_chisel(from_item, to_item) {
        format!("rechiseled_chipped: OK {from_item} -> {to_item} (1:1)")
    } else {
        format!("rechiseled_chipped: NO shared chiseling group for {from_item} -> {to_item}")
    }
}

/// Format a page of indexed group ids for `/rechiseled_chipped list <page>`.
pub fn format_list(page: usize, index: &ChiselingIndex) -> String {
    const PAGE_SIZE: usize = 10;
    let slice = index.paginate_groups(page, PAGE_SIZE);
    let total = index.stats().groups;
    if slice.is_empty() {
        return format!("rechiseled_chipped: page {page} empty (total groups: {total})");
    }
    format!(
        "rechiseled_chipped: groups page {page} ({} total): {}",
        total,
        slice.join(", ")
    )
}

/// Extract an item id string from a `CommandArgumentValue::Item`.
pub fn item_arg_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}
