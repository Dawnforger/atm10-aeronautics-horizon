//! Pure domain rules for AE2:Crafting Tree (`ae2ct`).
//!
//! Zero Horizon types live in this module; every rule, layout algorithm,
//! wire codec, viewport interaction, tooltip formatter, config parser, and
//! PNG diagram renderer is unit-tested standalone in `tests/logic/`.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces and config paths.
pub const MOD_ID: &str = "ae2ct";

/// Client config filename inside Horizon's `config/` directory.
pub const CONFIG_FILE: &str = "ae2ct-client.toml";

/// Maximum recursion depth when expanding crafting plans to prevent stack
/// overflow on cyclic or malformed pattern graphs.
pub const MAX_TREE_DEPTH: usize = 64;

/// Check whether a namespaced identifier string uses valid ASCII characters.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

// ---------------------------------------------------------------------------
// Config (matches upstream com.neuvillette.ae2ct.Config)
// ---------------------------------------------------------------------------

/// Client configuration matching upstream NeoForge keys and defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Config {
    /// `true`: compact layout, `false`: loose layout (default `false`).
    pub use_compact_tree: bool,
    /// Overlay formatted quantities in exported PNG screenshots (default `false`).
    pub screenshot_show_count: bool,
    /// Filter tree to missing-ingredient branches when opened (default `false`).
    pub show_missing_only_by_default: bool,
}

impl Config {
    /// Exact TOML keys registered upstream and in Horizon Options > Mods.
    pub const KEY_USE_COMPACT_TREE: &'static str = "use_compact_tree";
    pub const KEY_SCREENSHOT_SHOW_COUNT: &'static str = "screenshot_show_count";
    pub const KEY_SHOW_MISSING_ONLY_BY_DEFAULT: &'static str = "show_missing_only_by_default";

    /// Serialize settings to TOML with Horizon port comments.
    pub fn to_toml(self) -> String {
        format!(
            "# Compact layout when true, spaced layout when false\n\
             use_compact_tree = {}\n\
             # Include item counts inside exported screenshots\n\
             screenshot_show_count = {}\n\
             # Default to hiding satisfied ingredients in the missing view\n\
             show_missing_only_by_default = {}\n",
            self.use_compact_tree, self.screenshot_show_count, self.show_missing_only_by_default
        )
    }

    /// Parse a TOML snippet into a `Config`, keeping defaults for absent keys.
    pub fn from_toml(text: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in text.lines() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            let parsed = match val {
                "true" => true,
                "false" => false,
                _ => continue,
            };
            let _ = cfg.set_key(key, parsed);
        }
        cfg
    }

    /// Update a config field by key. Returns `false` for unknown keys.
    pub fn set_key(&mut self, key: &str, value: bool) -> bool {
        match key {
            Self::KEY_USE_COMPACT_TREE => {
                self.use_compact_tree = value;
                true
            }
            Self::KEY_SCREENSHOT_SHOW_COUNT => {
                self.screenshot_show_count = value;
                true
            }
            Self::KEY_SHOW_MISSING_ONLY_BY_DEFAULT => {
                self.show_missing_only_by_default = value;
                true
            }
            _ => false,
        }
    }

    /// Read a config field by key. Returns `None` for unknown keys.
    pub fn get_key(self, key: &str) -> Option<bool> {
        match key {
            Self::KEY_USE_COMPACT_TREE => Some(self.use_compact_tree),
            Self::KEY_SCREENSHOT_SHOW_COUNT => Some(self.screenshot_show_count),
            Self::KEY_SHOW_MISSING_ONLY_BY_DEFAULT => Some(self.show_missing_only_by_default),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Generic Stacks, Patterns & RecipeHelper + binary wire codec
// ---------------------------------------------------------------------------

/// Distinguishes item stacks from fluid stacks for amount formatting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StackKind {
    Item = 0,
    Fluid = 1,
}

impl StackKind {
    fn from_byte(b: u8) -> Result<Self, WireError> {
        match b {
            0 => Ok(Self::Item),
            1 => Ok(Self::Fluid),
            other => Err(WireError::InvalidStackKind(other)),
        }
    }
}

/// Platform-neutral equivalent of AE2's `AEKey`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StackKey {
    pub kind: StackKind,
    pub id: String,
}

impl StackKey {
    pub fn item(id: impl Into<String>) -> Self {
        Self { kind: StackKind::Item, id: id.into() }
    }

    pub fn fluid(id: impl Into<String>) -> Self {
        Self { kind: StackKind::Fluid, id: id.into() }
    }

    /// Short display label derived from the path segment (e.g. `minecraft:iron_ingot` -> `iron_ingot`).
    pub fn short_name(&self) -> &str {
        self.id.split_once(':').map_or(self.id.as_str(), |(_, path)| path)
    }

    /// Compact 2-character badge drawn inside procedural node slots.
    pub fn badge(&self) -> String {
        let name = self.short_name();
        let parts: Vec<&str> = name.split('_').filter(|s| !s.is_empty()).collect();
        if parts.len() >= 2 {
            let a = parts[0].chars().next().unwrap_or('?');
            let b = parts[1].chars().next().unwrap_or('?');
            format!("{}{}", a.to_ascii_uppercase(), b.to_ascii_uppercase())
        } else {
            name.chars().take(2).collect::<String>().to_ascii_uppercase()
        }
    }
}

/// Platform-neutral equivalent of AE2's `GenericStack`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenericStack {
    pub what: StackKey,
    pub amount: i64,
}

impl GenericStack {
    pub fn item(id: impl Into<String>, amount: i64) -> Self {
        Self { what: StackKey::item(id), amount }
    }

    pub fn fluid(id: impl Into<String>, amount: i64) -> Self {
        Self { what: StackKey::fluid(id), amount }
    }
}

/// Platform-neutral equivalent of `RecipeHelper.Recipe`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternRecipe {
    pub inputs: Vec<GenericStack>,
    pub outputs: Vec<GenericStack>,
    pub times: i64,
}

/// Platform-neutral equivalent of `RecipeHelper` attached to a crafting plan summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeHelper {
    pub output: GenericStack,
    pub recipes: Vec<PatternRecipe>,
}

/// Errors produced when decoding a `RecipeHelper` binary buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireError {
    UnexpectedEof,
    VarIntTooLong,
    InvalidUtf8,
    InvalidStackKind(u8),
    NegativeLength(i32),
    LengthTooLarge(usize),
}

const MAX_WIRE_LIST: usize = 65_536;
const MAX_WIRE_STRING: usize = 4_096;

fn write_var_int(out: &mut Vec<u8>, value: i32) {
    let mut v = value as u32;
    loop {
        if (v & !0x7F) == 0 {
            out.push(v as u8);
            return;
        }
        out.push(((v & 0x7F) | 0x80) as u8);
        v >>= 7;
    }
}

fn read_var_int(data: &[u8], cursor: &mut usize) -> Result<i32, WireError> {
    let mut num_read = 0u32;
    let mut result = 0u32;
    loop {
        if num_read >= 5 {
            return Err(WireError::VarIntTooLong);
        }
        let byte = *data.get(*cursor).ok_or(WireError::UnexpectedEof)?;
        *cursor += 1;
        result |= u32::from(byte & 0x7F) << (7 * num_read);
        num_read += 1;
        if (byte & 0x80) == 0 {
            return Ok(result as i32);
        }
    }
}

fn write_var_long(out: &mut Vec<u8>, value: i64) {
    let mut v = value as u64;
    loop {
        if (v & !0x7F) == 0 {
            out.push(v as u8);
            return;
        }
        out.push(((v & 0x7F) | 0x80) as u8);
        v >>= 7;
    }
}

fn read_var_long(data: &[u8], cursor: &mut usize) -> Result<i64, WireError> {
    let mut num_read = 0u32;
    let mut result = 0u64;
    loop {
        if num_read >= 10 {
            return Err(WireError::VarIntTooLong);
        }
        let byte = *data.get(*cursor).ok_or(WireError::UnexpectedEof)?;
        *cursor += 1;
        result |= u64::from(byte & 0x7F) << (7 * num_read);
        num_read += 1;
        if (byte & 0x80) == 0 {
            return Ok(result as i64);
        }
    }
}

fn write_stack(out: &mut Vec<u8>, stack: &GenericStack) {
    out.push(stack.what.kind as u8);
    let bytes = stack.what.id.as_bytes();
    write_var_int(out, bytes.len() as i32);
    out.extend_from_slice(bytes);
    write_var_long(out, stack.amount);
}

fn read_stack(data: &[u8], cursor: &mut usize) -> Result<GenericStack, WireError> {
    let kind_byte = *data.get(*cursor).ok_or(WireError::UnexpectedEof)?;
    *cursor += 1;
    let kind = StackKind::from_byte(kind_byte)?;
    let len_raw = read_var_int(data, cursor)?;
    if len_raw < 0 {
        return Err(WireError::NegativeLength(len_raw));
    }
    let len = len_raw as usize;
    if len > MAX_WIRE_STRING {
        return Err(WireError::LengthTooLarge(len));
    }
    let end = cursor.checked_add(len).ok_or(WireError::UnexpectedEof)?;
    let slice = data.get(*cursor..end).ok_or(WireError::UnexpectedEof)?;
    let id = std::str::from_utf8(slice).map_err(|_| WireError::InvalidUtf8)?.to_owned();
    *cursor = end;
    let amount = read_var_long(data, cursor)?;
    Ok(GenericStack { what: StackKey { kind, id }, amount })
}

impl PatternRecipe {
    pub fn encode(&self, out: &mut Vec<u8>) {
        write_var_int(out, self.inputs.len() as i32);
        for inp in &self.inputs {
            write_stack(out, inp);
        }
        write_var_int(out, self.outputs.len() as i32);
        for outp in &self.outputs {
            write_stack(out, outp);
        }
        write_var_long(out, self.times);
    }

    pub fn decode(data: &[u8], cursor: &mut usize) -> Result<Self, WireError> {
        let in_len_raw = read_var_int(data, cursor)?;
        if in_len_raw < 0 {
            return Err(WireError::NegativeLength(in_len_raw));
        }
        let in_len = in_len_raw as usize;
        if in_len > MAX_WIRE_LIST {
            return Err(WireError::LengthTooLarge(in_len));
        }
        let mut inputs = Vec::with_capacity(in_len.min(64));
        for _ in 0..in_len {
            inputs.push(read_stack(data, cursor)?);
        }

        let out_len_raw = read_var_int(data, cursor)?;
        if out_len_raw < 0 {
            return Err(WireError::NegativeLength(out_len_raw));
        }
        let out_len = out_len_raw as usize;
        if out_len > MAX_WIRE_LIST {
            return Err(WireError::LengthTooLarge(out_len));
        }
        let mut outputs = Vec::with_capacity(out_len.min(64));
        for _ in 0..out_len {
            outputs.push(read_stack(data, cursor)?);
        }

        let times = read_var_long(data, cursor)?;
        Ok(Self { inputs, outputs, times })
    }
}

impl RecipeHelper {
    /// Encode `RecipeHelper` to bytes using VarInt/VarLong framing mirroring upstream `write()`.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        write_stack(&mut out, &self.output);
        write_var_int(&mut out, self.recipes.len() as i32);
        for r in &self.recipes {
            r.encode(&mut out);
        }
        out
    }

    /// Decode `RecipeHelper` from bytes mirroring upstream `read()`.
    pub fn decode(data: &[u8]) -> Result<Self, WireError> {
        let mut cursor = 0;
        let output = read_stack(data, &mut cursor)?;
        let len_raw = read_var_int(data, &mut cursor)?;
        if len_raw < 0 {
            return Err(WireError::NegativeLength(len_raw));
        }
        let len = len_raw as usize;
        if len > MAX_WIRE_LIST {
            return Err(WireError::LengthTooLarge(len));
        }
        let mut recipes = Vec::with_capacity(len.min(64));
        for _ in 0..len {
            recipes.push(PatternRecipe::decode(data, &mut cursor)?);
        }
        Ok(Self { output, recipes })
    }
}

// ---------------------------------------------------------------------------
// CraftingPlanSummaryEntry & CraftingTreeHelper
// ---------------------------------------------------------------------------

/// Platform-neutral equivalent of AE2's `CraftingPlanSummaryEntry`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSummaryEntry {
    pub what: StackKey,
    pub missing_amount: i64,
    pub stored_amount: i64,
    pub craft_amount: i64,
}

/// Complete crafting plan pairing summary entries with `RecipeHelper` (mirrors `ICraftingPlanSummary`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CraftingPlan {
    pub recipes: RecipeHelper,
    pub entries: Vec<PlanSummaryEntry>,
}

/// Exact port of `CraftingTreeHelper.AmountHelper`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmountHelper {
    pub missing_amount: i64,
    pub stored_amount: i64,
    pub craft_amount: i64,
}

impl AmountHelper {
    pub const fn new(missing_amount: i64, stored_amount: i64, craft_amount: i64) -> Self {
        Self { missing_amount, stored_amount, craft_amount }
    }

    /// Clamp negative amounts to zero (mirrors `AmountHelper.check(long)`).
    pub const fn check(value: i64) -> i64 {
        if value < 0 { 0 } else { value }
    }
}

/// Integer grid coordinate (`java.awt.Point` equivalent).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// A single node in the arena-backed crafting tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub id: usize,
    pub stack: GenericStack,
    pub amount: i64,
    pub amount_helper: AmountHelper,
    pub point: Point,
    pub sub_nodes: Vec<usize>,
    pub parent: Option<usize>,
}

/// Exact port of `CraftingTreeHelper.NodeManager`.
///
/// `map` stores `Some(node_id)` for occupied grid cells and `None` for compact-mode
/// gap reservations (matching Java `HashMap<Point, Node>` putting `null` values).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeManager {
    pub nodes: Vec<TreeNode>,
    pub root: Option<usize>,
    pub map: BTreeMap<Point, Option<usize>>,
    pub max_x: i32,
    pub max_y: i32,
    /// Layout mode currently materialized (`true` = compact, `false` = loose).
    pub now_mode: bool,
}

impl NodeManager {
    pub fn node_set_point(&mut self, node_id: usize, point: Point) {
        if let Some(n) = self.nodes.get_mut(node_id) {
            n.point = point;
        }
        self.map.insert(point, Some(node_id));
        if point.x + 1 > self.max_x {
            self.max_x = point.x + 1;
        }
        if point.y + 1 > self.max_y {
            self.max_y = point.y + 1;
        }
    }

    pub fn node_at(&self, point: Point) -> Option<&TreeNode> {
        let id = (*self.map.get(&point)?)?;
        self.nodes.get(id)
    }

    pub fn node_id_at(&self, point: Point) -> Option<usize> {
        *self.map.get(&point)?
    }

    pub fn total_nodes(&self) -> usize {
        self.root.map_or(0, |r| self.count_reachable(r))
    }

    pub fn missing_nodes(&self) -> usize {
        self.root.map_or(0, |r| self.count_missing_reachable(r))
    }

    fn count_reachable(&self, id: usize) -> usize {
        let Some(n) = self.nodes.get(id) else { return 0 };
        1 + n.sub_nodes.iter().map(|&c| self.count_reachable(c)).sum::<usize>()
    }

    fn count_missing_reachable(&self, id: usize) -> usize {
        let Some(n) = self.nodes.get(id) else { return 0 };
        let self_m = usize::from(n.amount_helper.missing_amount > 0);
        self_m + n.sub_nodes.iter().map(|&c| self.count_missing_reachable(c)).sum::<usize>()
    }

    /// Re-run node positioning when `use_compact_tree` differs from `now_mode`.
    pub fn relayout(&mut self, use_compact_tree: bool) {
        let Some(root) = self.root else { return };
        self.map.clear();
        self.max_x = 0;
        self.max_y = 0;
        self.now_mode = use_compact_tree;
        if use_compact_tree {
            build_compact_node(self, root, Point::new(0, 0));
        } else {
            build_loose_node(self, root, Point::new(0, 0), 1);
        }
    }

    /// Render a readable ASCII tree summary (for commands and headless assertions).
    pub fn render_text_tree(&self) -> String {
        let Some(root) = self.root else {
            return "(empty crafting tree)".to_owned();
        };
        let mut lines = Vec::new();
        self.fmt_node(root, "", true, true, &mut lines);
        lines.join("\n")
    }

    fn fmt_node(
        &self,
        id: usize,
        prefix: &str,
        is_last: bool,
        is_root: bool,
        out: &mut Vec<String>,
    ) {
        let Some(n) = self.nodes.get(id) else { return };
        let branch = if is_root {
            ""
        } else if is_last {
            "`-- "
        } else {
            "|-- "
        };
        let amt = get_draw_amount(&n.stack.what, n.amount);
        let status = if n.amount_helper.missing_amount > 0 {
            format!(" [MISSING {}]", n.amount_helper.missing_amount)
        } else if n.amount_helper.craft_amount > 0 {
            format!(" [craft {}]", n.amount_helper.craft_amount)
        } else {
            format!(" [stored {}]", n.amount_helper.stored_amount)
        };
        out.push(format!(
            "{prefix}{branch}{} x{} ({},{}){status}",
            n.stack.what.id, amt, n.point.x, n.point.y
        ));
        let child_prefix = if is_root {
            String::new()
        } else if is_last {
            format!("{prefix}    ")
        } else {
            format!("{prefix}|   ")
        };
        for (i, &child) in n.sub_nodes.iter().enumerate() {
            let last = i + 1 == n.sub_nodes.len();
            self.fmt_node(child, &child_prefix, last, false, out);
        }
    }
}

/// Exact port of `CraftingTreeHelper`.
pub struct CraftingTreeBuilder;

impl CraftingTreeBuilder {
    /// Build a positioned `NodeManager` from a `CraftingPlan`.
    pub fn build(plan: &CraftingPlan, missing_only: bool, use_compact_tree: bool) -> Option<NodeManager> {
        // First recipe producing each AEKey wins (matches upstream `if (!cache.containsKey)`).
        let mut cache: BTreeMap<StackKey, &PatternRecipe> = BTreeMap::new();
        for recipe in &plan.recipes.recipes {
            if let Some(first_out) = recipe.outputs.first() {
                cache.entry(first_out.what.clone()).or_insert(recipe);
            }
        }

        let mut amount_cache: BTreeMap<StackKey, AmountHelper> = BTreeMap::new();
        for entry in &plan.entries {
            amount_cache.entry(entry.what.clone()).or_insert_with(|| {
                AmountHelper::new(entry.missing_amount, entry.stored_amount, entry.craft_amount)
            });
        }

        if cache.is_empty() || amount_cache.is_empty() {
            return None;
        }

        let root_stack = &plan.recipes.output;
        let root_amount = root_stack.amount;
        let mut per_craft: i64 = 0;
        let mut craft_times: i64 = 0;
        let mut root_inputs: &[GenericStack] = &[];

        if let Some(recipe) = cache.get(&root_stack.what)
            && let Some(first_out) = recipe.outputs.first()
            && first_out.amount > 0
        {
            per_craft = first_out.amount;
            craft_times = div_ceil_nonneg(root_amount, per_craft);
            root_inputs = &recipe.inputs;
        }

        let mut nodes = Vec::new();
        let root_id = build_node(
            &cache,
            &mut amount_cache,
            &mut nodes,
            root_stack.clone(),
            root_amount,
            root_inputs,
            craft_times,
            per_craft,
            None,
            0,
        )?;

        if missing_only && prune_missing_only(&mut nodes, root_id).is_none() {
            // Even if nothing is missing, keep an empty manager so callers can distinguish
            // "no missing items" cleanly from "invalid/null plan".
            return Some(NodeManager {
                nodes,
                root: None,
                map: BTreeMap::new(),
                max_x: 0,
                max_y: 0,
                now_mode: use_compact_tree,
            });
        }

        let mut manager = NodeManager {
            nodes,
            root: Some(root_id),
            map: BTreeMap::new(),
            max_x: 0,
            max_y: 0,
            now_mode: use_compact_tree,
        };
        manager.node_set_point(root_id, Point::new(0, 0));
        manager.relayout(use_compact_tree);
        Some(manager)
    }
}

fn div_ceil_nonneg(num: i64, den: i64) -> i64 {
    if num <= 0 || den <= 0 {
        return 0;
    }
    let mut q = num / den;
    if num % den != 0 {
        q += 1;
    }
    q
}

#[allow(clippy::too_many_arguments)]
fn build_node(
    cache: &BTreeMap<StackKey, &PatternRecipe>,
    amount_cache: &mut BTreeMap<StackKey, AmountHelper>,
    nodes: &mut Vec<TreeNode>,
    stack: GenericStack,
    amount: i64,
    inputs: &[GenericStack],
    times: i64,
    per_craft: i64,
    parent: Option<usize>,
    depth: usize,
) -> Option<usize> {
    if cache.is_empty() || amount_cache.is_empty() {
        return None;
    }

    let cached = amount_cache
        .get(&stack.what)
        .copied()
        .unwrap_or_else(|| AmountHelper::new(0, i64::MAX, i64::MAX));

    // Leaf node (no inputs or safety depth cap reached)
    if inputs.is_empty() || depth >= MAX_TREE_DEPTH {
        let used_stored = AmountHelper::check(amount.saturating_sub(cached.missing_amount));
        let node_missing = AmountHelper::check(amount.saturating_sub(used_stored));
        let node_helper = AmountHelper::new(node_missing, used_stored, 0);
        let updated = AmountHelper::new(
            AmountHelper::check(cached.missing_amount.saturating_sub(amount)),
            cached.stored_amount,
            cached.craft_amount,
        );
        amount_cache.insert(stack.what.clone(), updated);
        let id = nodes.len();
        nodes.push(TreeNode {
            id,
            stack,
            amount,
            amount_helper: node_helper,
            point: Point::default(),
            sub_nodes: Vec::new(),
            parent,
        });
        return Some(id);
    }

    // Satisfied fully from stored stock (0 craft runs needed)
    if times == 0 {
        let node_helper = AmountHelper::new(0, amount, 0);
        let updated = AmountHelper::new(
            cached.missing_amount,
            AmountHelper::check(cached.stored_amount.saturating_sub(amount)),
            cached.craft_amount,
        );
        amount_cache.insert(stack.what.clone(), updated);
        let id = nodes.len();
        nodes.push(TreeNode {
            id,
            stack,
            amount,
            amount_helper: node_helper,
            point: Point::default(),
            sub_nodes: Vec::new(),
            parent,
        });
        return Some(id);
    }

    // Crafting node with child ingredients
    let total_crafted = times.saturating_mul(per_craft);
    let node_helper = AmountHelper::new(
        0,
        AmountHelper::check(amount.saturating_sub(total_crafted)),
        total_crafted,
    );
    let id = nodes.len();
    nodes.push(TreeNode {
        id,
        stack,
        amount,
        amount_helper: node_helper,
        point: Point::default(),
        sub_nodes: Vec::new(),
        parent,
    });

    let mut children = Vec::with_capacity(inputs.len());
    for inp in inputs {
        let child_amount = inp.amount.saturating_mul(times);
        let mut child_times = 0;
        let mut child_per_craft = 0;
        let mut child_inputs: &[GenericStack] = &[];

        if let Some(recipe) = cache.get(&inp.what)
            && let Some(first_out) = recipe.outputs.first()
            && first_out.amount > 0
        {
            child_per_craft = first_out.amount;
            let stored = amount_cache.get(&inp.what).map_or(0, |a| a.stored_amount);
            let to_craft = AmountHelper::check(child_amount.saturating_sub(stored));
            child_times = div_ceil_nonneg(to_craft, child_per_craft);
            child_inputs = &recipe.inputs;
        }

        if let Some(child_id) = build_node(
            cache,
            amount_cache,
            nodes,
            inp.clone(),
            child_amount,
            child_inputs,
            child_times,
            child_per_craft,
            Some(id),
            depth + 1,
        ) {
            children.push(child_id);
        }
    }
    nodes[id].sub_nodes = children;
    Some(id)
}

/// Exact port of `CraftingTreeHelper.missingOnly(Node)`.
fn prune_missing_only(nodes: &mut [TreeNode], id: usize) -> Option<usize> {
    let orig_children = nodes[id].sub_nodes.clone();
    let mut kept = Vec::new();
    for child in orig_children {
        if let Some(k) = prune_missing_only(nodes, child) {
            kept.push(k);
        }
    }
    nodes[id].sub_nodes = kept;
    if nodes[id].amount_helper.missing_amount <= 0 && nodes[id].sub_nodes.is_empty() {
        return None;
    }
    Some(id)
}

/// Exact port of `CraftingTreeHelper.buildCompactNode(...)`.
fn build_compact_node(manager: &mut NodeManager, node_id: usize, mut point: Point) -> i32 {
    let mut offset = 0;
    while manager.map.contains_key(&point) {
        offset += 1;
        point.x += 1;
    }
    let children = manager.nodes[node_id].sub_nodes.clone();
    if children.is_empty() {
        manager.node_set_point(node_id, point);
        return offset;
    }

    let mut child_offset = 0;
    let mut first_x = 0;
    let mut last_x = 0;
    let last_idx = children.len() - 1;
    for (i, &child_id) in children.iter().enumerate() {
        let child_start = Point::new(point.x + i as i32, point.y + 1);
        child_offset += build_compact_node(manager, child_id, child_start);
        if i == 0 {
            point.x += child_offset;
            first_x = manager.nodes[child_id].point.x;
        }
        if i == last_idx {
            last_x = manager.nodes[child_id].point.x;
        }
    }
    // Reserve empty cells between first_x and last_x at child row so sibling subtrees don't overlap.
    for x in first_x..last_x {
        let gap = Point::new(x, point.y + 1);
        manager.map.entry(gap).or_insert(None);
    }
    manager.node_set_point(node_id, point);
    offset
}

/// Exact port of `CraftingTreeHelper.bulidLooseNode(...)`.
fn build_loose_node(manager: &mut NodeManager, node_id: usize, origin: Point, slot: i32) -> i32 {
    let x = origin.x + slot;
    let y = origin.y + 1;
    if x > manager.max_x {
        manager.max_x = x;
    }
    if y > manager.max_y {
        manager.max_y = y;
    }
    let children = manager.nodes[node_id].sub_nodes.clone();
    if children.is_empty() {
        manager.node_set_point(node_id, Point::new(x, y));
        return 1;
    }
    let mut width = 0;
    for &child_id in &children {
        width += build_loose_node(manager, child_id, Point::new(x, y), width);
    }
    manager.node_set_point(node_id, Point::new(x, y));
    width
}

// ---------------------------------------------------------------------------
// Amount Formatting & Tooltips (mirrors CraftingTreeWidget & ToolTipText)
// ---------------------------------------------------------------------------

/// Format a float as integer when exact, else 1 decimal place (matches `CraftingTreeWidget.formatNumber`).
pub fn format_number(value: f64) -> String {
    let trunc = value as i64;
    if value == trunc as f64 {
        format!("{trunc}")
    } else {
        format!("{value:.1}")
    }
}

const FLUID_SCALES: &[(i64, &str)] = &[(1_000, "B")];
const ITEM_SCALES: &[(i64, &str)] = &[
    (1_000_000_000, "G"),
    (1_000_000, "M"),
    (1_000, "K"),
];

fn format_with_scales(amount: i64, scales: &[(i64, &str)]) -> String {
    for &(divisor, suffix) in scales {
        if amount >= divisor {
            let scaled = format_number(amount as f64 / divisor as f64);
            return format!("{scaled}{suffix}");
        }
    }
    amount.to_string()
}

/// Format a node quantity using compact SI suffixes for items and buckets for fluids.
pub fn get_draw_amount(key: &StackKey, amount: i64) -> String {
    let scales = match key.kind {
        StackKind::Fluid => FLUID_SCALES,
        _ => ITEM_SCALES,
    };
    format_with_scales(amount, scales)
}

/// Category of tooltip shown for a hovered tree node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipKind {
    Root,
    Leaf,
    Intermediate,
}

/// Build clean-room tooltip lines for a node matching upstream `CraftingTreeWidget.draw()` branching.
pub fn node_tooltip_lines(manager: &NodeManager, node_id: usize, root_output: &StackKey) -> Vec<String> {
    let Some(node) = manager.nodes.get(node_id) else {
        return Vec::new();
    };
    let mut lines = vec![node.stack.what.id.clone()];
    let h = node.amount_helper;
    let kind = if manager.root == Some(node_id)
        || (manager.root.is_none() && node.parent.is_none() && &node.stack.what == root_output)
    {
        TooltipKind::Root
    } else if node.sub_nodes.is_empty() {
        TooltipKind::Leaf
    } else {
        TooltipKind::Intermediate
    };

    match kind {
        TooltipKind::Root => {
            lines.push(format!("Output: {}", format_full_amount(&node.stack.what, node.amount)));
        }
        TooltipKind::Leaf => {
            lines.push(format!("Need: {}", format_full_amount(&node.stack.what, node.amount)));
            lines.push("Info:".to_owned());
            if h.stored_amount > 0 {
                lines.push(format!("Stored: {}", format_full_amount(&node.stack.what, h.stored_amount)));
            }
            if h.missing_amount > 0 {
                lines.push(format!("Missing: {}", format_full_amount(&node.stack.what, h.missing_amount)));
            }
        }
        TooltipKind::Intermediate => {
            lines.push(format!("Use: {}", format_full_amount(&node.stack.what, node.amount)));
            lines.push("Info:".to_owned());
            if h.stored_amount > 0 {
                lines.push(format!("Stored: {}", format_full_amount(&node.stack.what, h.stored_amount)));
            }
            if h.craft_amount > 0 {
                lines.push(format!("Crafting: {}", format_full_amount(&node.stack.what, h.craft_amount)));
            }
        }
    }
    lines
}

fn format_full_amount(key: &StackKey, amount: i64) -> String {
    if key.kind == StackKind::Fluid {
        format!("{amount} mB")
    } else {
        amount.to_string()
    }
}

// ---------------------------------------------------------------------------
// Viewport Constants, Pan/Zoom, Hit-Testing & Keyboard Navigation
// ---------------------------------------------------------------------------

/// Upstream GUI layout constants from `CraftingTreeWidget` and screen JSONs.
pub mod layout {
    pub const SCREEN_W: f32 = 350.0;
    pub const SCREEN_H: f32 = 230.0;
    pub const SETTING_W: f32 = 200.0;
    pub const SETTING_H: f32 = 216.0;
    pub const AREA_X: f32 = 10.0;
    pub const AREA_Y: f32 = 20.0;
    pub const AREA_W: f32 = 330.0;
    pub const AREA_H: f32 = 190.0;
    pub const OUTPUT_X: i32 = 20;
    pub const OUTPUT_Y: i32 = 30;
    pub const SPACING_X: i32 = 30;
    pub const SPACING_Y: i32 = 30;
    pub const STACK_LENGTH: i32 = 8;
    pub const MIN_SCROLL: f32 = 0.1;
    pub const MAX_SCROLL: f32 = 10.0;
    pub const SCROLL_STEP: f64 = 0.1;
    pub const LOW_SCROLL_DRAG_THRESHOLD: f32 = 0.3;
    pub const LOW_SCROLL_DRAG_MULT: f64 = 2.5;
}

/// Direction for keyboard tree traversal (matches arrow keys 262..=265 upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavDir {
    Left,
    Right,
    Up,
    Down,
}

/// Pan/zoom/selection state for the crafting tree widget.
#[derive(Clone, Debug, PartialEq)]
pub struct Viewport {
    pub output_x: i32,
    pub output_y: i32,
    pub spacing_x: i32,
    pub spacing_y: i32,
    pub stack_length: i32,
    pub scroll: f32,
    pub selected_node: Option<usize>,
    pub selected_node_idx: usize,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            output_x: layout::OUTPUT_X,
            output_y: layout::OUTPUT_Y,
            spacing_x: layout::SPACING_X,
            spacing_y: layout::SPACING_Y,
            stack_length: layout::STACK_LENGTH,
            scroll: 1.0,
            selected_node: None,
            selected_node_idx: 0,
        }
    }
}

impl Viewport {
    pub fn reset(&mut self) {
        self.scroll = 1.0;
        self.output_x = layout::OUTPUT_X;
        self.output_y = layout::OUTPUT_Y;
    }

    pub fn is_inside_area(local_x: f64, local_y: f64) -> bool {
        local_x >= layout::AREA_X as f64
            && local_x <= (layout::AREA_X + layout::AREA_W) as f64
            && local_y >= layout::AREA_Y as f64
            && local_y <= (layout::AREA_Y + layout::AREA_H) as f64
    }

    /// Zoom by wheel delta when pointer is inside the tree canvas.
    pub fn on_scroll(&mut self, local_x: f64, local_y: f64, delta_y: f64) -> bool {
        if !Self::is_inside_area(local_x, local_y) {
            return false;
        }
        self.scroll += (delta_y * layout::SCROLL_STEP) as f32;
        if self.scroll <= layout::MIN_SCROLL {
            self.scroll = layout::MIN_SCROLL;
        }
        if self.scroll >= layout::MAX_SCROLL {
            self.scroll = layout::MAX_SCROLL;
        }
        true
    }

    /// Pan canvas on left/right drag (accelerated 2.5x when zoomed out to `<= 0.3`).
    pub fn on_drag(&mut self, local_x: f64, local_y: f64, button: i32, dx: f64, dy: f64) -> bool {
        if !Self::is_inside_area(local_x, local_y) {
            return false;
        }
        if button == 0 || button == 1 {
            let mult = if self.scroll <= layout::LOW_SCROLL_DRAG_THRESHOLD {
                layout::LOW_SCROLL_DRAG_MULT
            } else {
                1.0
            };
            self.output_x += (dx * mult) as i32;
            self.output_y += (dy * mult) as i32;
        }
        true
    }

    /// Map cursor position (in screen-local GUI pixels) to grid cell coordinates, matching
    /// upstream `CraftingTreeWidget.getMousePoint`.
    pub fn hit_test_grid(&self, local_x: f64, local_y: f64) -> Option<Point> {
        if !Self::is_inside_area(local_x, local_y) {
            return None;
        }
        let step_x = (self.spacing_x as f32 * self.scroll) as i32;
        let step_y = (self.spacing_y as f32 * self.scroll) as i32;
        if step_x <= 0 || step_y <= 0 {
            return None;
        }
        let rel_x = (local_x - (self.output_x as f32 * self.scroll) as f64) as i32;
        let rel_y = (local_y - (self.output_y as f32 * self.scroll) as f64) as i32;
        let gx = rel_x.div_euclid(step_x);
        let gy = rel_y.div_euclid(step_y);
        let cell_x0 = (gx * self.spacing_x) as f32 * self.scroll;
        let cell_y0 = (gy * self.spacing_y) as f32 * self.scroll;
        let cell_x1 = (gx * self.spacing_x + self.stack_length * 2) as f32 * self.scroll;
        let cell_y1 = (gy * self.spacing_y + self.stack_length * 2) as f32 * self.scroll;
        if rel_x > cell_x0 as i32
            && rel_x < cell_x1 as i32
            && rel_y > cell_y0 as i32
            && rel_y < cell_y1 as i32
        {
            Some(Point::new(gx, gy))
        } else {
            None
        }
    }

    /// Navigate selection through the tree matching upstream `CraftingTreeWidget.keyPressed`.
    pub fn navigate(&mut self, manager: &NodeManager, dir: NavDir) -> Option<usize> {
        let root = manager.root?;
        let current = self.selected_node.unwrap_or(root);
        self.selected_node = Some(current);
        let node = manager.nodes.get(current)?;

        match dir {
            NavDir::Right => {
                if let Some(parent_id) = node.parent {
                    let siblings = &manager.nodes[parent_id].sub_nodes;
                    if self.selected_node_idx + 1 < siblings.len() {
                        self.selected_node_idx += 1;
                        self.selected_node = Some(siblings[self.selected_node_idx]);
                    }
                }
            }
            NavDir::Left => {
                if let Some(parent_id) = node.parent {
                    let siblings = &manager.nodes[parent_id].sub_nodes;
                    if self.selected_node_idx > 0 {
                        self.selected_node_idx -= 1;
                        self.selected_node = Some(siblings[self.selected_node_idx]);
                    }
                }
            }
            NavDir::Up => {
                if let Some(parent_id) = node.parent {
                    self.selected_node = Some(parent_id);
                    if let Some(gp_id) = manager.nodes[parent_id].parent
                        && let Some(idx) = manager.nodes[gp_id]
                            .sub_nodes
                            .iter()
                            .position(|&s| s == parent_id)
                    {
                        self.selected_node_idx = idx;
                    } else {
                        self.selected_node_idx = 0;
                    }
                }
            }
            NavDir::Down => {
                if let Some(&first_child) = node.sub_nodes.first() {
                    self.selected_node = Some(first_child);
                    self.selected_node_idx = 0;
                }
            }
        }
        self.update_position(manager);
        self.selected_node
    }

    /// Center viewport origin on `selected_node` matching upstream `updatePosition()`.
    pub fn update_position(&mut self, manager: &NodeManager) {
        let Some(sel) = self.selected_node else { return };
        let Some(node) = manager.nodes.get(sel) else { return };
        self.output_x = layout::OUTPUT_X - node.point.x * self.spacing_x;
        self.output_y = layout::OUTPUT_Y - node.point.y * self.spacing_y;
    }
}

// ---------------------------------------------------------------------------
// Clean-room PNG Diagram Renderer (mirrors ScreenshotHelper geometry)
// ---------------------------------------------------------------------------

/// Render a valid RGBA PNG diagram of `manager` using pure std Rust (zero external crates).
///
/// Matches upstream `ScreenshotHelper` cell spacing (110 px per grid unit, 10 px margin,
/// 88x88 node slot frames, 4 px connector lines, optional count labels).
pub fn render_tree_png(manager: &NodeManager, show_count: bool) -> Vec<u8> {
    const CELL: i32 = 110;
    const MARGIN: i32 = 10;
    const SLOT: i32 = 88;
    const CENTER: i32 = 44;

    let w = (manager.max_x.max(1) * CELL + MARGIN * 2).min(4096) as usize;
    let h = (manager.max_y.max(1) * CELL + MARGIN * 2).min(4096) as usize;
    let mut canvas = RgbaCanvas::new(w, h, [0xCB, 0xCC, 0xD4, 0xFF]);

    if let Some(root) = manager.root {
        draw_png_node(&mut canvas, manager, root, show_count, CELL, MARGIN, SLOT, CENTER);
    }

    encode_png_rgba(w as u32, h as u32, &canvas.pixels)
}

#[allow(clippy::too_many_arguments)]
fn draw_png_node(
    canvas: &mut RgbaCanvas,
    manager: &NodeManager,
    node_id: usize,
    show_count: bool,
    cell: i32,
    margin: i32,
    slot: i32,
    center: i32,
) {
    let Some(node) = manager.nodes.get(node_id) else { return };
    let x = node.point.x * cell + margin;
    let y = node.point.y * cell + margin;
    let line_color = [0x1A, 0x1A, 0x22, 0xFF];

    // Vertical stem down from parent if it has children
    if !node.sub_nodes.is_empty() {
        canvas.fill_rect(x + center - 2, y + center, 4, cell / 2, line_color);
    }

    // Slot frame: crimson border when missing, slate/cyan when satisfied
    let missing = node.amount_helper.missing_amount > 0;
    let border = if missing {
        [0xCE, 0x24, 0x01, 0xFF]
    } else if node.amount_helper.craft_amount > 0 {
        [0x3B, 0x6E, 0x9C, 0xFF]
    } else {
        [0x41, 0x3F, 0x54, 0xFF]
    };
    let fill = if missing {
        [0xF6, 0xE1, 0xDD, 0xFF]
    } else {
        [0xE6, 0xE8, 0xEE, 0xFF]
    };
    canvas.fill_rect(x, y, slot, slot, border);
    canvas.fill_rect(x + 4, y + 4, slot - 8, slot - 8, fill);

    // Draw clean-room 2-char item badge in the center
    let badge = node.stack.what.badge();
    canvas.draw_text(&badge, x + 22, y + 24, 4, [0x22, 0x24, 0x30, 0xFF]);

    // Optional quantity label matching Config::SCREENSHOT_SHOW_COUNT
    if show_count {
        let amt = get_draw_amount(&node.stack.what, node.amount);
        let text_w = (amt.len() as i32) * 8;
        let tx = (x + slot - 6 - text_w).max(x + 4);
        canvas.draw_text(&amt, tx, y + slot - 16, 2, [0x10, 0x10, 0x14, 0xFF]);
    }

    if node.sub_nodes.is_empty() {
        return;
    }

    let mut min_child_x = x;
    let mut max_child_x = x;
    let bus_y = y + center + cell / 2;
    for &child_id in &node.sub_nodes {
        let child = &manager.nodes[child_id];
        let cx = child.point.x * cell + margin;
        let cy = child.point.y * cell + margin;
        let y_top = bus_y.min(cy + center);
        let y_bot = bus_y.max(cy + center);
        canvas.fill_rect(cx + center - 2, y_top, 4, y_bot - y_top + 2, line_color);
        if cx < min_child_x {
            min_child_x = cx;
        }
        if cx > max_child_x {
            max_child_x = cx;
        }
        draw_png_node(canvas, manager, child_id, show_count, cell, margin, slot, center);
    }
    let h_left = min_child_x + center - 2;
    let h_right = max_child_x + center + 2;
    canvas.fill_rect(h_left, bus_y - 2, h_right - h_left, 4, line_color);
}

struct RgbaCanvas {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl RgbaCanvas {
    fn new(width: usize, height: usize, bg: [u8; 4]) -> Self {
        let mut pixels = Vec::with_capacity(width * height * 4);
        for _ in 0..(width * height) {
            pixels.extend_from_slice(&bg);
        }
        Self { width, height, pixels }
    }

    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 4]) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = (x + w).max(0).min(self.width as i32) as usize;
        let y1 = (y + h).max(0).min(self.height as i32) as usize;
        for py in y0..y1 {
            let row = py * self.width * 4;
            for px in x0..x1 {
                let i = row + px * 4;
                self.pixels[i..i + 4].copy_from_slice(&color);
            }
        }
    }

    fn draw_text(&mut self, text: &str, mut x: i32, y: i32, scale: i32, color: [u8; 4]) {
        for ch in text.chars() {
            let glyph = glyph_3x5(ch.to_ascii_uppercase());
            for (row_idx, bits) in glyph.iter().enumerate() {
                for col_idx in 0..3 {
                    if (bits >> (2 - col_idx)) & 1 == 1 {
                        self.fill_rect(
                            x + col_idx * scale,
                            y + (row_idx as i32) * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
            x += 4 * scale;
        }
    }
}

/// Tiny 3x5 bitmap glyphs for clean-room PNG diagram labels.
fn glyph_3x5(ch: char) -> [u8; 5] {
    match ch {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b001, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        '.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'G' => [0b111, 0b100, 0b101, 0b101, 0b111],
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'J' => [0b001, 0b001, 0b001, 0b101, 0b111],
        'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b111, 0b101, 0b101, 0b101, 0b101],
        'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
        'Q' => [0b111, 0b101, 0b101, 0b111, 0b001],
        'R' => [0b111, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        _ => [0b010, 0b001, 0b010, 0b000, 0b010],
    }
}

/// Minimal valid RGBA PNG encoder using uncompressed zlib stored blocks + CRC32 + Adler32.
fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((width as usize * 4 + 1) * height as usize);
    let stride = width as usize * 4;
    for y in 0..height as usize {
        raw.push(0); // filter type 0 (None)
        raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
    }

    let mut zlib = Vec::with_capacity(raw.len() + 64);
    zlib.push(0x78); // CMF: deflate, 32K window
    zlib.push(0x01); // FLG: no dict, check bits valid
    let mut pos = 0;
    while pos < raw.len() {
        let chunk_len = (raw.len() - pos).min(65_535);
        let is_last = pos + chunk_len == raw.len();
        zlib.push(u8::from(is_last));
        let len = chunk_len as u16;
        let nlen = !len;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&nlen.to_le_bytes());
        zlib.extend_from_slice(&raw[pos..pos + chunk_len]);
        pos += chunk_len;
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 64);
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]); // PNG signature
    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 6; // color type RGBA
    ihdr[10] = 0; // compression
    ihdr[11] = 0; // filter
    ihdr[12] = 0; // interlace
    write_png_chunk(&mut png, b"IHDR", &ihdr);
    write_png_chunk(&mut png, b"IDAT", &zlib);
    write_png_chunk(&mut png, b"IEND", &[]);
    png
}

fn write_png_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc = 0xFFFF_FFFFu32;
    crc = crc32_update(crc, chunk_type);
    crc = crc32_update(crc, data);
    out.extend_from_slice(&(!crc).to_be_bytes());
}

fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    crc
}

fn adler32(bytes: &[u8]) -> u32 {
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in bytes {
        s1 = (s1 + u32::from(b)) % 65_521;
        s2 = (s2 + s1) % 65_521;
    }
    (s2 << 16) | s1
}

// ---------------------------------------------------------------------------
// Sample Plan (for standalone preview & headless verification before AE2 port)
// ---------------------------------------------------------------------------

/// A realistic multi-tier crafting plan illustrating stored, crafted, fluid, and missing nodes.
pub fn sample_plan() -> CraftingPlan {
    CraftingPlan {
        recipes: RecipeHelper {
            output: GenericStack::item("minecraft:iron_pickaxe", 2),
            recipes: vec![
                PatternRecipe {
                    inputs: vec![
                        GenericStack::item("minecraft:iron_ingot", 3),
                        GenericStack::item("minecraft:stick", 2),
                    ],
                    outputs: vec![GenericStack::item("minecraft:iron_pickaxe", 1)],
                    times: 2,
                },
                PatternRecipe {
                    inputs: vec![GenericStack::item("minecraft:raw_iron", 1)],
                    outputs: vec![GenericStack::item("minecraft:iron_ingot", 1)],
                    times: 4,
                },
                PatternRecipe {
                    inputs: vec![GenericStack::item("minecraft:oak_planks", 2)],
                    outputs: vec![GenericStack::item("minecraft:stick", 4)],
                    times: 1,
                },
                PatternRecipe {
                    inputs: vec![
                        GenericStack::item("minecraft:oak_log", 1),
                        GenericStack::fluid("minecraft:water", 1000),
                    ],
                    outputs: vec![GenericStack::item("minecraft:oak_planks", 4)],
                    times: 1,
                },
            ],
        },
        entries: vec![
            PlanSummaryEntry {
                what: StackKey::item("minecraft:iron_pickaxe"),
                missing_amount: 0,
                stored_amount: 0,
                craft_amount: 2,
            },
            PlanSummaryEntry {
                what: StackKey::item("minecraft:iron_ingot"),
                missing_amount: 0,
                stored_amount: 2,
                craft_amount: 4,
            },
            PlanSummaryEntry {
                what: StackKey::item("minecraft:raw_iron"),
                missing_amount: 3,
                stored_amount: 1,
                craft_amount: 0,
            },
            PlanSummaryEntry {
                what: StackKey::item("minecraft:stick"),
                missing_amount: 0,
                stored_amount: 0,
                craft_amount: 4,
            },
            PlanSummaryEntry {
                what: StackKey::item("minecraft:oak_planks"),
                missing_amount: 0,
                stored_amount: 0,
                craft_amount: 4,
            },
            PlanSummaryEntry {
                what: StackKey::item("minecraft:oak_log"),
                missing_amount: 0,
                stored_amount: 5,
                craft_amount: 0,
            },
            PlanSummaryEntry {
                what: StackKey::fluid("minecraft:water"),
                missing_amount: 0,
                stored_amount: 2000,
                craft_amount: 0,
            },
        ],
    }
}
