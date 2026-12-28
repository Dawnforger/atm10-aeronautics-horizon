//! Pure domain rules for Domum Ornamentum (zero Horizon types; unit-tested in `tests/logic`).

pub use crate::catalog::{BlockCategory, BlockSpec, CutterGroup, CutterRecipe, BLOCKS, CUTTER_RECIPES};
use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "domum_ornamentum";

/// Light emission level of all 7 framed light blocks (matches `FramedLightBlock.lambda$new$0`).
pub const FRAMED_LIGHT_LEVEL: u8 = 15;

/// Architect's Cutter block id.
pub const ARCHITECTS_CUTTER_ID: &str = "domum_ornamentum:architectscutter";

/// Maximum material slots on any Domum Ornamentum block (`MateriallyTexturedBlockManager`).
pub const MAX_MATERIAL_SLOTS: usize = 2;

/// Key stored inside Horizon item `custom_data` mirroring `domum_ornamentum:texture_data`.
pub const TEXTURE_DATA_KEY: &str = "domum_ornamentum:texture_data";

/// Key stored inside Horizon item `custom_data` for the chosen block-state `type` variant.
pub const VARIANT_DATA_KEY: &str = "domum_ornamentum:variant";

/// Check whether `id` is a syntactically valid Minecraft/Horizon resource identifier.
pub fn is_valid_id(id: &str) -> bool {
    if id.is_empty() {
        return false;
    }
    let valid_path = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b'/'))
    };
    let valid_ns = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.'))
    };
    match id.split_once(':') {
        Some((ns, path)) => valid_ns(ns) && valid_path(path),
        None => valid_path(id),
    }
}

/// Normalize a block/recipe id to include a namespace (`domum_ornamentum:` for bare DO ids,
/// or `minecraft:` when `default_ns` is supplied).
pub fn normalize_id(raw: &str, default_ns: &str) -> Option<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    let full = if trimmed.contains(':') {
        trimmed
    } else {
        format!("{default_ns}:{trimmed}")
    };
    is_valid_id(&full).then_some(full)
}

/// Normalize a Domum Ornamentum block/recipe id, also rewriting `minecraft:<path>`
/// back to `domum_ornamentum:<path>` because Horizon's `<name:id>` argument parser
/// defaults un-namespaced input to `minecraft:`.
fn normalize_do_id(raw: &str) -> Option<String> {
    let norm = normalize_id(raw, MOD_ID)?;
    if let Some(path) = norm.strip_prefix("minecraft:") {
        Some(format!("{MOD_ID}:{path}"))
    } else {
        Some(norm)
    }
}

/// Look up a Domum Ornamentum block spec by full or bare id.
pub fn find_block(id: &str) -> Option<&'static BlockSpec> {
    let norm = normalize_do_id(id)?;
    BLOCKS.iter().find(|b| b.id == norm)
}

/// Look up an Architect's Cutter recipe by full or bare id, or by block id if unambiguous.
pub fn find_recipe(id: &str) -> Option<&'static CutterRecipe> {
    let norm = normalize_do_id(id)?;
    if let Some(r) = CUTTER_RECIPES.iter().find(|r| r.id == norm) {
        return Some(r);
    }
    // Fallback: match block_id only if there is exactly one recipe for that block.
    let mut matched = None;
    for r in &CUTTER_RECIPES {
        if r.block_id == norm {
            if matched.is_some() {
                return None;
            }
            matched = Some(r);
        }
    }
    matched
}

/// Return all Architect's Cutter recipes belonging to `group`.
pub fn recipes_in_group(group: CutterGroup) -> Vec<&'static CutterRecipe> {
    CUTTER_RECIPES.iter().filter(|r| r.group == group).collect()
}

/// Return the number of Architect's Cutter recipes in `group`.
pub fn group_recipe_count(group: CutterGroup) -> usize {
    CUTTER_RECIPES.iter().filter(|r| r.group == group).count()
}

/// Return all available variant `type` names for a block id (empty for non-variant blocks).
pub fn variants_for_block(block_id: &str) -> Vec<&'static str> {
    let Some(norm) = normalize_id(block_id, MOD_ID) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for r in &CUTTER_RECIPES {
        if r.block_id == norm
            && let Some(v) = r.variant
            && !out.contains(&v)
        {
            out.push(v);
        }
    }
    out
}

/// True when `block_id` is one of the 16 floating carpets.
pub fn is_floating_carpet(block_id: &str) -> bool {
    find_block(block_id).is_some_and(|b| b.category == BlockCategory::FloatingCarpet)
}

/// True when `block_id` is one of the 7 framed light blocks.
pub fn is_framed_light(block_id: &str) -> bool {
    find_block(block_id).is_some_and(|b| b.category == BlockCategory::FramedLight)
}

/// True when `block_id` accepts dynamic material slots in the Architect's Cutter.
pub fn is_materially_textured(block_id: &str) -> bool {
    find_block(block_id).is_some_and(|b| b.slot_count > 0)
}

/// Material texture assignment mirroring `domum_ornamentum:texture_data`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextureData {
    pub slots: BTreeMap<String, String>,
}

impl TextureData {
    /// Construct texture data from ordered slot material ids (slot 0 -> `"slot_0"`, slot 1 -> `"slot_1"`).
    pub fn from_slots(slot0: Option<&str>, slot1: Option<&str>) -> Self {
        let mut slots = BTreeMap::new();
        if let Some(s) = slot0 {
            slots.insert("slot_0".to_string(), s.to_string());
        }
        if let Some(s) = slot1 {
            slots.insert("slot_1".to_string(), s.to_string());
        }
        Self { slots }
    }

    /// Encode deterministically as `key=value;key=value` for compact storage/display.
    pub fn encode(&self) -> String {
        self.slots
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Decode a string produced by [`TextureData::encode`].
    pub fn decode(raw: &str) -> Self {
        let mut slots = BTreeMap::new();
        for pair in raw.split(';') {
            if let Some((k, v)) = pair.split_once('=')
                && !k.is_empty()
                && is_valid_id(v)
            {
                slots.insert(k.to_string(), v.to_string());
            }
        }
        Self { slots }
    }

    /// Short human-readable summary of assigned materials (used in tooltips & chat).
    pub fn summary(&self) -> String {
        if self.slots.is_empty() {
            return "default".to_string();
        }
        self.slots
            .iter()
            .map(|(k, v)| {
                let short = v.split_once(':').map(|(_, p)| p).unwrap_or(v);
                format!("{k}: {short}")
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Errors produced when validating or executing an Architect's Cutter operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CutterError {
    InvalidSlot(i32),
    InvalidMaterialId(String),
    UnknownRecipe(String),
    InvalidBatchCount(i32),
    MissingMaterial { slot: u8, tag: &'static str },
}

impl std::fmt::Display for CutterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSlot(s) => write!(f, "Invalid material slot {s} (expected 0 or 1)."),
            Self::InvalidMaterialId(id) => write!(f, "Invalid material block id '{id}'."),
            Self::UnknownRecipe(id) => write!(f, "Unknown Architect's Cutter recipe '{id}'."),
            Self::InvalidBatchCount(n) => write!(f, "Invalid craft count {n} (expected 1..=64)."),
            Self::MissingMaterial { slot, tag } => {
                write!(f, "Material slot {slot} is empty (requires block in #{tag}).")
            }
        }
    }
}

/// A validated Architect's Cutter crafting plan (what to consume and what to produce).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CraftPlan {
    pub recipe_id: &'static str,
    pub output_block_id: &'static str,
    pub output_variant: Option<&'static str>,
    pub batches: u32,
    pub output_count: u32,
    pub materials: Vec<(String, u32)>,
    pub texture_data: TextureData,
}

/// Per-player Architect's Cutter session state (pure data, zero Horizon types).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutterSession {
    pub selected_group: CutterGroup,
    pub recipe_index: usize,
    pub slots: [Option<String>; MAX_MATERIAL_SLOTS],
}

impl Default for CutterSession {
    fn default() -> Self {
        Self {
            selected_group: CutterGroup::Vanilla,
            recipe_index: 0,
            slots: [None, None],
        }
    }
}

impl CutterSession {
    /// Set material slot 0 or 1 to a normalized block id.
    pub fn set_slot(&mut self, slot: i32, raw_material_id: &str) -> Result<String, CutterError> {
        let idx = match slot {
            0 => 0,
            1 => 1,
            other => return Err(CutterError::InvalidSlot(other)),
        };
        let norm = normalize_id(raw_material_id, "minecraft")
            .ok_or_else(|| CutterError::InvalidMaterialId(raw_material_id.to_string()))?;
        self.slots[idx] = Some(norm.clone());
        Ok(norm)
    }

    /// Clear a material slot.
    pub fn clear_slot(&mut self, slot: i32) -> Result<(), CutterError> {
        match slot {
            0 => {
                self.slots[0] = None;
                Ok(())
            }
            1 => {
                self.slots[1] = None;
                Ok(())
            }
            other => Err(CutterError::InvalidSlot(other)),
        }
    }

    /// Select a cutter group and reset the recipe cursor.
    pub fn select_group(&mut self, group: CutterGroup) {
        self.selected_group = group;
        self.recipe_index = 0;
    }

    /// Advance the recipe cursor within the selected group (wraps around).
    pub fn cycle_recipe(&mut self, forward: bool) -> Option<&'static CutterRecipe> {
        let list = recipes_in_group(self.selected_group);
        if list.is_empty() {
            return None;
        }
        if forward {
            self.recipe_index = (self.recipe_index + 1) % list.len();
        } else {
            self.recipe_index = (self.recipe_index + list.len() - 1) % list.len();
        }
        Some(list[self.recipe_index])
    }

    /// Return the currently selected recipe in the active group.
    pub fn current_recipe(&self) -> Option<&'static CutterRecipe> {
        let list = recipes_in_group(self.selected_group);
        if list.is_empty() {
            return None;
        }
        Some(list[self.recipe_index % list.len()])
    }

    /// Compute a validated crafting plan for `recipe_id` and `batches` (1..=64).
    ///
    /// If a material slot is unset, falls back to the block's default material so players
    /// can quickly preview/cut default variants or specify custom materials with `/do set`.
    /// When `require_explicit_slots` is true, unset slots return `CutterError::MissingMaterial`.
    pub fn plan_craft(
        &self,
        recipe_id: &str,
        batches: i32,
        require_explicit_slots: bool,
    ) -> Result<CraftPlan, CutterError> {
        if !(1..=64).contains(&batches) {
            return Err(CutterError::InvalidBatchCount(batches));
        }
        let batches_u = batches as u32;
        let recipe = find_recipe(recipe_id)
            .ok_or_else(|| CutterError::UnknownRecipe(recipe_id.to_string()))?;
        let spec = find_block(recipe.block_id)
            .ok_or_else(|| CutterError::UnknownRecipe(recipe_id.to_string()))?;

        let mut chosen: [Option<String>; 2] = [None, None];
        let mut materials: Vec<(String, u32)> = Vec::new();

        for idx in 0..usize::from(spec.slot_count) {
            let tag = if idx == 0 {
                spec.slot0_tag.unwrap_or("domum_ornamentum:default")
            } else {
                spec.slot1_tag.unwrap_or("domum_ornamentum:default")
            };
            let mat = if let Some(ref s) = self.slots[idx] {
                s.clone()
            } else if require_explicit_slots {
                return Err(CutterError::MissingMaterial {
                    slot: idx as u8,
                    tag,
                });
            } else {
                let def = if idx == 0 {
                    spec.default_slot0
                } else {
                    spec.default_slot1
                };
                def.unwrap_or("minecraft:oak_planks").to_string()
            };
            chosen[idx] = Some(mat.clone());
            // Merge identical materials into one combined consumption line.
            if let Some(existing) = materials.iter_mut().find(|(m, _)| m == &mat) {
                existing.1 += batches_u;
            } else {
                materials.push((mat, batches_u));
            }
        }

        let texture_data = TextureData::from_slots(chosen[0].as_deref(), chosen[1].as_deref());
        Ok(CraftPlan {
            recipe_id: recipe.id,
            output_block_id: recipe.block_id,
            output_variant: recipe.variant,
            batches: batches_u,
            output_count: recipe.count * batches_u,
            materials,
            texture_data,
        })
    }

    /// Format a compact single-line status summary for the player's cutter session.
    pub fn format_status(&self) -> String {
        let s0 = self.slots[0].as_deref().unwrap_or("(default)");
        let s1 = self.slots[1].as_deref().unwrap_or("(default)");
        let cur = self
            .current_recipe()
            .map(|r| format_recipe_short(r))
            .unwrap_or_else(|| "none".to_string());
        format!(
            "Architect's Cutter | group={} | slot0={} | slot1={} | selected={}",
            self.selected_group.slug(),
            s0,
            s1,
            cur
        )
    }
}

/// Format a recipe compactly for chat output.
pub fn format_recipe_short(r: &CutterRecipe) -> String {
    let rid = r.id.split_once(':').map(|(_, p)| p).unwrap_or(r.id);
    match r.variant {
        Some(v) => format!("{rid} -> {} ({v}) x{}", r.block_id, r.count),
        None => format!("{rid} -> {} x{}", r.block_id, r.count),
    }
}

/// Format tooltip lines for a Domum Ornamentum block item.
pub fn tooltip_lines_for_block(block_id: &str, texture_encoded: Option<&str>, variant: Option<&str>) -> Vec<String> {
    let Some(spec) = find_block(block_id) else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    if let Some(v) = variant {
        lines.push(format!("Variant: {}", v.replace('_', " ")));
    }
    if spec.slot_count > 0 {
        if let Some(enc) = texture_encoded {
            let td = TextureData::decode(enc);
            if !td.slots.is_empty() {
                lines.push(format!("Materials: {}", td.summary()));
            }
        } else {
            lines.push(format!("Material slots: {}", spec.slot_count));
        }
    }
    if spec.light_level > 0 {
        lines.push(format!("Light level: {}", spec.light_level));
    }
    if spec.category == BlockCategory::FloatingCarpet {
        lines.push("Floats without support".to_string());
    }
    lines
}
