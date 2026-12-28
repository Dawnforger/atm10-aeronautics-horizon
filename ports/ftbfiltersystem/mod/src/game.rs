//! Horizon 26.4.1 host bridge for FTB Filter System (`ftbfiltersystem`).
//!
//! Connects the pure-Rust rules in `rules.rs` to Horizon's `Host`,
//! `ServerHost`, `ClientHost`, `ItemPart`, and command dispatcher.

use crate::rules::{self, Filter, FilterCache, FilterError, ItemSnapshot, SnbtValue};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Wrapper to read/write any NBT component by id through Horizon's `Component` trait.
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

/// Custom filter predicate callback registered by Rust code / addons.
pub type CustomMatcher = Box<dyn Fn(&dyn Host, &ItemStack, &str) -> bool + Send + Sync>;

fn global_cache() -> &'static Mutex<FilterCache> {
    static CACHE: OnceLock<Mutex<FilterCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(FilterCache::with_default_capacity()))
}

fn custom_matchers() -> &'static Mutex<BTreeMap<String, CustomMatcher>> {
    static MATCHERS: OnceLock<Mutex<BTreeMap<String, CustomMatcher>>> = OnceLock::new();
    MATCHERS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Register a custom filter matcher callback for `custom(<event_id>/<extra_data>)`.
pub fn register_custom_matcher(
    event_id: impl Into<String>,
    matcher: impl Fn(&dyn Host, &ItemStack, &str) -> bool + Send + Sync + 'static,
) {
    lock(custom_matchers()).insert(event_id.into(), Box::new(matcher));
}

/// Parse a filter expression through the shared 1000-entry LRU cache.
pub fn parse_cached(raw: &str) -> Result<Filter, FilterError> {
    lock(global_cache()).get_or_parse(raw)
}

/// Clear the shared filter LRU cache and return how many entries were dropped.
pub fn clear_cache() -> usize {
    let mut cache = lock(global_cache());
    let count = cache.len();
    cache.clear();
    count
}

/// Read the filter expression stored on a Smart Filter stack.
///
/// Checks `minecraft:custom_data["ftbfiltersystem:filter"]` first (Horizon's
/// persistent carrier), falling back to a raw `ftbfiltersystem:filter` component
/// if present (e.g. imported 1.21.1 item data).
pub fn read_filter_string(stack: &ItemStack) -> String {
    if let Some(Tag::Compound(data)) = stack.get(&Nbt("minecraft:custom_data")) {
        if let Some(Tag::String(s)) = data.get(&rules::FILTER_DATA_KEY.into()) {
            return s.to_string_lossy();
        }
    }
    if let Some(Tag::String(s)) = stack.get(&Nbt(rules::FILTER_DATA_KEY)) {
        return s.to_string_lossy();
    }
    String::new()
}

/// Persist `filter_str` onto a Smart Filter stack inside `minecraft:custom_data`,
/// preserving any unrelated keys already present in `custom_data`.
pub fn write_filter_string(stack: &mut ItemStack, filter_str: &str) -> Result<(), StackError> {
    let mut custom = match stack.get(&Nbt("minecraft:custom_data")) {
        Some(Tag::Compound(map)) => map,
        _ => Compound::new(),
    };
    custom.insert(
        rules::FILTER_DATA_KEY.into(),
        Tag::String(filter_str.into()),
    );
    stack.set(&Nbt("minecraft:custom_data"), Tag::Compound(custom))
}

/// Return true if `stack` is `ftbfiltersystem:smart_filter`.
pub fn is_smart_filter(host: &dyn Host, stack: &ItemStack) -> bool {
    stack.item().id(host) == rules::SMART_FILTER_ID
}

/// Convert a Horizon `Tag` into a pure-Rust [`SnbtValue`].
pub fn nbt_to_snbt(tag: &Tag) -> SnbtValue {
    match tag {
        Tag::End => SnbtValue::Byte(0),
        Tag::Byte(v) => SnbtValue::Byte(*v),
        Tag::Short(v) => SnbtValue::Short(*v),
        Tag::Int(v) => SnbtValue::Int(*v),
        Tag::Long(v) => SnbtValue::Long(*v),
        Tag::Float(bits) => SnbtValue::Float(f32::from_bits(*bits)),
        Tag::Double(bits) => SnbtValue::Double(f64::from_bits(*bits)),
        Tag::String(s) => SnbtValue::String(s.to_string_lossy()),
        Tag::ByteArray(vals) => SnbtValue::ByteArray(vals.iter().map(|b| *b as i8).collect()),
        Tag::IntArray(vals) => SnbtValue::IntArray(vals.clone()),
        Tag::LongArray(vals) => SnbtValue::LongArray(vals.clone()),
        Tag::List(items) => SnbtValue::List(items.iter().map(nbt_to_snbt).collect()),
        Tag::Compound(map) => {
            let mut out = BTreeMap::new();
            for (k, v) in map.iter() {
                out.insert(k.to_string_lossy(), nbt_to_snbt(v));
            }
            SnbtValue::Compound(out)
        }
    }
}

/// Extract a stack's `minecraft:custom_data` or any effective component via `ItemResource`.
fn effective_component_tag(host: &dyn Host, stack: &ItemStack, id: &str) -> Option<Tag> {
    let cid = ComponentId::new(id)?;
    ItemResource::of(stack).value(host, &cid)
}

/// Adapter exposing a Horizon `ItemStack` through the pure-Rust [`ItemSnapshot`] trait.
pub struct HostItemSnapshot<'a> {
    host: &'a dyn Host,
    stack: &'a ItemStack,
    item_id: String,
}

impl<'a> HostItemSnapshot<'a> {
    pub fn new(host: &'a dyn Host, stack: &'a ItemStack) -> Self {
        let item_id = stack.item().id(host);
        Self {
            host,
            stack,
            item_id,
        }
    }
}

impl ItemSnapshot for HostItemSnapshot<'_> {
    fn item_id(&self) -> &str {
        &self.item_id
    }

    fn count(&self) -> u32 {
        self.stack.count()
    }

    fn max_stack_size(&self) -> u32 {
        if let Some(tag) = effective_component_tag(self.host, self.stack, "minecraft:max_stack_size")
        {
            if let Some(v) = nbt_to_snbt(&tag).as_i64() {
                return v.max(1) as u32;
            }
        }
        self.host.max_stack_size(self.stack.item()).unwrap_or(64)
    }

    fn damage(&self) -> u32 {
        self.stack.damage()
    }

    fn max_damage(&self) -> u32 {
        if let Some(tag) = effective_component_tag(self.host, self.stack, "minecraft:max_damage") {
            if let Some(v) = nbt_to_snbt(&tag).as_i64() {
                return v.max(0) as u32;
            }
        }
        self.host.max_damage(self.stack.item()).unwrap_or(0)
    }

    fn is_block_item(&self) -> bool {
        self.host
            .item_block(self.stack.item())
            .is_some_and(|b| b.id(self.host) != "minecraft:air")
    }

    fn in_item_tag(&self, tag_id: &str) -> bool {
        let Ok(ident) = Identifier::parse(tag_id) else {
            return false;
        };
        let Some(tag_key) = self.host.tags().key(&ident) else {
            return false;
        };
        self.host
            .tags()
            .is_in_tag(self.stack.item(), tag_key)
            .unwrap_or(false)
    }

    fn food_nutrition(&self) -> i32 {
        let Some(Tag::Compound(food)) =
            effective_component_tag(self.host, self.stack, "minecraft:food")
        else {
            return 0;
        };
        match food.get(&"nutrition".into()) {
            Some(Tag::Int(n)) => *n,
            Some(Tag::Short(n)) => *n as i32,
            Some(Tag::Byte(n)) => *n as i32,
            Some(Tag::Long(n)) => *n as i32,
            _ => 0,
        }
    }

    fn has_component_patch(&self) -> bool {
        self.stack
            .components()
            .is_some_and(|c| !c.as_nbt().is_empty())
    }

    fn component_value(&self, component_id: &str) -> Option<SnbtValue> {
        let norm = rules::normalize_minecraft_id(component_id)?;
        effective_component_tag(self.host, self.stack, &norm).map(|t| nbt_to_snbt(&t))
    }

    fn patch_components(&self) -> BTreeMap<String, SnbtValue> {
        let mut out = BTreeMap::new();
        if let Some(patch) = self.stack.components() {
            for (k, v) in patch.as_nbt().iter() {
                let key = k.to_string_lossy();
                if !key.starts_with('!') {
                    out.insert(key, nbt_to_snbt(v));
                }
            }
        }
        out
    }

    fn match_custom(&self, event_id: &str, extra_data: &str) -> bool {
        let map = lock(custom_matchers());
        map.get(event_id)
            .is_some_and(|cb| cb(self.host, self.stack, extra_data))
    }
}

/// Evaluate a parsed [`Filter`] against a Horizon `ItemStack`.
pub fn test_filter_stack(host: &dyn Host, filter: &Filter, stack: &ItemStack) -> bool {
    let snap = HostItemSnapshot::new(host, stack);
    filter.matches(&snap)
}

/// Parse and evaluate a raw filter string against a Horizon `ItemStack`.
pub fn test_raw_stack(
    host: &dyn Host,
    filter_str: &str,
    stack: &ItemStack,
) -> Result<bool, FilterError> {
    let filter = parse_cached(filter_str)?;
    Ok(test_filter_stack(host, &filter, stack))
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

fn send_ok(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

fn send_fail(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.mod_command_fail(Text::literal(text.into()));
}

fn item_display_label(host: &dyn Host, stack: &ItemStack) -> String {
    stack
        .display_name_plain(host)
        .unwrap_or_else(|| stack.item().id(host))
}

fn try_match_for_player(
    host: &mut dyn ServerHost,
    player: PlayerRef,
) -> Result<(bool, String), String> {
    let living = host.living(player.entity()).ok_or("Player entity unavailable")?;
    let main = living
        .hand_item(&*host, Hand::Main)
        .filter(|s| is_smart_filter(&*host, s))
        .ok_or_else(|| "Hold a Smart Filter in your main hand.".to_owned())?;
    let off = living
        .hand_item(&*host, Hand::Off)
        .ok_or_else(|| "Hold an item to test in your offhand.".to_owned())?;
    let raw = read_filter_string(&main);
    let filter = parse_cached(&raw).map_err(|e| format!("Filter parse failed: {e}"))?;
    let matched = test_filter_stack(&*host, &filter, &off);
    let label = item_display_label(&*host, &off);
    if matched {
        Ok((true, format!("✔ Matched: {label}")))
    } else {
        Ok((false, format!("✘ Not matched: {label}")))
    }
}

/// Dispatch `/ftbfiltersystem ...` commands. Returns `Flow::Cancel` when handled.
pub fn run_command(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Flow {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&rules::MOD_ID) {
        return Flow::Continue;
    }

    match words.as_slice() {
        ["ftbfiltersystem", "parse"] => {
            let Some(CommandArgumentValue::String(expr)) = command.argument("expr") else {
                send_fail(host, "Usage: /ftbfiltersystem parse <expression>");
                return Flow::Cancel;
            };
            match parse_cached(expr) {
                Ok(filter) => {
                    for line in rules::format_dump_lines(&filter) {
                        send_ok(host, line);
                    }
                }
                Err(e) => send_fail(host, format!("Parse failed: {e}")),
            }
            Flow::Cancel
        }

        ["ftbfiltersystem", "cache", "clear"] => {
            let cleared = clear_cache();
            send_ok(host, format!("Filter cache cleared ({cleared} entries removed)."));
            Flow::Cancel
        }

        ["ftbfiltersystem", "get_filter"] => {
            handle_get_filter(host, source, false);
            Flow::Cancel
        }

        ["ftbfiltersystem", "get_filter", "pretty"] => {
            handle_get_filter(host, source, true);
            Flow::Cancel
        }

        ["ftbfiltersystem", "set_filter"] => {
            let Some(CommandArgumentValue::String(expr)) = command.argument("expr") else {
                send_fail(host, "Usage: /ftbfiltersystem set_filter <expression>");
                return Flow::Cancel;
            };
            handle_set_filter(host, source, expr);
            Flow::Cancel
        }

        ["ftbfiltersystem", "try_match"] => {
            let CommandSource::Player { player, .. } = source else {
                send_fail(host, "This command must be run by a player.");
                return Flow::Cancel;
            };
            match try_match_for_player(host, *player) {
                Ok((_matched, msg)) => send_ok(host, msg),
                Err(err) => send_fail(host, err),
            }
            Flow::Cancel
        }

        ["ftbfiltersystem", "dump_components"] => {
            handle_dump_components(host, source, false);
            Flow::Cancel
        }

        ["ftbfiltersystem", "dump_components", "all"] => {
            handle_dump_components(host, source, true);
            Flow::Cancel
        }

        _ => Flow::Continue,
    }
}

fn handle_get_filter(host: &mut dyn ServerHost, source: &CommandSource, pretty: bool) {
    let CommandSource::Player { player, .. } = source else {
        send_fail(host, "This command must be run by a player.");
        return;
    };
    let Some(living) = host.living(player.entity()) else {
        send_fail(host, "Player entity unavailable.");
        return;
    };
    let Some(main) = living
        .hand_item(&*host, Hand::Main)
        .filter(|s| is_smart_filter(&*host, s))
    else {
        send_fail(host, "Hold a Smart Filter in your main hand.");
        return;
    };
    let raw = read_filter_string(&main);
    if raw.is_empty() {
        send_fail(host, "This Smart Filter is not configured.");
        return;
    }
    if pretty {
        match parse_cached(&raw) {
            Ok(filter) => {
                for line in rules::format_dump_lines(&filter) {
                    send_ok(host, line);
                }
            }
            Err(e) => send_fail(host, format!("Parse failed: {e}")),
        }
    } else {
        send_ok(host, raw);
    }
}

fn handle_set_filter(host: &mut dyn ServerHost, source: &CommandSource, expr: &str) {
    let CommandSource::Player { player, .. } = source else {
        send_fail(host, "This command must be run by a player.");
        return;
    };
    let filter = match parse_cached(expr) {
        Ok(f) => f,
        Err(e) => {
            send_fail(host, format!("Parse failed: {e}"));
            return;
        }
    };
    let Some(living) = host.living(player.entity()) else {
        send_fail(host, "Player entity unavailable.");
        return;
    };
    let Some(mut main) = living
        .hand_item(&*host, Hand::Main)
        .filter(|s| is_smart_filter(&*host, s))
    else {
        send_fail(host, "Hold a Smart Filter in your main hand.");
        return;
    };
    let normalized = rules::format_filter(&filter);
    if let Err(e) = write_filter_string(&mut main, &normalized) {
        send_fail(host, format!("Failed to save filter: {e:?}"));
        return;
    }
    if !living
        .set_hand_item(host, Hand::Main, Some(main))
        .unwrap_or(false)
    {
        send_fail(host, "Failed to update main-hand item.");
        return;
    }
    send_ok(host, format!("Filter saved: {normalized}"));
}

fn handle_dump_components(host: &mut dyn ServerHost, source: &CommandSource, all: bool) {
    let CommandSource::Player { player, .. } = source else {
        send_fail(host, "This command must be run by a player.");
        return;
    };
    let Some(living) = host.living(player.entity()) else {
        send_fail(host, "Player entity unavailable.");
        return;
    };
    let Some(main) = living.hand_item(&*host, Hand::Main) else {
        send_fail(host, "Hold an item in your main hand.");
        return;
    };
    let label = item_display_label(&*host, &main);
    let mut lines = Vec::new();
    if let Some(patch) = main.components() {
        for (k, v) in patch.as_nbt().iter() {
            let key = k.to_string_lossy();
            lines.push(format!("{key}: {}", nbt_to_snbt(v)));
        }
    }
    if all {
        for known in [
            "minecraft:max_stack_size",
            "minecraft:max_damage",
            "minecraft:damage",
            "minecraft:food",
            "minecraft:rarity",
            "minecraft:enchantments",
            "minecraft:custom_data",
        ] {
            if !lines.iter().any(|l| l.starts_with(known)) {
                if let Some(tag) = effective_component_tag(&*host, &main, known) {
                    lines.push(format!("{known}: {} (default)", nbt_to_snbt(&tag)));
                }
            }
        }
    }
    if lines.is_empty() {
        send_ok(host, format!("No components found on {label}."));
        return;
    }
    send_ok(
        host,
        format!("Components on {label} ({}):", lines.len()),
    );
    for line in lines {
        send_ok(host, line);
    }
}

/// Horizon `ItemPart` attached to `ftbfiltersystem:smart_filter`.
///
/// Mirrors upstream `SmartFilterItem`:
/// - Crouch + right-click (server): tests offhand item against the filter and reports match.
/// - Standing + right-click (server): prints current filter string & CLI configuration hint
///   (Horizon 0342a42 does not expose arbitrary client GUI screens for `FilterScreen`).
/// - Tooltip (client): clean-room hint + configured filter string.
pub struct SmartFilterPart;

#[mod_api::horizon_part]
impl ItemPart for SmartFilterPart {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if event.hand != Hand::Main {
            return None;
        }
        let HostSide::Server(server) = host else {
            return None;
        };
        let Some(player) = server.player(event.player) else {
            return None;
        };
        let crouching = player.entity().is_crouching(&*server).unwrap_or(false);
        if crouching {
            match try_match_for_player(server, player) {
                Ok((_, msg)) => tell(server, event.player, msg),
                Err(err) => tell(server, event.player, err),
            }
        } else {
            let raw = read_filter_string(event.stack);
            if raw.is_empty() {
                tell(
                    server,
                    event.player,
                    "Smart Filter is unconfigured. Use /ftbfiltersystem set_filter <expr> (e.g. item(minecraft:stone)) or crouch-use with an offhand item to test.",
                );
            } else {
                tell(
                    server,
                    event.player,
                    format!("Filter: {raw}  (crouch-use with offhand item to test)"),
                );
            }
        }
        Some(InteractionResult::Success)
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let raw = read_filter_string(event.stack);
        if raw.is_empty() {
            let line = host
                .translate("item.ftbfiltersystem.smart_filter.tooltip.1")
                .unwrap_or_else(|| "Configure via /ftbfiltersystem set_filter <expr>".to_owned());
            let _ = event.lines.push((Text::literal(line), 0xFFAAAAAA));
        } else {
            let _ = event
                .lines
                .push((Text::literal(format!("Filter: {raw}")), 0xFF55FFFF));
        }
        let hint = host
            .translate("item.ftbfiltersystem.smart_filter.tooltip.2")
            .unwrap_or_else(|| "Crouch + right-click with offhand item to test".to_owned());
        let _ = event.lines.push((Text::literal(hint), 0xFF888888));
    }
}
