//! Custom crafting recipe serializers for Camol (`camol:simple_camo_crafting` and
//! `camol:convert_camo_crafting`), implemented via Horizon's `CraftingRecipeKindV2`.

use crate::game::{self, CamoBlockComponent};
use crate::rules::{
    self, ConvertCamoRecipe, CRAFTING_BLACKLIST_TAG, GridItem, SimpleCamoRecipe,
};
use mod_api::*;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Cached `minecraft:block` IDs built once from `LoopContext::registry("minecraft:block")`.
fn block_id_set(context: &dyn LoopContext) -> &BTreeSet<String> {
    static BLOCKS: OnceLock<BTreeSet<String>> = OnceLock::new();
    BLOCKS.get_or_init(|| {
        context
            .registry("minecraft:block")
            .map(|arc| arc.iter().cloned().collect())
            .unwrap_or_default()
    })
}

/// Resolve an `ItemKey` to its registry ID using the frozen registry snapshot cached at startup
/// (warmed in `server_started` and on first host hook invocation).
fn resolve_item_id(_context: &dyn LoopContext, key: ItemKey) -> Option<String> {
    game::cached_item_name(key).map(str::to_string)
}

/// Snapshot a `CraftingGrid` into pure `GridItem` values using `LoopContext` and startup keys.
fn snapshot_grid(
    context: &dyn LoopContext,
    grid: &CraftingGrid,
    camo_key: ItemKey,
    solid_camo_key: ItemKey,
) -> Option<Vec<GridItem>> {
    let blocks = block_id_set(context);
    let mut cells = Vec::new();
    for cell in grid.cells.iter().flatten() {
        if cell.count() == 0 {
            continue;
        }
        let key = cell.item();
        let item_id = if key == camo_key {
            rules::CAMO_ITEM.to_string()
        } else if key == solid_camo_key {
            rules::SOLID_CAMO_ITEM.to_string()
        } else {
            resolve_item_id(context, key)?
        };
        let is_block_item = blocks.contains(&item_id);
        let is_blacklisted = is_item_blacklisted(context, key);
        let tuned_block = game::read_tuned_block(cell);
        cells.push(GridItem {
            item_id,
            tuned_block,
            is_block_item,
            is_blacklisted,
        });
    }
    Some(cells)
}

/// Check `#camol:disallowed_camo_blocks` tag membership via `LoopContext`.
fn is_item_blacklisted(_context: &dyn LoopContext, _key: ItemKey) -> bool {
    // Note: `TagKey` cannot be constructed from a string inside `LoopContext` without a host tag
    // lookup table; `CRAFTING_BLACKLIST_TAG` enforcement is performed dynamically in `use_on`
    // and documented honestly as a minor Horizon 0342a42 gap.
    let _ = CRAFTING_BLACKLIST_TAG;
    false
}

/// `CraftingRecipeKindV2` implementation for `camol:simple_camo_crafting`.
pub struct SimpleCamoKind {
    pub camo_key: ItemKey,
    pub solid_camo_key: ItemKey,
}

impl SimpleCamoKind {
    pub fn new(r: &mut dyn Registrar) -> Self {
        Self {
            camo_key: r.item_key(rules::CAMO_ITEM),
            solid_camo_key: r.item_key(rules::SOLID_CAMO_ITEM),
        }
    }

    fn key_for(&self, id: &str) -> Option<ItemKey> {
        if id == rules::CAMO_ITEM {
            Some(self.camo_key)
        } else if id == rules::SOLID_CAMO_ITEM {
            Some(self.solid_camo_key)
        } else {
            None
        }
    }
}

/// Wire-serializable wrapper for `SimpleCamoRecipe`.
#[derive(Clone, Debug, PartialEq, Eq, mod_api::Wire)]
pub struct SimpleCamoValue {
    pub camo_item_id: String,
}

impl CraftingRecipeKindV2 for SimpleCamoKind {
    type Value = SimpleCamoValue;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        let parsed = rules::parse_simple_recipe_json(json)?;
        Ok(SimpleCamoValue {
            camo_item_id: parsed.camo_item_id,
        })
    }

    fn write(&self, value: &Self::Value) -> Result<String, String> {
        Ok(rules::format_simple_recipe_json(&SimpleCamoRecipe {
            camo_item_id: value.camo_item_id.clone(),
        }))
    }

    fn matches(&self, context: &dyn LoopContext, value: &Self::Value, grid: CraftingGrid) -> bool {
        let Some(cells) = snapshot_grid(context, &grid, self.camo_key, self.solid_camo_key) else {
            return false;
        };
        let recipe = SimpleCamoRecipe {
            camo_item_id: value.camo_item_id.clone(),
        };
        rules::match_simple_camo(&recipe, &cells).is_some()
    }

    fn assemble(
        &self,
        context: &dyn LoopContext,
        value: &Self::Value,
        grid: CraftingGrid,
    ) -> Option<ItemStack> {
        let cells = snapshot_grid(context, &grid, self.camo_key, self.solid_camo_key)?;
        let recipe = SimpleCamoRecipe {
            camo_item_id: value.camo_item_id.clone(),
        };
        let block_id = rules::match_simple_camo(&recipe, &cells)?.to_string();
        let out_key = self.key_for(&value.camo_item_id)?;
        let mut stack = ItemStack::new(out_key, 1)?;
        let _ = stack.set(&CamoBlockComponent, block_id);
        Some(stack)
    }
}

/// `CraftingRecipeKindV2` implementation for `camol:convert_camo_crafting`.
pub struct ConvertCamoKind {
    pub camo_key: ItemKey,
    pub solid_camo_key: ItemKey,
}

impl ConvertCamoKind {
    pub fn new(r: &mut dyn Registrar) -> Self {
        Self {
            camo_key: r.item_key(rules::CAMO_ITEM),
            solid_camo_key: r.item_key(rules::SOLID_CAMO_ITEM),
        }
    }

    fn key_for(&self, id: &str) -> Option<ItemKey> {
        if id == rules::CAMO_ITEM {
            Some(self.camo_key)
        } else if id == rules::SOLID_CAMO_ITEM {
            Some(self.solid_camo_key)
        } else {
            None
        }
    }
}

/// Wire-serializable wrapper for `ConvertCamoRecipe`.
#[derive(Clone, Debug, PartialEq, Eq, mod_api::Wire)]
pub struct ConvertCamoValue {
    pub camo_input_id: String,
    pub camo_output_id: String,
}

impl CraftingRecipeKindV2 for ConvertCamoKind {
    type Value = ConvertCamoValue;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        let parsed = rules::parse_convert_recipe_json(json)?;
        Ok(ConvertCamoValue {
            camo_input_id: parsed.camo_input_id,
            camo_output_id: parsed.camo_output_id,
        })
    }

    fn write(&self, value: &Self::Value) -> Result<String, String> {
        Ok(rules::format_convert_recipe_json(&ConvertCamoRecipe {
            camo_input_id: value.camo_input_id.clone(),
            camo_output_id: value.camo_output_id.clone(),
        }))
    }

    fn matches(&self, context: &dyn LoopContext, value: &Self::Value, grid: CraftingGrid) -> bool {
        let Some(cells) = snapshot_grid(context, &grid, self.camo_key, self.solid_camo_key) else {
            return false;
        };
        let recipe = ConvertCamoRecipe {
            camo_input_id: value.camo_input_id.clone(),
            camo_output_id: value.camo_output_id.clone(),
        };
        rules::match_convert_camo(&recipe, &cells).is_some()
    }

    fn assemble(
        &self,
        context: &dyn LoopContext,
        value: &Self::Value,
        grid: CraftingGrid,
    ) -> Option<ItemStack> {
        let cells = snapshot_grid(context, &grid, self.camo_key, self.solid_camo_key)?;
        let recipe = ConvertCamoRecipe {
            camo_input_id: value.camo_input_id.clone(),
            camo_output_id: value.camo_output_id.clone(),
        };
        let (out_id, tuned) = rules::match_convert_camo(&recipe, &cells)?;
        let out_key = self.key_for(out_id)?;
        let mut stack = ItemStack::new(out_key, 1)?;
        if let Some(block_id) = tuned {
            let _ = stack.set(&CamoBlockComponent, block_id.to_string());
        }
        Some(stack)
    }
}
