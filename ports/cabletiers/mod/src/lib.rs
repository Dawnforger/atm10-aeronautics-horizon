//! Horizon 26.4.1 port of Cable Tiers (`cabletiers`, MIT by Ultramega).
//!
//! Pure domain rules live in [`rules`] (zero Horizon types; unit-tested in `tests/logic`).
//! Horizon host glue, block parts, persistent containers, ticking transfers, and commands live here.

pub mod rules;
mod game;

use game::{base_block_id, level_for_dimension, lock, set_cable_block, state_property, tell, to_horizon_dir, transfer_items};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Shared runtime state across hooks and block parts.
#[derive(Default)]
pub struct State {
    /// Tracked placed Cable Tiers blocks, keyed deterministically by `(dimension, pos)`.
    pub nodes: Mutex<BTreeMap<(String, [i32; 3]), rules::NodeState>>,
}

impl State {
    /// Ensure a tracked node exists for `block_id` at `(dim, pos)`, preserving existing config on recolor.
    pub fn ensure_node(&self, dim: &str, pos: [i32; 3], block_id: &str, state_str: &str) -> Option<rules::NodeState> {
        let (tier, ctype, color) = rules::parse_block_id(block_id)?;
        let active = state_property(state_str, "active")
            .map(|v| v == "true")
            .unwrap_or(true);
        let facing = state_property(state_str, "direction")
            .and_then(rules::Direction::parse)
            .unwrap_or(rules::Direction::North);

        let mut map = lock(&self.nodes);
        let key = (dim.to_owned(), pos);
        let entry = map
            .entry(key)
            .or_insert_with(|| {
                let mut n = rules::NodeState::new(tier, ctype, color, facing);
                n.active = active;
                n
            });
        // Keep user filter/mode/upgrades intact across recolors; sync tier/type/color/facing.
        entry.tier = tier;
        entry.cable_type = ctype;
        entry.color = color;
        entry.facing = facing;
        if ctype.has_active_property() {
            entry.active = active;
        }
        Some(entry.clone())
    }

    pub fn remove_node(&self, dim: &str, pos: [i32; 3]) -> Option<rules::NodeState> {
        lock(&self.nodes).remove(&(dim.to_owned(), pos))
    }

    pub fn get_node(&self, dim: &str, pos: [i32; 3]) -> Option<rules::NodeState> {
        lock(&self.nodes).get(&(dim.to_owned(), pos)).cloned()
    }

    pub fn node_count(&self) -> usize {
        lock(&self.nodes).len()
    }
}

/// Block behavior attached to all 388 Cable Tiers blocks.
struct CabletiersBlockPart(Arc<State>);

impl CabletiersBlockPart {
    fn handle_inspect_or_cycle(
        &self,
        host: &mut dyn ServerHost,
        state: BlockState,
        click: &BlockClick<'_>,
    ) -> Option<InteractionResult> {
        let state_str = host.block_state_string(state)?;
        let bid = base_block_id(&state_str).to_owned();
        if rules::parse_block_id(&bid).is_none() {
            return None;
        }
        let dim = click.dimension.key().id().to_owned();
        let pos = click.pos;
        let _ = self.0.ensure_node(&dim, pos, &bid, &state_str);

        let sneaking = host
            .player(click.player)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            .unwrap_or(false);

        if sneaking {
            let (msg, updated) = {
                let mut map = lock(&self.0.nodes);
                let Some(node) = map.get_mut(&(dim.clone(), pos)) else {
                    return None;
                };
                let change = node.cycle_mode();
                let summary = format!("[Cable Tiers] {} -> {}", node.block_id(), change);
                (summary, node.clone())
            };
            if updated.cable_type.has_active_property()
                && let Some(level) = level_for_dimension(host, &dim)
            {
                set_cable_block(host, level, pos, &updated);
            }
            tell(host, click.player, msg);
            return Some(InteractionResult::Success);
        }

        if let Some(node) = self.0.get_node(&dim, pos) {
            tell(host, click.player, node.summary(pos));
            return Some(InteractionResult::Success);
        }
        None
    }
}

#[mod_api::horizon_part]
impl BlockPart for CabletiersBlockPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.side != LogicalSide::Server {
            return None;
        }
        self.handle_inspect_or_cycle(host, event.state, event.click)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.side != LogicalSide::Server {
            return None;
        }
        let stack = event.click.stack?;
        let item_id = game::stack_item_id(host, stack)?;
        let state_str = host.block_state_string(event.state)?;
        let bid = base_block_id(&state_str).to_owned();

        // In-world recoloring with any of the 16 vanilla dyes.
        if let Some(new_id) = rules::recolored_block_id(&bid, &item_id) {
            let dim = event.click.dimension.key().id().to_owned();
            let pos = event.click.pos;
            let _ = self.0.ensure_node(&dim, pos, &bid, &state_str);
            let updated = {
                let mut map = lock(&self.0.nodes);
                let Some(node) = map.get_mut(&(dim.clone(), pos)) else {
                    return None;
                };
                if let Some((t, ct, c)) = rules::parse_block_id(&new_id) {
                    node.tier = t;
                    node.cable_type = ct;
                    node.color = c;
                }
                node.clone()
            };
            if let Some(level) = level_for_dimension(host, &dim) {
                set_cable_block(host, level, pos, &updated);
            }
            tell(host, event.click.player, format!("[Cable Tiers] Recolored to {new_id}"));
            return Some(InteractionResult::Success);
        }

        // Sneak + click with non-dye cycles mode/active state.
        let sneaking = host
            .player(event.click.player)
            .and_then(|p| p.entity().is_shift_key_down(&*host))
            .unwrap_or(false);
        if sneaking {
            return self.handle_inspect_or_cycle(host, event.state, event.click);
        }
        None
    }
}

/// Command usages registered under `/cabletiers`.
pub const COMMANDS: [&str; 10] = [
    "cabletiers info",
    "cabletiers stats <tier:word>",
    "cabletiers stats <tier:word> <type:word>",
    "cabletiers filter <pos:block_pos> list",
    "cabletiers filter <pos:block_pos> clear",
    "cabletiers filter <pos:block_pos> add <entry:greedy_string>",
    "cabletiers filter <pos:block_pos> remove <entry:greedy_string>",
    "cabletiers filter <pos:block_pos> mode <mode:word>",
    "cabletiers mode <pos:block_pos> <mode:word>",
    "cabletiers recolor <pos:block_pos> <color:word>",
];

fn all_slots(n: usize) -> Vec<usize> {
    (0..n).collect()
}

fn mod_container_for(slots: usize) -> ModContainer {
    let all = all_slots(slots);
    ModContainer {
        slots,
        faces: [all.clone(), all.clone(), all.clone(), all.clone(), all.clone(), all.clone()],
        inputs: all.clone(),
        outputs: all,
        menu: None,
    }
}

fn command_word<'a>(cmd: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match cmd.argument(name)? {
        CommandArgumentValue::String(s) => Some(s.as_str()),
        _ => None,
    }
}

fn command_pos(cmd: &CommandInvocation, name: &str) -> Option<[i32; 3]> {
    match cmd.argument(name)? {
        CommandArgumentValue::BlockPos(p) => Some(*p),
        _ => None,
    }
}

fn format_tier_stats(tier: rules::Tier, only_type: Option<rules::CableType>) -> String {
    let mut parts = Vec::new();
    let types: &[rules::CableType] = match only_type {
        Some(t) => std::slice::from_ref(match t {
            rules::CableType::Importer => &rules::CableType::Importer,
            rules::CableType::Exporter => &rules::CableType::Exporter,
            rules::CableType::Destructor => &rules::CableType::Destructor,
            rules::CableType::Constructor => &rules::CableType::Constructor,
            rules::CableType::DiskInterface => &rules::CableType::DiskInterface,
            rules::CableType::Autocrafter => &rules::CableType::Autocrafter,
            rules::CableType::Interface => &rules::CableType::Interface,
        }),
        None => &rules::CableType::ALL,
    };
    for &ct in types {
        let e = rules::energy_usage(tier, ct);
        let s = rules::speed(tier, ct);
        let st = rules::has_stack_upgrade_integrated(tier, ct);
        match ct {
            rules::CableType::Interface => parts.push(format!(
                "{}: {}FE/t slots={} quota={}x",
                ct.as_str(),
                e,
                tier.interface_slots_count(),
                rules::transfer_quota_multiplier(tier)
            )),
            rules::CableType::Autocrafter => parts.push(format!(
                "{}: {}FE/t speed={}x patterns={} rate={}t",
                ct.as_str(),
                e,
                s,
                tier.filter_slots_count(),
                rules::autocrafter_tick_rate(0, tier)
            )),
            rules::CableType::DiskInterface => parts.push(format!(
                "{}: {}FE/t disks={} filters={} stack={}",
                ct.as_str(),
                e,
                rules::DISK_INTERFACE_SLOTS,
                tier.filter_slots_count(),
                st
            )),
            _ => parts.push(format!(
                "{}: {}FE/t speed={}x filters={} stack={}",
                ct.as_str(),
                e,
                s,
                tier.filter_slots_count(),
                st
            )),
        }
    }
    format!("[Cable Tiers] tier={} | {}", tier.as_str(), parts.join(" ; "))
}

/// Execute a `/cabletiers` command. Returns `None` if it belongs to another mod.
pub fn run_command(
    s: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<Text> {
    let words: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&rules::MOD_ID) {
        return None;
    }
    let dim = match source {
        CommandSource::Player { .. } => "minecraft:overworld",
        _ => "minecraft:overworld",
    };

    let msg = match words.as_slice() {
        ["cabletiers", "info"] => format!(
            "[Cable Tiers] v0.1.0-alpha.1 | blocks={} (7 types x 4 tiers, 16 colors on 6 types) | tracked_nodes={}",
            rules::TOTAL_BLOCKS,
            s.node_count()
        ),
        ["cabletiers", "stats"] => {
            let Some(tier_s) = command_word(cmd, "tier") else {
                return Some(Text::literal("[Cable Tiers] Missing tier (elite|ultra|mega|creative)"));
            };
            let Some(tier) = rules::Tier::parse(tier_s) else {
                return Some(Text::literal(format!("[Cable Tiers] Unknown tier: {tier_s}")));
            };
            let only_type = match command_word(cmd, "type") {
                Some(ts) => match rules::CableType::parse(ts) {
                    Some(ct) => Some(ct),
                    None => {
                        return Some(Text::literal(format!("[Cable Tiers] Unknown type: {ts}")));
                    }
                },
                None => None,
            };
            format_tier_stats(tier, only_type)
        }
        ["cabletiers", "filter", sub @ ("list" | "clear" | "add" | "remove" | "mode")] => {
            let Some(pos) = command_pos(cmd, "pos") else {
                return Some(Text::literal("[Cable Tiers] Missing block position"));
            };
            let mut map = lock(&s.nodes);
            let Some(node) = map.get_mut(&(dim.to_owned(), pos)) else {
                return Some(Text::literal(format!(
                    "[Cable Tiers] No tracked node at ({},{},{})",
                    pos[0], pos[1], pos[2]
                )));
            };
            match *sub {
                "list" => {
                    let entries: Vec<String> = node.filter.entries.iter().map(|e| e.display()).collect();
                    format!(
                        "[Cable Tiers] filter ({}/{}, mode={}, fuzzy={}): [{}]",
                        entries.len(),
                        node.filter.max_slots,
                        node.filter.mode.as_str(),
                        node.filter.fuzzy,
                        entries.join(", ")
                    )
                }
                "clear" => {
                    node.filter.clear();
                    "[Cable Tiers] Filter cleared".to_string()
                }
                "add" => {
                    let Some(raw) = command_word(cmd, "entry") else {
                        return Some(Text::literal("[Cable Tiers] Missing filter entry"));
                    };
                    let Some(entry) = rules::FilterEntry::parse(raw) else {
                        return Some(Text::literal(format!("[Cable Tiers] Invalid filter entry: {raw}")));
                    };
                    if node.filter.add(entry.clone()) {
                        format!("[Cable Tiers] Added filter entry {}", entry.display())
                    } else {
                        format!("[Cable Tiers] Filter entry not added (duplicate or full): {}", entry.display())
                    }
                }
                "remove" => {
                    let Some(raw) = command_word(cmd, "entry") else {
                        return Some(Text::literal("[Cable Tiers] Missing filter entry"));
                    };
                    let Some(entry) = rules::FilterEntry::parse(raw) else {
                        return Some(Text::literal(format!("[Cable Tiers] Invalid filter entry: {raw}")));
                    };
                    if node.filter.remove(&entry) {
                        format!("[Cable Tiers] Removed filter entry {}", entry.display())
                    } else {
                        format!("[Cable Tiers] Entry not in filter: {}", entry.display())
                    }
                }
                "mode" => {
                    let Some(ms) = command_word(cmd, "mode") else {
                        return Some(Text::literal("[Cable Tiers] Missing filter mode (allowlist|blocklist)"));
                    };
                    let Some(mode) = rules::FilterMode::parse(ms) else {
                        return Some(Text::literal(format!("[Cable Tiers] Unknown filter mode: {ms}")));
                    };
                    node.filter.mode = mode;
                    format!("[Cable Tiers] filter_mode={}", mode.as_str())
                }
                _ => "[Cable Tiers] Unknown filter subcommand".to_string(),
            }
        }
        ["cabletiers", "mode"] => {
            let Some(pos) = command_pos(cmd, "pos") else {
                return Some(Text::literal("[Cable Tiers] Missing block position"));
            };
            let Some(ms) = command_word(cmd, "mode") else {
                return Some(Text::literal("[Cable Tiers] Missing mode"));
            };
            let mut map = lock(&s.nodes);
            let Some(node) = map.get_mut(&(dim.to_owned(), pos)) else {
                return Some(Text::literal(format!(
                    "[Cable Tiers] No tracked node at ({},{},{})",
                    pos[0], pos[1], pos[2]
                )));
            };
            if let Some(im) = rules::ImportMode::parse(ms) {
                node.import_mode = im;
                format!("[Cable Tiers] import_mode={}", im.as_str())
            } else if let Some(sm) = rules::SchedulingMode::parse(ms) {
                node.scheduling_mode = sm;
                format!("[Cable Tiers] scheduling_mode={}", sm.as_str())
            } else if let Some(fm) = rules::FilterMode::parse(ms) {
                node.filter.mode = fm;
                format!("[Cable Tiers] filter_mode={}", fm.as_str())
            } else {
                format!("[Cable Tiers] Unknown mode: {ms}")
            }
        }
        ["cabletiers", "recolor"] => {
            let Some(pos) = command_pos(cmd, "pos") else {
                return Some(Text::literal("[Cable Tiers] Missing block position"));
            };
            let Some(cs) = command_word(cmd, "color") else {
                return Some(Text::literal("[Cable Tiers] Missing color"));
            };
            let Some(color) = rules::Color::parse(cs) else {
                return Some(Text::literal(format!("[Cable Tiers] Unknown color: {cs}")));
            };
            let updated = {
                let mut map = lock(&s.nodes);
                let Some(node) = map.get_mut(&(dim.to_owned(), pos)) else {
                    return Some(Text::literal(format!(
                        "[Cable Tiers] No tracked node at ({},{},{})",
                        pos[0], pos[1], pos[2]
                    )));
                };
                if !node.cable_type.supports_color() {
                    return Some(Text::literal("[Cable Tiers] Block type does not support color"));
                }
                node.color = Some(color);
                node.clone()
            };
            if let Some(level) = level_for_dimension(host, dim) {
                set_cable_block(host, level, pos, &updated);
            }
            format!("[Cable Tiers] Recolored to {}", updated.block_id())
        }
        _ => "[Cable Tiers] Usage: /cabletiers info | stats <tier> [type] | filter ... | mode ... | recolor ...".to_string(),
    };
    Some(Text::literal(msg))
}

#[derive(Default)]
pub struct Cabletiers {
    pub state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for Cabletiers {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let part_state = self.state.clone();
        for path in rules::all_block_paths() {
            let full = format!("{}:{path}", rules::MOD_ID);
            let key = r.block_key(&full);
            r.block_part(key, CabletiersBlockPart(part_state.clone()));

            // Declare persistent inventories on machine blocks matching Cable Tiers slot counts.
            if let Some((tier, ctype, _)) = rules::parse_block_id(&full) {
                match ctype {
                    rules::CableType::Interface => {
                        r.block_container(&key, mod_container_for(tier.interface_slots_count()));
                        r.block_container_keeps_contents(&key);
                    }
                    rules::CableType::DiskInterface => {
                        r.block_container(&key, mod_container_for(rules::DISK_INTERFACE_SLOTS));
                        r.block_container_keeps_contents(&key);
                    }
                    rules::CableType::Autocrafter => {
                        r.block_container(&key, mod_container_for(tier.filter_slots_count()));
                        r.block_container_keeps_contents(&key);
                    }
                    _ => {}
                }
            }
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(line);
                Flow::Cancel
            }
        }
    }

    fn block_changed(&self, level: &dyn LevelHost, event: &mut BlockChangedEvent) {
        let dim = event.dimension.key().id().to_owned();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let old_str = level.state_string(event.old).unwrap_or_default();
        let new_str = level.state_string(event.new).unwrap_or_default();
        let old_bid = base_block_id(&old_str);
        let new_bid = base_block_id(&new_str);
        let old_is_ct = rules::parse_block_id(old_bid).is_some();
        let new_is_ct = rules::parse_block_id(new_bid).is_some();

        if new_is_ct {
            let _ = self.state.ensure_node(&dim, pos, new_bid, &new_str);
        } else if old_is_ct {
            let _ = self.state.remove_node(&dim, pos);
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        // Snapshot nodes ready to execute a cycle this tick.
        let ready: Vec<((String, [i32; 3]), rules::NodeState)> = {
            let mut map = lock(&self.state.nodes);
            let mut out = Vec::new();
            for (k, node) in map.iter_mut() {
                if node.step_tick() {
                    out.push((k.clone(), node.clone()));
                }
            }
            out
        };

        for ((dim, pos), mut node) in ready {
            let Some(level) = level_for_dimension(host, &dim) else {
                continue;
            };
            let max_items = node.items_per_cycle();
            let front_dir = node.facing;
            let back_dir = front_dir.opposite();
            let front_pos = front_dir.step(pos);
            let back_pos = back_dir.step(pos);

            let moved = match node.cable_type {
                rules::CableType::Exporter => transfer_items(
                    host,
                    level,
                    back_pos,
                    Some(to_horizon_dir(front_dir)),
                    front_pos,
                    Some(to_horizon_dir(back_dir)),
                    max_items,
                    &node.filter,
                    node.scheduling_mode,
                    &mut node.rr_cursor,
                    &mut node.rng_seed,
                ),
                rules::CableType::Importer => transfer_items(
                    host,
                    level,
                    front_pos,
                    Some(to_horizon_dir(back_dir)),
                    back_pos,
                    Some(to_horizon_dir(front_dir)),
                    max_items,
                    &node.filter,
                    node.scheduling_mode,
                    &mut node.rr_cursor,
                    &mut node.rng_seed,
                ),
                rules::CableType::Interface => transfer_items(
                    host,
                    level,
                    pos,
                    None,
                    back_pos,
                    Some(to_horizon_dir(front_dir)),
                    max_items,
                    &node.filter,
                    node.scheduling_mode,
                    &mut node.rr_cursor,
                    &mut node.rng_seed,
                ),
                _ => 0,
            };

            if moved > 0 {
                let mut map = lock(&self.state.nodes);
                if let Some(live) = map.get_mut(&(dim, pos)) {
                    live.rr_cursor = node.rr_cursor;
                    live.rng_seed = node.rng_seed;
                    live.total_transferred = live.total_transferred.saturating_add(moved);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_388_blocks_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("cabletiers", Box::new(Cabletiers::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert_eq!(rules::all_block_paths().len(), 388);
            assert!(rules::is_valid_id("cabletiers"));
        });
    }

    #[test]
    fn state_preserves_filter_and_upgrades_across_recolor() {
        let state = State::default();
        let pos = [4, 64, -2];
        let n = state
            .ensure_node("minecraft:overworld", pos, "cabletiers:elite_exporter", "cabletiers:elite_exporter[direction=east]")
            .expect("node created");
        assert_eq!(n.facing, rules::Direction::East);
        assert_eq!(n.color, Some(rules::Color::Gray));

        {
            let mut map = lock(&state.nodes);
            let live = map.get_mut(&("minecraft:overworld".into(), pos)).unwrap();
            live.filter.add(rules::FilterEntry::Tag("c:ingots".into()));
            live.speed_upgrades = 3;
        }

        let updated = state
            .ensure_node("minecraft:overworld", pos, "cabletiers:red_elite_exporter", "cabletiers:red_elite_exporter[direction=east]")
            .expect("node updated");
        assert_eq!(updated.color, Some(rules::Color::Red));
        assert_eq!(updated.speed_upgrades, 3);
        assert_eq!(updated.filter.entries, vec![rules::FilterEntry::Tag("c:ingots".into())]);
        assert!(state.remove_node("minecraft:overworld", pos).is_some());
        assert_eq!(state.node_count(), 0);
    }

    #[test]
    fn tier_stats_formatter_reports_exact_upstream_values() {
        let s = format_tier_stats(rules::Tier::Mega, Some(rules::CableType::Interface));
        assert!(s.contains("17FE/t"));
        assert!(s.contains("slots=27"));
        assert!(s.contains("quota=200x"));

        let c = format_tier_stats(rules::Tier::Creative, Some(rules::CableType::Autocrafter));
        assert!(c.contains("0FE/t"));
        assert!(c.contains("speed=100x"));
        assert!(c.contains("patterns=54"));
        assert!(c.contains("rate=0t"));
    }
}
