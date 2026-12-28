//! Thin helpers bridging `rules.rs` and Horizon host traits.

use crate::rules::{
    CONFIGURE_FILES, ConfigBundle, DIR_CROPS, DIR_MOB_SOUL_TYPES, DIR_TIERS, DIR_TYPES,
    FILE_CONFIGURE_AUGMENTS, FILE_CONFIGURE_CROPS, FILE_CONFIGURE_MOB_SOUL_TYPES,
    FILE_CONFIGURE_TIERS, FILE_CONFIGURE_TYPES, MOD_ID, RegistryProbe, ResourceId,
};
use mod_api::*;
use std::collections::BTreeSet;

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Read-only `RegistryProbe` backed by Horizon's `ServerHost`.
pub struct HostProbe<'a> {
    host: &'a dyn ServerHost,
    loaded_mods: BTreeSet<String>,
    items: BTreeSet<String>,
}

impl<'a> HostProbe<'a> {
    /// Snapshot loaded mod IDs and item IDs from `host`.
    pub fn new(host: &'a dyn ServerHost) -> Self {
        let loaded_mods = host.loaded_mod_ids().into_iter().collect();
        let items = host
            .item_ids()
            .into_iter()
            .map(|id| id.to_string())
            .collect();
        Self {
            host,
            loaded_mods,
            items,
        }
    }
}

impl RegistryProbe for HostProbe<'_> {
    fn has_mod(&self, mod_id: &str) -> bool {
        self.loaded_mods.contains(mod_id)
    }

    fn block_exists(&self, id: &ResourceId) -> bool {
        if id.namespace == "minecraft" && id.path == "air" {
            return false;
        }
        self.host.block_state_id(&id.as_string()).is_some()
    }

    fn is_farmland(&self, id: &ResourceId) -> bool {
        // Horizon 0342a42 does not expose Java's `instanceof FarmBlock` hierarchy.
        // Accept registered blocks whose path is `farmland` or ends with `_farmland`.
        self.block_exists(id) && (id.path == "farmland" || id.path.ends_with("_farmland"))
    }

    fn item_exists(&self, id: &ResourceId) -> bool {
        if id.namespace == "minecraft" && id.path == "air" {
            return false;
        }
        self.items.contains(&id.as_string())
    }
}

/// Read all customization JSON files from `config/mysticalcustomization/` via Horizon's
/// mod-scoped `ConfigFiles` service. Auto-creates empty `{}` for missing `configure-*.json`
/// files, matching upstream Mystical Customization loaders.
pub fn read_config_bundle(host: &dyn ServerHost) -> ConfigBundle {
    let files = host.config_files();
    let mut bundle = ConfigBundle::default();

    // Ensure default empty configure-*.json files exist (matches upstream loaders).
    for name in CONFIGURE_FILES {
        let rel = format!("{MOD_ID}/{name}");
        if let Ok(path) = ConfigPath::new(&rel)
            && matches!(files.stat(&path), Ok(None))
        {
            let _ = files.write(&path, b"{}\n");
        }
    }

    bundle.tier_files = read_json_dir(files, DIR_TIERS);
    bundle.type_files = read_json_dir(files, DIR_TYPES);
    bundle.crop_files = read_json_dir(files, DIR_CROPS);
    bundle.mob_soul_type_files = read_json_dir(files, DIR_MOB_SOUL_TYPES);

    bundle.configure_tiers = read_utf8_file(files, FILE_CONFIGURE_TIERS);
    bundle.configure_types = read_utf8_file(files, FILE_CONFIGURE_TYPES);
    bundle.configure_crops = read_utf8_file(files, FILE_CONFIGURE_CROPS);
    bundle.configure_mob_soul_types = read_utf8_file(files, FILE_CONFIGURE_MOB_SOUL_TYPES);
    bundle.configure_augments = read_utf8_file(files, FILE_CONFIGURE_AUGMENTS);

    bundle
}

fn read_utf8_file(files: &dyn ConfigFiles, name: &str) -> Option<String> {
    let rel = format!("{MOD_ID}/{name}");
    let path = ConfigPath::new(&rel).ok()?;
    let bytes = files.read(&path).ok()?;
    String::from_utf8(bytes).ok()
}

fn read_json_dir(files: &dyn ConfigFiles, subdir: &str) -> Vec<(String, String)> {
    let dir_rel = format!("{MOD_ID}/{subdir}");
    let Ok(dir_path) = ConfigPath::new(&dir_rel) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = match files.list(&dir_path, after.as_deref(), CONFIG_LIST_MAX as u32) {
            Ok(p) => p,
            Err(_) => break,
        };
        if page.is_empty() {
            break;
        }
        for entry in &page {
            if entry.stat.kind == ConfigEntryKind::File
                && entry.name.to_ascii_lowercase().ends_with(".json")
            {
                let file_rel = format!("{dir_rel}/{}", entry.name);
                if let Ok(file_path) = ConfigPath::new(&file_rel)
                    && let Ok(bytes) = files.read(&file_path)
                    && let Ok(text) = String::from_utf8(bytes)
                {
                    entries.push((entry.name.clone(), text));
                }
            }
        }
        after = page.last().map(|e| e.name.clone());
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}
