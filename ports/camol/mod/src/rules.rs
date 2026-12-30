//! Pure domain rules for Camol (`camol`).
//!
//! Zero Horizon types — thoroughly unit-tested in `tests/logic/`.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "camol";
/// Port version reported by `/camol info`.
pub const MOD_VERSION: &str = "0.1.0-alpha.1";

/// Normal (visual-only) camouflage item ID.
pub const CAMO_ITEM: &str = "camol:camo_item";
/// Solid camouflage item ID (stores `camoType = "solid"`).
pub const SOLID_CAMO_ITEM: &str = "camol:solid_camo_item";
/// Camo Configurator block ID.
pub const CAMO_CONFIGURATOR_BLOCK: &str = "camol:camo_configurator";

/// Custom item data component storing the tuned block ID (`camol:block`).
pub const BLOCK_COMPONENT: &str = "camol:block";

/// Block tag listing blocks that may not be camouflaged.
pub const CAMO_BLACKLIST_TAG: &str = "camol:disallowed_camoable_blocks";
/// Item tag listing block items that may not be crafted into tuned camo items.
pub const CRAFTING_BLACKLIST_TAG: &str = "camol:disallowed_camo_blocks";

/// Custom crafting recipe serializer for tuning a camo item with a block.
pub const SIMPLE_CAMO_RECIPE_TYPE: &str = "camol:simple_camo_crafting";
/// Custom crafting recipe serializer for converting between normal and solid camo items.
pub const CONVERT_CAMO_RECIPE_TYPE: &str = "camol:convert_camo_crafting";

/// Custom network payload channel for syncing chunk camouflage data to clients.
pub const SYNC_CHANNEL: &str = "camol:sync_chunk_camo_data";
/// Custom network payload channel for clearing client camouflage data on dimension change.
pub const CLEAR_CHANNEL: &str = "camol:camo_clear_data";
/// Payload protocol schema version.
pub const PROTOCOL_VERSION: &str = "1";

/// Air block ID (represents an empty / cleared camo slot).
pub const AIR_BLOCK: &str = "minecraft:air";
/// Default Minecraft namespace prefix.
pub const DEFAULT_NS: &str = "minecraft";
/// Default overworld dimension ID.
pub const OVERWORLD: &str = "minecraft:overworld";

/// Chunk coordinate pair `(chunk_x, chunk_z)`.
pub type ChunkKey = [i32; 2];
/// Section origin coordinate `(origin_x, origin_y, origin_z)` (multiples of 16).
pub type SectionOrigin = [i32; 3];

/// Validate a Horizon/Minecraft lowercase resource identifier or namespace segment.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Normalize a block/item identifier by adding `minecraft:` if it has no namespace.
pub fn normalize_id(id: &str) -> Option<String> {
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return None;
    }
    let full = if trimmed.contains(':') {
        trimmed.to_ascii_lowercase()
    } else {
        format!("{DEFAULT_NS}:{}", trimmed.to_ascii_lowercase())
    };
    let mut parts = full.split(':');
    let ns = parts.next()?;
    let path = parts.next()?;
    if parts.next().is_some() || ns.is_empty() || path.is_empty() {
        return None;
    }
    if !is_valid_id(ns) || !is_valid_id(path) || ns.contains('/') {
        return None;
    }
    Some(full)
}

/// Camouflage mode matching upstream `CamoPosition.camoType()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CamoType {
    /// Visual-only camouflage; original block keeps its collision shape.
    Normal,
    /// Solid camouflage; upstream also overrides collision shape via MixinBlockState.
    Solid,
}

impl CamoType {
    /// Canonical string representation used in NBT, persistence, and network sync.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Solid => "solid",
        }
    }

    /// Parse `"solid"` / `"normal"` (matching upstream: anything other than `"solid"` falls back to `Normal`).
    pub fn parse_lenient(s: &str) -> Self {
        if s.eq_ignore_ascii_case("solid") {
            Self::Solid
        } else {
            Self::Normal
        }
    }

    /// Strict parser for commands.
    pub fn parse_strict(s: &str) -> Option<Self> {
        if s.eq_ignore_ascii_case("normal") || s.eq_ignore_ascii_case("camo") {
            Some(Self::Normal)
        } else if s.eq_ignore_ascii_case("solid") {
            Some(Self::Solid)
        } else {
            None
        }
    }

    /// Item ID corresponding to this camouflage mode.
    pub fn item_id(self) -> &'static str {
        match self {
            Self::Normal => CAMO_ITEM,
            Self::Solid => SOLID_CAMO_ITEM,
        }
    }

    /// Return the opposite camouflage mode.
    pub fn toggle(self) -> Self {
        match self {
            Self::Normal => Self::Solid,
            Self::Solid => Self::Normal,
        }
    }

    /// Determine camo mode from an item ID.
    pub fn from_item_id(id: &str) -> Option<Self> {
        match id {
            CAMO_ITEM => Some(Self::Normal),
            SOLID_CAMO_ITEM => Some(Self::Solid),
            _ => None,
        }
    }
}

/// Whether `id` is either `camol:camo_item` or `camol:solid_camo_item`.
pub fn is_camo_item_id(id: &str) -> bool {
    CamoType::from_item_id(id).is_some()
}

/// Client transparency rule: camouflaged blocks become translucent when holding a camo item
/// in either main hand or offhand.
///
/// Note: fixes upstream `EventHandler.playerTick`'s typo where `SOLID_CAMO_ITEM` was checked
/// in offhand twice instead of checking `CAMO_ITEM` in offhand.
pub fn should_be_transparent(main_hand: Option<&str>, off_hand: Option<&str>) -> bool {
    main_hand.is_some_and(is_camo_item_id) || off_hand.is_some_and(is_camo_item_id)
}

/// Stored camouflage entry for a single block position (mirrors upstream `CamoPosition`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CamoPosition {
    /// Normal or solid camouflage mode.
    pub camo_type: CamoType,
    /// Disguise block identifier (e.g. `"minecraft:oak_planks"`). `"minecraft:air"` means cleared.
    pub block_id: String,
}

impl CamoPosition {
    /// Create a new entry with normalized block ID.
    pub fn new(camo_type: CamoType, block_id: impl Into<String>) -> Self {
        Self {
            camo_type,
            block_id: block_id.into(),
        }
    }

    /// Empty/cleared camouflage entry.
    pub fn cleared() -> Self {
        Self {
            camo_type: CamoType::Normal,
            block_id: AIR_BLOCK.to_string(),
        }
    }

    /// True if this entry actively disguises a block (non-empty and not air).
    pub fn is_active(&self) -> bool {
        !self.block_id.is_empty() && self.block_id != AIR_BLOCK
    }

    /// The item ID dropped when this camouflage is removed.
    pub fn item_id(&self) -> &'static str {
        self.camo_type.item_id()
    }
}

/// Pack `[x, y, z]` into Minecraft's standard 64-bit `BlockPos.asLong()` bit layout:
/// 26 bits X (bits 38..64), 26 bits Z (bits 12..38), 12 bits Y (bits 0..12).
pub fn pack_block_pos(pos: [i32; 3]) -> i64 {
    let x = i64::from(pos[0]) & 0x03FF_FFFF;
    let y = i64::from(pos[1]) & 0x0FFF;
    let z = i64::from(pos[2]) & 0x03FF_FFFF;
    (x << 38) | (z << 12) | y
}

/// Unpack Minecraft's 64-bit `BlockPos.asLong()` bit layout back to `[x, y, z]`.
pub fn unpack_block_pos(packed: i64) -> [i32; 3] {
    let x = (packed >> 38) as i32;
    let z = ((packed << 26) >> 38) as i32;
    let y = ((packed << 52) >> 52) as i32;
    [x, y, z]
}

/// Chunk coordinates `[chunk_x, chunk_z]` containing `pos`.
pub fn chunk_coords(pos: [i32; 3]) -> ChunkKey {
    [pos[0].div_euclid(16), pos[2].div_euclid(16)]
}

/// Section origin `[origin_x, origin_y, origin_z]` (multiples of 16) containing `pos`.
pub fn section_origin(pos: [i32; 3]) -> SectionOrigin {
    [
        pos[0].div_euclid(16) * 16,
        pos[1].div_euclid(16) * 16,
        pos[2].div_euclid(16) * 16,
    ]
}

/// Relative position `[0..16, 0..16, 0..16]` inside its 16×16×16 section.
pub fn section_relative(pos: [i32; 3]) -> [i32; 3] {
    [
        pos[0].rem_euclid(16),
        pos[1].rem_euclid(16),
        pos[2].rem_euclid(16),
    ]
}

/// Relocate a stored position into `target_chunk` if its chunk coordinates drifted
/// (matches upstream `EventHandler.chunkLoad` structure/relocation offset fix).
pub fn relocate_chunk_pos(stored: [i32; 3], target_chunk: ChunkKey) -> [i32; 3] {
    let stored_chunk = chunk_coords(stored);
    let dx = (target_chunk[0] - stored_chunk[0]) * 16;
    let dz = (target_chunk[1] - stored_chunk[1]) * 16;
    if dx == 0 && dz == 0 {
        stored
    } else {
        [stored[0] + dx, stored[1], stored[2] + dz]
    }
}

/// Outcome of right-clicking a block with a camo item (`CamoItem.useOn`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UseOnOutcome {
    /// Target block is in `#camol:disallowed_camoable_blocks`; nothing changed.
    Blacklisted,
    /// Removed an existing camouflage; caller should pop/drop `dropped` and sync chunk.
    Removed { dropped: CamoPosition },
    /// Applied a new camouflage; caller should shrink held stack if `consume_one` and sync chunk.
    Applied {
        entry: CamoPosition,
        consume_one: bool,
    },
    /// Held item has no valid tuned block and target has no existing camouflage.
    NoOpUntuned,
}

/// Deterministic world-wide camouflage store indexed by dimension -> chunk -> packed BlockPos.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CamoStore {
    dims: BTreeMap<String, BTreeMap<ChunkKey, BTreeMap<i64, CamoPosition>>>,
    dirty: bool,
}

impl CamoStore {
    /// Create an empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// True if mutated since last `mark_clean()`.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Clear the dirty flag (after saving to disk).
    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    /// Total number of active camouflaged blocks across all dimensions.
    pub fn total_count(&self) -> usize {
        self.dims
            .values()
            .flat_map(|chunks| chunks.values())
            .flat_map(|entries| entries.values())
            .filter(|e| e.is_active())
            .count()
    }

    /// Number of active camouflaged blocks in a dimension.
    pub fn dimension_count(&self, dimension: &str) -> usize {
        self.dims
            .get(dimension)
            .map(|chunks| {
                chunks
                    .values()
                    .flat_map(|entries| entries.values())
                    .filter(|e| e.is_active())
                    .count()
            })
            .unwrap_or(0)
    }

    /// Number of active camouflaged blocks in a specific chunk.
    pub fn chunk_count(&self, dimension: &str, chunk: ChunkKey) -> usize {
        self.dims
            .get(dimension)
            .and_then(|c| c.get(&chunk))
            .map(|entries| entries.values().filter(|e| e.is_active()).count())
            .unwrap_or(0)
    }

    /// Look up the active camo entry at `pos` in `dimension`.
    pub fn get(&self, dimension: &str, pos: [i32; 3]) -> Option<&CamoPosition> {
        let chunk = chunk_coords(pos);
        let packed = pack_block_pos(pos);
        self.dims
            .get(dimension)?
            .get(&chunk)?
            .get(&packed)
            .filter(|e| e.is_active())
    }

    /// Set or clear the camo entry at `pos` in `dimension`.
    /// Setting an inactive (`air` or empty) entry removes it cleanly.
    pub fn set(&mut self, dimension: &str, pos: [i32; 3], entry: CamoPosition) {
        let chunk = chunk_coords(pos);
        let packed = pack_block_pos(pos);
        if !entry.is_active() {
            self.remove(dimension, pos);
            return;
        }
        self.dims
            .entry(dimension.to_string())
            .or_default()
            .entry(chunk)
            .or_default()
            .insert(packed, entry);
        self.dirty = true;
    }

    /// Remove the camo entry at `pos`, returning it if one was active.
    pub fn remove(&mut self, dimension: &str, pos: [i32; 3]) -> Option<CamoPosition> {
        let chunk = chunk_coords(pos);
        let packed = pack_block_pos(pos);
        let chunks = self.dims.get_mut(dimension)?;
        let entries = chunks.get_mut(&chunk)?;
        let removed = entries.remove(&packed)?;
        if entries.is_empty() {
            chunks.remove(&chunk);
            if chunks.is_empty() {
                self.dims.remove(dimension);
            }
        }
        self.dirty = true;
        removed.is_active().then_some(removed)
    }

    /// Clear all camo entries in a single dimension; returns number removed.
    pub fn clear_dimension(&mut self, dimension: &str) -> usize {
        let count = self.dimension_count(dimension);
        if self.dims.remove(dimension).is_some() {
            self.dirty = true;
        }
        count
    }

    /// Clear all camo entries across all dimensions.
    pub fn clear_all(&mut self) {
        if !self.dims.is_empty() {
            self.dims.clear();
            self.dirty = true;
        }
    }

    /// All active entries in `chunk` of `dimension`, sorted deterministically by packed position.
    pub fn entries_in_chunk(&self, dimension: &str, chunk: ChunkKey) -> Vec<([i32; 3], CamoPosition)> {
        let Some(entries) = self.dims.get(dimension).and_then(|c| c.get(&chunk)) else {
            return Vec::new();
        };
        entries
            .iter()
            .filter(|(_, e)| e.is_active())
            .map(|(&packed, e)| (unpack_block_pos(packed), e.clone()))
            .collect()
    }

    /// Replace all entries in `chunk` of `dimension` (used by client on chunk sync packet).
    /// Entries marked inactive/air are removed.
    pub fn replace_chunk(
        &mut self,
        dimension: &str,
        chunk: ChunkKey,
        entries: Vec<([i32; 3], CamoPosition)>,
    ) {
        let mut map = BTreeMap::new();
        for (pos, entry) in entries {
            if entry.is_active() {
                map.insert(pack_block_pos(pos), entry);
            }
        }
        if map.is_empty() {
            if let Some(chunks) = self.dims.get_mut(dimension) {
                chunks.remove(&chunk);
                if chunks.is_empty() {
                    self.dims.remove(dimension);
                }
            }
        } else {
            self.dims
                .entry(dimension.to_string())
                .or_default()
                .insert(chunk, map);
        }
        self.dirty = true;
    }

    /// All active entries within the 16×16×16 section starting at `origin`.
    pub fn entries_in_section(
        &self,
        dimension: &str,
        origin: SectionOrigin,
    ) -> Vec<([i32; 3], CamoPosition)> {
        let chunk = [origin[0].div_euclid(16), origin[2].div_euclid(16)];
        let min_y = origin[1];
        let max_y = origin[1].saturating_add(16);
        let Some(entries) = self.dims.get(dimension).and_then(|c| c.get(&chunk)) else {
            return Vec::new();
        };
        entries
            .iter()
            .filter(|(_, e)| e.is_active())
            .filter_map(|(&packed, e)| {
                let pos = unpack_block_pos(packed);
                if pos[1] >= min_y && pos[1] < max_y {
                    Some((pos, e.clone()))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Execute `CamoItem.useOn` state transition.
    pub fn apply_use_on(
        &mut self,
        dimension: &str,
        pos: [i32; 3],
        item_camo_type: CamoType,
        tuned_block: Option<&str>,
        target_blacklisted: bool,
        is_creative: bool,
    ) -> UseOnOutcome {
        if target_blacklisted {
            return UseOnOutcome::Blacklisted;
        }
        if let Some(existing) = self.remove(dimension, pos) {
            return UseOnOutcome::Removed { dropped: existing };
        }
        let Some(block_raw) = tuned_block else {
            return UseOnOutcome::NoOpUntuned;
        };
        let Some(block_id) = normalize_id(block_raw) else {
            return UseOnOutcome::NoOpUntuned;
        };
        if block_id == AIR_BLOCK {
            return UseOnOutcome::NoOpUntuned;
        }
        let entry = CamoPosition::new(item_camo_type, block_id);
        self.set(dimension, pos, entry.clone());
        UseOnOutcome::Applied {
            entry,
            consume_one: !is_creative,
        }
    }

    /// Execute `EventHandler.blockBreak`: clears any active camo entry and returns it to be dropped.
    pub fn apply_block_break(&mut self, dimension: &str, pos: [i32; 3]) -> Option<CamoPosition> {
        self.remove(dimension, pos)
    }

    /// Migrate legacy `camol:camo` (`BlockPos -> block_id`) entries into `Normal` entries,
    /// matching upstream `EventHandler.chunkWatch` migration.
    pub fn migrate_legacy_entries(
        &mut self,
        dimension: &str,
        legacy: impl IntoIterator<Item = ([i32; 3], String)>,
    ) -> usize {
        let mut migrated = 0;
        for (pos, block_id) in legacy {
            if let Some(norm) = normalize_id(&block_id)
                && norm != AIR_BLOCK
            {
                self.set(dimension, pos, CamoPosition::new(CamoType::Normal, norm));
                migrated += 1;
            }
        }
        migrated
    }

    /// Pure-Rust port of upstream `CamoHelper.moveCamo` (used by Sable sub-level assembly).
    /// Returns the list of affected `(dimension, chunk)` pairs needing client sync.
    pub fn move_camo(
        &mut self,
        src_dim: &str,
        dst_dim: &str,
        positions: impl IntoIterator<Item = [i32; 3]>,
        mut map_pos: impl FnMut([i32; 3]) -> [i32; 3],
        mut map_state: impl FnMut(&str) -> String,
    ) -> Vec<(String, ChunkKey)> {
        let mut moved = Vec::new();
        let mut dirty_chunks = BTreeMap::<(String, ChunkKey), ()>::new();
        for src_pos in positions {
            if let Some(existing) = self.remove(src_dim, src_pos) {
                let dst_pos = map_pos(src_pos);
                let new_state = map_state(&existing.block_id);
                let dst_entry = CamoPosition::new(existing.camo_type, new_state);
                dirty_chunks.insert((src_dim.to_string(), chunk_coords(src_pos)), ());
                if dst_entry.is_active() {
                    dirty_chunks.insert((dst_dim.to_string(), chunk_coords(dst_pos)), ());
                    moved.push((dst_pos, dst_entry));
                }
            }
        }
        for (dst_pos, dst_entry) in moved {
            self.set(dst_dim, dst_pos, dst_entry);
        }
        dirty_chunks.into_keys().collect()
    }

    /// Relocate any entries inside a chunk whose packed position disagrees with `target_chunk`.
    pub fn normalize_chunk(&mut self, dimension: &str, target_chunk: ChunkKey) -> usize {
        let existing = self.entries_in_chunk(dimension, target_chunk);
        let mut fixed = 0usize;
        let mut out = Vec::with_capacity(existing.len());
        for (pos, entry) in existing {
            let new_pos = relocate_chunk_pos(pos, target_chunk);
            if new_pos != pos {
                fixed += 1;
            }
            out.push((new_pos, entry));
        }
        if fixed > 0 {
            self.replace_chunk(dimension, target_chunk, out);
        }
        fixed
    }

    /// Deterministic line-based text format for world persistence (`<world_dir>/data/camol_state.txt`).
    ///
    /// Format:
    /// ```text
    /// camol-state-v1
    /// <dimension>\t<x>\t<y>\t<z>\t<normal|solid>\t<block_id>
    /// ```
    pub fn serialize_text(&self) -> String {
        let mut out = String::from("camol-state-v1\n");
        for (dim, chunks) in &self.dims {
            for entries in chunks.values() {
                for (&packed, entry) in entries {
                    if !entry.is_active() {
                        continue;
                    }
                    let [x, y, z] = unpack_block_pos(packed);
                    out.push_str(&format!(
                        "{dim}\t{x}\t{y}\t{z}\t{}\t{}\n",
                        entry.camo_type.as_str(),
                        entry.block_id
                    ));
                }
            }
        }
        out
    }

    /// Parse text produced by [`Self::serialize_text`]. Invalid lines are skipped safely.
    pub fn deserialize_text(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        let Some(header) = lines.next() else {
            return Ok(Self::new());
        };
        if header.trim() != "camol-state-v1" {
            return Err(format!("unexpected camol state header: {header}"));
        }
        let mut store = Self::new();
        for line in lines {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() != 6 {
                continue;
            }
            let dim = parts[0];
            let (Ok(x), Ok(y), Ok(z)) = (
                parts[1].parse::<i32>(),
                parts[2].parse::<i32>(),
                parts[3].parse::<i32>(),
            ) else {
                continue;
            };
            let camo_type = CamoType::parse_lenient(parts[4]);
            let Some(block_id) = normalize_id(parts[5]) else {
                continue;
            };
            if block_id == AIR_BLOCK {
                continue;
            }
            store.set(dim, [x, y, z], CamoPosition::new(camo_type, block_id));
        }
        store.mark_clean();
        Ok(store)
    }
}

// ---------------------------------------------------------------------------
// Wire encoding for custom network payloads (zero extra dependencies)
// ---------------------------------------------------------------------------

fn put_str(buf: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    buf.extend_from_slice(bytes);
}

fn take_str<'a>(slice: &mut &'a [u8]) -> Option<&'a str> {
    if slice.len() < 4 {
        return None;
    }
    let len = u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]) as usize;
    *slice = &slice[4..];
    if slice.len() < len {
        return None;
    }
    let s = std::str::from_utf8(&slice[..len]).ok()?;
    *slice = &slice[len..];
    Some(s)
}

fn take_i32(slice: &mut &[u8]) -> Option<i32> {
    if slice.len() < 4 {
        return None;
    }
    let v = i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]);
    *slice = &slice[4..];
    Some(v)
}

fn take_u32(slice: &mut &[u8]) -> Option<u32> {
    if slice.len() < 4 {
        return None;
    }
    let v = u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]);
    *slice = &slice[4..];
    Some(v)
}

fn take_u8(slice: &mut &[u8]) -> Option<u8> {
    let (&b, rest) = slice.split_first()?;
    *slice = rest;
    Some(b)
}

/// Decoded `SyncChunkCamoData` payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkSyncPayload {
    /// Dimension containing the chunk.
    pub dimension: String,
    /// Chunk coordinates `[chunk_x, chunk_z]`.
    pub chunk: ChunkKey,
    /// Complete active camo entries for this chunk.
    pub entries: Vec<([i32; 3], CamoPosition)>,
}

/// Encode a chunk sync payload into compact little-endian bytes.
pub fn encode_chunk_sync(payload: &ChunkSyncPayload) -> Vec<u8> {
    let mut buf = Vec::new();
    put_str(&mut buf, &payload.dimension);
    buf.extend_from_slice(&payload.chunk[0].to_le_bytes());
    buf.extend_from_slice(&payload.chunk[1].to_le_bytes());
    buf.extend_from_slice(&(payload.entries.len() as u32).to_le_bytes());
    for (pos, entry) in &payload.entries {
        buf.extend_from_slice(&pos[0].to_le_bytes());
        buf.extend_from_slice(&pos[1].to_le_bytes());
        buf.extend_from_slice(&pos[2].to_le_bytes());
        buf.push(match entry.camo_type {
            CamoType::Normal => 0,
            CamoType::Solid => 1,
        });
        put_str(&mut buf, &entry.block_id);
    }
    buf
}

/// Decode a chunk sync payload produced by [`encode_chunk_sync`].
pub fn decode_chunk_sync(mut bytes: &[u8]) -> Option<ChunkSyncPayload> {
    let dimension = take_str(&mut bytes)?.to_string();
    let cx = take_i32(&mut bytes)?;
    let cz = take_i32(&mut bytes)?;
    let count = take_u32(&mut bytes)? as usize;
    if count > 65_536 {
        return None;
    }
    let mut entries = Vec::with_capacity(count.min(1024));
    for _ in 0..count {
        let x = take_i32(&mut bytes)?;
        let y = take_i32(&mut bytes)?;
        let z = take_i32(&mut bytes)?;
        let camo_type = match take_u8(&mut bytes)? {
            1 => CamoType::Solid,
            _ => CamoType::Normal,
        };
        let block_id = take_str(&mut bytes)?.to_string();
        entries.push(([x, y, z], CamoPosition::new(camo_type, block_id)));
    }
    Some(ChunkSyncPayload {
        dimension,
        chunk: [cx, cz],
        entries,
    })
}

/// Encode a `ClearCamoData` payload carrying the clear reason (`"dimension_change"`).
pub fn encode_clear(source: &str) -> Vec<u8> {
    let mut buf = Vec::new();
    put_str(&mut buf, source);
    buf
}

/// Decode a `ClearCamoData` payload produced by [`encode_clear`].
pub fn decode_clear(mut bytes: &[u8]) -> Option<String> {
    Some(take_str(&mut bytes)?.to_string())
}

// ---------------------------------------------------------------------------
// Custom crafting recipes (zero-dependency pure Rust)
// ---------------------------------------------------------------------------

/// Parsed `camol:simple_camo_crafting` recipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimpleCamoRecipe {
    /// Camo item accepted (either `camol:camo_item` or `camol:solid_camo_item`).
    pub camo_item_id: String,
}

/// Parsed `camol:convert_camo_crafting` recipe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConvertCamoRecipe {
    /// Source camo item ID.
    pub camo_input_id: String,
    /// Output camo item ID.
    pub camo_output_id: String,
}

/// Minimal snapshot of a single crafting grid cell for pure recipe evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridItem {
    /// Item identifier.
    pub item_id: String,
    /// Tuned `camol:block` component, if present.
    pub tuned_block: Option<String>,
    /// True if the item corresponds to a registered block (i.e. a `BlockItem`).
    pub is_block_item: bool,
    /// True if the item is in `#camol:disallowed_camo_blocks`.
    pub is_blacklisted: bool,
}

/// Evaluate `SimpleCamoCraftingRecipe.matches` and return the target block ID if matched.
pub fn match_simple_camo<'a>(recipe: &SimpleCamoRecipe, cells: &'a [GridItem]) -> Option<&'a str> {
    if cells.len() != 2 {
        return None;
    }
    let mut camo_count = 0usize;
    let mut block_target: Option<&'a str> = None;
    for cell in cells {
        if cell.item_id == recipe.camo_item_id {
            camo_count += 1;
        } else if cell.is_block_item && !cell.is_blacklisted && cell.item_id != AIR_BLOCK {
            if block_target.is_some() {
                return None;
            }
            block_target = Some(cell.item_id.as_str());
        } else {
            return None;
        }
    }
    if camo_count == 1 {
        block_target
    } else {
        None
    }
}

/// Evaluate `ConvertCamoCraftingRecipe.matches` and return `(output_item_id, preserved_block)` if matched.
pub fn match_convert_camo<'a>(
    recipe: &'a ConvertCamoRecipe,
    cells: &'a [GridItem],
) -> Option<(&'a str, Option<&'a str>)> {
    if cells.len() != 1 {
        return None;
    }
    let cell = &cells[0];
    if cell.item_id == recipe.camo_input_id {
        Some((recipe.camo_output_id.as_str(), cell.tuned_block.as_deref()))
    } else {
        None
    }
}

/// Extract `"<field>": { "id": "<value>" }` from a small recipe JSON object without external deps.
fn extract_nested_id(json: &str, field: &str) -> Option<String> {
    let needle = format!("\"{field}\"");
    let after_field = &json[json.find(&needle)? + needle.len()..];
    let after_colon = after_field.trim_start().strip_prefix(':')?;
    let trimmed = after_colon.trim_start();
    if let Some(rest) = trimmed.strip_prefix('"') {
        let end = rest.find('"')?;
        return normalize_id(&rest[..end]);
    }
    let after_brace = trimmed.strip_prefix('{')?;
    let id_key = "\"id\"";
    let after_id = &after_brace[after_brace.find(id_key)? + id_key.len()..];
    let after_id_colon = after_id.trim_start().strip_prefix(':')?;
    let after_quote = after_id_colon.trim_start().strip_prefix('"')?;
    let end = after_quote.find('"')?;
    normalize_id(&after_quote[..end])
}

/// Parse a `camol:simple_camo_crafting` JSON payload (with or without `"type"`).
pub fn parse_simple_recipe_json(json: &str) -> Result<SimpleCamoRecipe, String> {
    let camo_item_id =
        extract_nested_id(json, "camo_item").ok_or_else(|| "missing camo_item.id".to_string())?;
    Ok(SimpleCamoRecipe { camo_item_id })
}

/// Format a `camol:simple_camo_crafting` recipe back to JSON for client sync.
pub fn format_simple_recipe_json(recipe: &SimpleCamoRecipe) -> String {
    format!(r#"{{"camo_item":{{"id":"{}"}}}}"#, recipe.camo_item_id)
}

/// Parse a `camol:convert_camo_crafting` JSON payload (with or without `"type"`).
pub fn parse_convert_recipe_json(json: &str) -> Result<ConvertCamoRecipe, String> {
    let camo_input_id =
        extract_nested_id(json, "camo_input").ok_or_else(|| "missing camo_input.id".to_string())?;
    let camo_output_id = extract_nested_id(json, "camo_output")
        .ok_or_else(|| "missing camo_output.id".to_string())?;
    Ok(ConvertCamoRecipe {
        camo_input_id,
        camo_output_id,
    })
}

/// Format a `camol:convert_camo_crafting` recipe back to JSON for client sync.
pub fn format_convert_recipe_json(recipe: &ConvertCamoRecipe) -> String {
    format!(
        r#"{{"camo_input":{{"id":"{}"}},"camo_output":{{"id":"{}"}}}}"#,
        recipe.camo_input_id, recipe.camo_output_id
    )
}

// ---------------------------------------------------------------------------
// Display names, tooltips, and SectionGeometry sprite mapping
// ---------------------------------------------------------------------------

/// Format a snake_case block path into a friendly Title Case label (e.g. `"oak_planks"` → `"Oak Planks"`).
pub fn pretty_block_name(block_id: &str) -> String {
    let path = block_id.split(':').nth(1).unwrap_or(block_id);
    path.split('_')
        .filter(|s| !s.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => {
                    let mut out = String::with_capacity(word.len());
                    out.extend(first.to_uppercase());
                    out.push_str(chars.as_str());
                    out
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Dynamic item display name matching `CamoItem.getName`.
pub fn format_item_display_name(camo_type: CamoType, tuned_block: Option<&str>) -> String {
    let base = match camo_type {
        CamoType::Normal => "Camo",
        CamoType::Solid => "Solid Camo",
    };
    match tuned_block.filter(|s| !s.is_empty() && *s != AIR_BLOCK) {
        Some(block_id) => format!("{base} ({})", pretty_block_name(block_id)),
        None => base.to_string(),
    }
}

/// Dynamic item tooltip lines matching `CamoItem.appendHoverText`.
pub fn format_tooltip_lines(camo_type: CamoType, tuned_block: Option<&str>) -> Vec<String> {
    let mut lines = Vec::with_capacity(2);
    if let Some(block_id) = tuned_block.filter(|s| !s.is_empty() && *s != AIR_BLOCK) {
        lines.push(format!("Tuned to: {}", pretty_block_name(block_id)));
    } else {
        lines.push("Combine with a block in a crafting grid to tune.".to_string());
    }
    lines.push(match camo_type {
        CamoType::Normal => "Use on a block to disguise it (keeps original collision).".to_string(),
        CamoType::Solid => "Use on a block to disguise it (solid mode).".to_string(),
    });
    lines
}

/// Resolve a block ID to a reliable single block-atlas sprite name for `SectionGeometry` overlay
/// rendering.
///
/// Important: in Horizon 0342a42, if a `SectionGeometry` renderer submits ANY sprite that does not
/// exist in the block atlas, ALL quads for that section are refused. Therefore this function uses
/// explicit mappings for common vanilla full-cube blocks and returns `None` for blocks whose atlas
/// sprite cannot be guaranteed without a `BakedModel` query API.
pub fn camo_block_sprite(block_id: &str) -> Option<&'static str> {
    match block_id {
        "minecraft:stone" => Some("minecraft:block/stone"),
        "minecraft:cobblestone" => Some("minecraft:block/cobblestone"),
        "minecraft:mossy_cobblestone" => Some("minecraft:block/mossy_cobblestone"),
        "minecraft:granite" => Some("minecraft:block/granite"),
        "minecraft:polished_granite" => Some("minecraft:block/polished_granite"),
        "minecraft:diorite" => Some("minecraft:block/diorite"),
        "minecraft:polished_diorite" => Some("minecraft:block/polished_diorite"),
        "minecraft:andesite" => Some("minecraft:block/andesite"),
        "minecraft:polished_andesite" => Some("minecraft:block/polished_andesite"),
        "minecraft:deepslate" => Some("minecraft:block/deepslate"),
        "minecraft:cobbled_deepslate" => Some("minecraft:block/cobbled_deepslate"),
        "minecraft:polished_deepslate" => Some("minecraft:block/polished_deepslate"),
        "minecraft:deepslate_bricks" => Some("minecraft:block/deepslate_bricks"),
        "minecraft:deepslate_tiles" => Some("minecraft:block/deepslate_tiles"),
        "minecraft:dirt" => Some("minecraft:block/dirt"),
        "minecraft:coarse_dirt" => Some("minecraft:block/coarse_dirt"),
        "minecraft:rooted_dirt" => Some("minecraft:block/rooted_dirt"),
        "minecraft:grass_block" => Some("minecraft:block/grass_block_side"),
        "minecraft:podzol" => Some("minecraft:block/podzol_side"),
        "minecraft:mycelium" => Some("minecraft:block/mycelium_side"),
        "minecraft:sand" => Some("minecraft:block/sand"),
        "minecraft:red_sand" => Some("minecraft:block/red_sand"),
        "minecraft:sandstone" => Some("minecraft:block/sandstone"),
        "minecraft:cut_sandstone" => Some("minecraft:block/cut_sandstone"),
        "minecraft:red_sandstone" => Some("minecraft:block/red_sandstone"),
        "minecraft:gravel" => Some("minecraft:block/gravel"),
        "minecraft:clay" => Some("minecraft:block/clay"),
        "minecraft:bricks" => Some("minecraft:block/bricks"),
        "minecraft:stone_bricks" => Some("minecraft:block/stone_bricks"),
        "minecraft:mossy_stone_bricks" => Some("minecraft:block/mossy_stone_bricks"),
        "minecraft:cracked_stone_bricks" => Some("minecraft:block/cracked_stone_bricks"),
        "minecraft:chiseled_stone_bricks" => Some("minecraft:block/chiseled_stone_bricks"),
        "minecraft:mud_bricks" => Some("minecraft:block/mud_bricks"),
        "minecraft:nether_bricks" => Some("minecraft:block/nether_bricks"),
        "minecraft:red_nether_bricks" => Some("minecraft:block/red_nether_bricks"),
        "minecraft:end_stone" => Some("minecraft:block/end_stone"),
        "minecraft:end_stone_bricks" => Some("minecraft:block/end_stone_bricks"),
        "minecraft:netherrack" => Some("minecraft:block/netherrack"),
        "minecraft:soul_sand" => Some("minecraft:block/soul_sand"),
        "minecraft:soul_soil" => Some("minecraft:block/soul_soil"),
        "minecraft:basalt" => Some("minecraft:block/basalt_side"),
        "minecraft:polished_basalt" => Some("minecraft:block/polished_basalt_side"),
        "minecraft:smooth_basalt" => Some("minecraft:block/smooth_basalt"),
        "minecraft:blackstone" => Some("minecraft:block/blackstone"),
        "minecraft:polished_blackstone" => Some("minecraft:block/polished_blackstone"),
        "minecraft:polished_blackstone_bricks" => Some("minecraft:block/polished_blackstone_bricks"),
        "minecraft:obsidian" => Some("minecraft:block/obsidian"),
        "minecraft:crying_obsidian" => Some("minecraft:block/crying_obsidian"),
        "minecraft:bedrock" => Some("minecraft:block/bedrock"),
        "minecraft:glowstone" => Some("minecraft:block/glowstone"),
        "minecraft:sea_lantern" => Some("minecraft:block/sea_lantern"),
        "minecraft:glass" => Some("minecraft:block/glass"),
        "minecraft:tinted_glass" => Some("minecraft:block/tinted_glass"),
        "minecraft:ice" => Some("minecraft:block/ice"),
        "minecraft:packed_ice" => Some("minecraft:block/packed_ice"),
        "minecraft:blue_ice" => Some("minecraft:block/blue_ice"),
        "minecraft:snow_block" => Some("minecraft:block/snow"),
        "minecraft:prismarine" => Some("minecraft:block/prismarine"),
        "minecraft:prismarine_bricks" => Some("minecraft:block/prismarine_bricks"),
        "minecraft:dark_prismarine" => Some("minecraft:block/dark_prismarine"),
        "minecraft:purpur_block" => Some("minecraft:block/purpur_block"),
        "minecraft:quartz_block" => Some("minecraft:block/quartz_block_side"),
        "minecraft:smooth_quartz" => Some("minecraft:block/quartz_block_bottom"),
        "minecraft:iron_block" => Some("minecraft:block/iron_block"),
        "minecraft:gold_block" => Some("minecraft:block/gold_block"),
        "minecraft:diamond_block" => Some("minecraft:block/diamond_block"),
        "minecraft:emerald_block" => Some("minecraft:block/emerald_block"),
        "minecraft:netherite_block" => Some("minecraft:block/netherite_block"),
        "minecraft:copper_block" => Some("minecraft:block/copper_block"),
        "minecraft:lapis_block" => Some("minecraft:block/lapis_block"),
        "minecraft:coal_block" => Some("minecraft:block/coal_block"),
        "minecraft:redstone_block" => Some("minecraft:block/redstone_block"),
        "minecraft:amethyst_block" => Some("minecraft:block/amethyst_block"),
        "minecraft:raw_iron_block" => Some("minecraft:block/raw_iron_block"),
        "minecraft:raw_gold_block" => Some("minecraft:block/raw_gold_block"),
        "minecraft:raw_copper_block" => Some("minecraft:block/raw_copper_block"),
        "minecraft:oak_planks" => Some("minecraft:block/oak_planks"),
        "minecraft:spruce_planks" => Some("minecraft:block/spruce_planks"),
        "minecraft:birch_planks" => Some("minecraft:block/birch_planks"),
        "minecraft:jungle_planks" => Some("minecraft:block/jungle_planks"),
        "minecraft:acacia_planks" => Some("minecraft:block/acacia_planks"),
        "minecraft:dark_oak_planks" => Some("minecraft:block/dark_oak_planks"),
        "minecraft:mangrove_planks" => Some("minecraft:block/mangrove_planks"),
        "minecraft:cherry_planks" => Some("minecraft:block/cherry_planks"),
        "minecraft:bamboo_planks" => Some("minecraft:block/bamboo_planks"),
        "minecraft:crimson_planks" => Some("minecraft:block/crimson_planks"),
        "minecraft:warped_planks" => Some("minecraft:block/warped_planks"),
        "minecraft:oak_log" => Some("minecraft:block/oak_log"),
        "minecraft:spruce_log" => Some("minecraft:block/spruce_log"),
        "minecraft:birch_log" => Some("minecraft:block/birch_log"),
        "minecraft:jungle_log" => Some("minecraft:block/jungle_log"),
        "minecraft:acacia_log" => Some("minecraft:block/acacia_log"),
        "minecraft:dark_oak_log" => Some("minecraft:block/dark_oak_log"),
        "minecraft:mangrove_log" => Some("minecraft:block/mangrove_log"),
        "minecraft:cherry_log" => Some("minecraft:block/cherry_log"),
        "minecraft:bookshelf" => Some("minecraft:block/bookshelf"),
        "minecraft:terracotta" => Some("minecraft:block/terracotta"),
        "minecraft:white_wool" => Some("minecraft:block/white_wool"),
        "minecraft:orange_wool" => Some("minecraft:block/orange_wool"),
        "minecraft:magenta_wool" => Some("minecraft:block/magenta_wool"),
        "minecraft:light_blue_wool" => Some("minecraft:block/light_blue_wool"),
        "minecraft:yellow_wool" => Some("minecraft:block/yellow_wool"),
        "minecraft:lime_wool" => Some("minecraft:block/lime_wool"),
        "minecraft:pink_wool" => Some("minecraft:block/pink_wool"),
        "minecraft:gray_wool" => Some("minecraft:block/gray_wool"),
        "minecraft:light_gray_wool" => Some("minecraft:block/light_gray_wool"),
        "minecraft:cyan_wool" => Some("minecraft:block/cyan_wool"),
        "minecraft:purple_wool" => Some("minecraft:block/purple_wool"),
        "minecraft:blue_wool" => Some("minecraft:block/blue_wool"),
        "minecraft:brown_wool" => Some("minecraft:block/brown_wool"),
        "minecraft:green_wool" => Some("minecraft:block/green_wool"),
        "minecraft:red_wool" => Some("minecraft:block/red_wool"),
        "minecraft:black_wool" => Some("minecraft:block/black_wool"),
        "minecraft:white_concrete" => Some("minecraft:block/white_concrete"),
        "minecraft:orange_concrete" => Some("minecraft:block/orange_concrete"),
        "minecraft:magenta_concrete" => Some("minecraft:block/magenta_concrete"),
        "minecraft:light_blue_concrete" => Some("minecraft:block/light_blue_concrete"),
        "minecraft:yellow_concrete" => Some("minecraft:block/yellow_concrete"),
        "minecraft:lime_concrete" => Some("minecraft:block/lime_concrete"),
        "minecraft:pink_concrete" => Some("minecraft:block/pink_concrete"),
        "minecraft:gray_concrete" => Some("minecraft:block/gray_concrete"),
        "minecraft:light_gray_concrete" => Some("minecraft:block/light_gray_concrete"),
        "minecraft:cyan_concrete" => Some("minecraft:block/cyan_concrete"),
        "minecraft:purple_concrete" => Some("minecraft:block/purple_concrete"),
        "minecraft:blue_concrete" => Some("minecraft:block/blue_concrete"),
        "minecraft:brown_concrete" => Some("minecraft:block/brown_concrete"),
        "minecraft:green_concrete" => Some("minecraft:block/green_concrete"),
        "minecraft:red_concrete" => Some("minecraft:block/red_concrete"),
        "minecraft:black_concrete" => Some("minecraft:block/black_concrete"),
        "minecraft:acacia_wood" => Some("minecraft:block/acacia_log"),
        "minecraft:ancient_debris" => Some("minecraft:block/ancient_debris_side"),
        "minecraft:bamboo_block" => Some("minecraft:block/bamboo_block"),
        "minecraft:birch_wood" => Some("minecraft:block/birch_log"),
        "minecraft:black_concrete_powder" => Some("minecraft:block/black_concrete_powder"),
        "minecraft:black_stained_glass" => Some("minecraft:block/black_stained_glass"),
        "minecraft:black_terracotta" => Some("minecraft:block/black_terracotta"),
        "minecraft:blue_concrete_powder" => Some("minecraft:block/blue_concrete_powder"),
        "minecraft:blue_stained_glass" => Some("minecraft:block/blue_stained_glass"),
        "minecraft:blue_terracotta" => Some("minecraft:block/blue_terracotta"),
        "minecraft:bone_block" => Some("minecraft:block/bone_block_side"),
        "minecraft:brown_concrete_powder" => Some("minecraft:block/brown_concrete_powder"),
        "minecraft:brown_stained_glass" => Some("minecraft:block/brown_stained_glass"),
        "minecraft:brown_terracotta" => Some("minecraft:block/brown_terracotta"),
        "minecraft:calcite" => Some("minecraft:block/calcite"),
        "minecraft:cherry_wood" => Some("minecraft:block/cherry_log"),
        "minecraft:chiseled_copper" => Some("minecraft:block/chiseled_copper"),
        "minecraft:chiseled_deepslate" => Some("minecraft:block/chiseled_deepslate"),
        "minecraft:chiseled_nether_bricks" => Some("minecraft:block/chiseled_nether_bricks"),
        "minecraft:chiseled_polished_blackstone" => Some("minecraft:block/chiseled_polished_blackstone"),
        "minecraft:chiseled_quartz_block" => Some("minecraft:block/chiseled_quartz_block"),
        "minecraft:chiseled_red_sandstone" => Some("minecraft:block/chiseled_red_sandstone"),
        "minecraft:chiseled_resin_bricks" => Some("minecraft:block/chiseled_resin_bricks"),
        "minecraft:chiseled_sandstone" => Some("minecraft:block/chiseled_sandstone"),
        "minecraft:chiseled_tuff" => Some("minecraft:block/chiseled_tuff"),
        "minecraft:chiseled_tuff_bricks" => Some("minecraft:block/chiseled_tuff_bricks"),
        "minecraft:coal_ore" => Some("minecraft:block/coal_ore"),
        "minecraft:copper_ore" => Some("minecraft:block/copper_ore"),
        "minecraft:cracked_deepslate_bricks" => Some("minecraft:block/cracked_deepslate_bricks"),
        "minecraft:cracked_deepslate_tiles" => Some("minecraft:block/cracked_deepslate_tiles"),
        "minecraft:cracked_nether_bricks" => Some("minecraft:block/cracked_nether_bricks"),
        "minecraft:cracked_polished_blackstone_bricks" => Some("minecraft:block/cracked_polished_blackstone_bricks"),
        "minecraft:crimson_hyphae" => Some("minecraft:block/crimson_stem"),
        "minecraft:crimson_stem" => Some("minecraft:block/crimson_stem"),
        "minecraft:cut_copper" => Some("minecraft:block/cut_copper"),
        "minecraft:cut_red_sandstone" => Some("minecraft:block/cut_red_sandstone"),
        "minecraft:cyan_concrete_powder" => Some("minecraft:block/cyan_concrete_powder"),
        "minecraft:cyan_stained_glass" => Some("minecraft:block/cyan_stained_glass"),
        "minecraft:cyan_terracotta" => Some("minecraft:block/cyan_terracotta"),
        "minecraft:dark_oak_wood" => Some("minecraft:block/dark_oak_log"),
        "minecraft:deepslate_coal_ore" => Some("minecraft:block/deepslate_coal_ore"),
        "minecraft:deepslate_copper_ore" => Some("minecraft:block/deepslate_copper_ore"),
        "minecraft:deepslate_diamond_ore" => Some("minecraft:block/deepslate_diamond_ore"),
        "minecraft:deepslate_emerald_ore" => Some("minecraft:block/deepslate_emerald_ore"),
        "minecraft:deepslate_gold_ore" => Some("minecraft:block/deepslate_gold_ore"),
        "minecraft:deepslate_iron_ore" => Some("minecraft:block/deepslate_iron_ore"),
        "minecraft:deepslate_lapis_ore" => Some("minecraft:block/deepslate_lapis_ore"),
        "minecraft:deepslate_redstone_ore" => Some("minecraft:block/deepslate_redstone_ore"),
        "minecraft:diamond_ore" => Some("minecraft:block/diamond_ore"),
        "minecraft:dripstone_block" => Some("minecraft:block/dripstone_block"),
        "minecraft:emerald_ore" => Some("minecraft:block/emerald_ore"),
        "minecraft:exposed_copper" => Some("minecraft:block/exposed_copper"),
        "minecraft:exposed_cut_copper" => Some("minecraft:block/exposed_cut_copper"),
        "minecraft:gold_ore" => Some("minecraft:block/gold_ore"),
        "minecraft:gray_concrete_powder" => Some("minecraft:block/gray_concrete_powder"),
        "minecraft:gray_stained_glass" => Some("minecraft:block/gray_stained_glass"),
        "minecraft:gray_terracotta" => Some("minecraft:block/gray_terracotta"),
        "minecraft:green_concrete_powder" => Some("minecraft:block/green_concrete_powder"),
        "minecraft:green_stained_glass" => Some("minecraft:block/green_stained_glass"),
        "minecraft:green_terracotta" => Some("minecraft:block/green_terracotta"),
        "minecraft:hay_block" => Some("minecraft:block/hay_block_side"),
        "minecraft:honey_block" => Some("minecraft:block/honey_block_side"),
        "minecraft:honeycomb_block" => Some("minecraft:block/honeycomb_block"),
        "minecraft:iron_ore" => Some("minecraft:block/iron_ore"),
        "minecraft:jack_o_lantern" => Some("minecraft:block/jack_o_lantern"),
        "minecraft:jungle_wood" => Some("minecraft:block/jungle_log"),
        "minecraft:lapis_ore" => Some("minecraft:block/lapis_ore"),
        "minecraft:light_blue_concrete_powder" => Some("minecraft:block/light_blue_concrete_powder"),
        "minecraft:light_blue_stained_glass" => Some("minecraft:block/light_blue_stained_glass"),
        "minecraft:light_blue_terracotta" => Some("minecraft:block/light_blue_terracotta"),
        "minecraft:light_gray_concrete_powder" => Some("minecraft:block/light_gray_concrete_powder"),
        "minecraft:light_gray_stained_glass" => Some("minecraft:block/light_gray_stained_glass"),
        "minecraft:light_gray_terracotta" => Some("minecraft:block/light_gray_terracotta"),
        "minecraft:lime_concrete_powder" => Some("minecraft:block/lime_concrete_powder"),
        "minecraft:lime_stained_glass" => Some("minecraft:block/lime_stained_glass"),
        "minecraft:lime_terracotta" => Some("minecraft:block/lime_terracotta"),
        "minecraft:magenta_concrete_powder" => Some("minecraft:block/magenta_concrete_powder"),
        "minecraft:magenta_stained_glass" => Some("minecraft:block/magenta_stained_glass"),
        "minecraft:magenta_terracotta" => Some("minecraft:block/magenta_terracotta"),
        "minecraft:magma_block" => Some("minecraft:block/magma"),
        "minecraft:mangrove_wood" => Some("minecraft:block/mangrove_log"),
        "minecraft:melon" => Some("minecraft:block/melon_side"),
        "minecraft:moss_block" => Some("minecraft:block/moss_block"),
        "minecraft:mud" => Some("minecraft:block/mud"),
        "minecraft:nether_gold_ore" => Some("minecraft:block/nether_gold_ore"),
        "minecraft:nether_quartz_ore" => Some("minecraft:block/nether_quartz_ore"),
        "minecraft:nether_wart_block" => Some("minecraft:block/nether_wart_block"),
        "minecraft:oak_wood" => Some("minecraft:block/oak_log"),
        "minecraft:ochre_froglight" => Some("minecraft:block/ochre_froglight_side"),
        "minecraft:orange_concrete_powder" => Some("minecraft:block/orange_concrete_powder"),
        "minecraft:orange_stained_glass" => Some("minecraft:block/orange_stained_glass"),
        "minecraft:orange_terracotta" => Some("minecraft:block/orange_terracotta"),
        "minecraft:oxidized_copper" => Some("minecraft:block/oxidized_copper"),
        "minecraft:oxidized_cut_copper" => Some("minecraft:block/oxidized_cut_copper"),
        "minecraft:packed_mud" => Some("minecraft:block/packed_mud"),
        "minecraft:pale_oak_log" => Some("minecraft:block/pale_oak_log"),
        "minecraft:pale_oak_planks" => Some("minecraft:block/pale_oak_planks"),
        "minecraft:pale_oak_wood" => Some("minecraft:block/pale_oak_log"),
        "minecraft:pearlescent_froglight" => Some("minecraft:block/pearlescent_froglight_side"),
        "minecraft:pink_concrete_powder" => Some("minecraft:block/pink_concrete_powder"),
        "minecraft:pink_stained_glass" => Some("minecraft:block/pink_stained_glass"),
        "minecraft:pink_terracotta" => Some("minecraft:block/pink_terracotta"),
        "minecraft:polished_tuff" => Some("minecraft:block/polished_tuff"),
        "minecraft:pumpkin" => Some("minecraft:block/pumpkin_side"),
        "minecraft:purple_concrete_powder" => Some("minecraft:block/purple_concrete_powder"),
        "minecraft:purple_stained_glass" => Some("minecraft:block/purple_stained_glass"),
        "minecraft:purple_terracotta" => Some("minecraft:block/purple_terracotta"),
        "minecraft:quartz_bricks" => Some("minecraft:block/quartz_bricks"),
        "minecraft:red_concrete_powder" => Some("minecraft:block/red_concrete_powder"),
        "minecraft:red_stained_glass" => Some("minecraft:block/red_stained_glass"),
        "minecraft:red_terracotta" => Some("minecraft:block/red_terracotta"),
        "minecraft:redstone_ore" => Some("minecraft:block/redstone_ore"),
        "minecraft:resin_block" => Some("minecraft:block/resin_block"),
        "minecraft:resin_bricks" => Some("minecraft:block/resin_bricks"),
        "minecraft:shroomlight" => Some("minecraft:block/shroomlight"),
        "minecraft:slime_block" => Some("minecraft:block/slime_block"),
        "minecraft:smooth_stone" => Some("minecraft:block/smooth_stone"),
        "minecraft:sponge" => Some("minecraft:block/sponge"),
        "minecraft:spruce_wood" => Some("minecraft:block/spruce_log"),
        "minecraft:stripped_acacia_log" => Some("minecraft:block/stripped_acacia_log"),
        "minecraft:stripped_acacia_wood" => Some("minecraft:block/stripped_acacia_log"),
        "minecraft:stripped_bamboo_block" => Some("minecraft:block/stripped_bamboo_block"),
        "minecraft:stripped_birch_log" => Some("minecraft:block/stripped_birch_log"),
        "minecraft:stripped_birch_wood" => Some("minecraft:block/stripped_birch_log"),
        "minecraft:stripped_cherry_log" => Some("minecraft:block/stripped_cherry_log"),
        "minecraft:stripped_cherry_wood" => Some("minecraft:block/stripped_cherry_log"),
        "minecraft:stripped_crimson_hyphae" => Some("minecraft:block/stripped_crimson_stem"),
        "minecraft:stripped_crimson_stem" => Some("minecraft:block/stripped_crimson_stem"),
        "minecraft:stripped_dark_oak_log" => Some("minecraft:block/stripped_dark_oak_log"),
        "minecraft:stripped_dark_oak_wood" => Some("minecraft:block/stripped_dark_oak_log"),
        "minecraft:stripped_jungle_log" => Some("minecraft:block/stripped_jungle_log"),
        "minecraft:stripped_jungle_wood" => Some("minecraft:block/stripped_jungle_log"),
        "minecraft:stripped_mangrove_log" => Some("minecraft:block/stripped_mangrove_log"),
        "minecraft:stripped_mangrove_wood" => Some("minecraft:block/stripped_mangrove_log"),
        "minecraft:stripped_oak_log" => Some("minecraft:block/stripped_oak_log"),
        "minecraft:stripped_oak_wood" => Some("minecraft:block/stripped_oak_log"),
        "minecraft:stripped_pale_oak_log" => Some("minecraft:block/stripped_pale_oak_log"),
        "minecraft:stripped_pale_oak_wood" => Some("minecraft:block/stripped_pale_oak_log"),
        "minecraft:stripped_spruce_log" => Some("minecraft:block/stripped_spruce_log"),
        "minecraft:stripped_spruce_wood" => Some("minecraft:block/stripped_spruce_log"),
        "minecraft:stripped_warped_hyphae" => Some("minecraft:block/stripped_warped_stem"),
        "minecraft:stripped_warped_stem" => Some("minecraft:block/stripped_warped_stem"),
        "minecraft:tuff" => Some("minecraft:block/tuff"),
        "minecraft:tuff_bricks" => Some("minecraft:block/tuff_bricks"),
        "minecraft:verdant_froglight" => Some("minecraft:block/verdant_froglight_side"),
        "minecraft:warped_hyphae" => Some("minecraft:block/warped_stem"),
        "minecraft:warped_stem" => Some("minecraft:block/warped_stem"),
        "minecraft:warped_wart_block" => Some("minecraft:block/warped_wart_block"),
        "minecraft:weathered_copper" => Some("minecraft:block/weathered_copper"),
        "minecraft:weathered_cut_copper" => Some("minecraft:block/weathered_cut_copper"),
        "minecraft:wet_sponge" => Some("minecraft:block/wet_sponge"),
        "minecraft:white_concrete_powder" => Some("minecraft:block/white_concrete_powder"),
        "minecraft:white_stained_glass" => Some("minecraft:block/white_stained_glass"),
        "minecraft:white_terracotta" => Some("minecraft:block/white_terracotta"),
        "minecraft:yellow_concrete_powder" => Some("minecraft:block/yellow_concrete_powder"),
        "minecraft:yellow_stained_glass" => Some("minecraft:block/yellow_stained_glass"),
        "minecraft:yellow_terracotta" => Some("minecraft:block/yellow_terracotta"),
        "camol:camo_configurator" => Some("camol:block/camo_configurator"),
        _ => None,
    }
}
