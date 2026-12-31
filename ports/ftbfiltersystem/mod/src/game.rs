//! Horizon 26.4.1 host bridge for FTB Filter System (`ftbfiltersystem`).
//!
//! Connects the pure-Rust rules in `rules.rs` to Horizon's `Host`,
//! `ServerHost`, `ClientHost`, `ItemPart`, and command dispatcher.

use crate::rules::{self, Filter, FilterCache, FilterError, ItemSnapshot, SnbtValue};
use mod_api::*;
use std::collections::{BTreeMap, BTreeSet};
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

/// Verify that every `item(...)` node in `filter` resolves in the host item registry
/// (matching upstream `ItemFilter.fromString`, which throws on unknown items).
pub fn validate_filter_items(host: &dyn Host, filter: &Filter) -> Result<(), String> {
    match filter {
        Filter::Root(children)
        | Filter::And(children)
        | Filter::Or(children)
        | Filter::OnlyOne(children) => {
            for child in children {
                validate_filter_items(host, child)?;
            }
            Ok(())
        }
        Filter::Not(Some(child)) => validate_filter_items(host, child),
        Filter::Expression { parsed, .. } => validate_filter_items(host, parsed),
        Filter::Item(id) => {
            let ident = Identifier::parse(id)
                .map_err(|_| format!("Invalid item ID: '{id}'"))?;
            if host.item_key(&ident).is_none() {
                return Err(format!("Unknown item: '{id}'"));
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Dispatch `/ftbfiltersystem ...` commands. Returns `Flow::Cancel` when handled.
pub fn run_command(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Flow {
    match eval_command(host, source, command) {
        None => Flow::Continue,
        Some(Ok(lines)) => {
            for line in lines {
                send_ok(host, line);
            }
            Flow::Cancel
        }
        Some(Err(err)) => {
            send_fail(host, err);
            Flow::Cancel
        }
    }
}

/// Evaluate `/ftbfiltersystem ...` commands and return structured feedback lines.
/// Returns `None` when the command belongs to another mod.
pub fn eval_command(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Result<Vec<String>, String>> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&rules::MOD_ID) {
        return None;
    }

    match words.as_slice() {
        ["ftbfiltersystem", "parse"] => {
            let Some(CommandArgumentValue::String(expr)) = command.argument("expr") else {
                return Some(Err("Usage: /ftbfiltersystem parse <expression>".into()));
            };
            match parse_cached(expr) {
                Ok(filter) => {
                    if let Err(err) = validate_filter_items(&*host, &filter) {
                        return Some(Err(format!("Parse failed: {err}")));
                    }
                    Some(Ok(rules::format_dump_lines(&filter)))
                }
                Err(e) => Some(Err(format!("Parse failed: {e}"))),
            }
        }

        ["ftbfiltersystem", "cache", "clear"] => {
            let cleared = clear_cache();
            Some(Ok(vec![format!(
                "Filter cache cleared ({cleared} entries removed)."
            )]))
        }

        ["ftbfiltersystem", "get_filter"] => Some(handle_get_filter(host, source, false)),

        ["ftbfiltersystem", "get_filter", "pretty"] => Some(handle_get_filter(host, source, true)),

        ["ftbfiltersystem", "set_filter"] => {
            let Some(CommandArgumentValue::String(expr)) = command.argument("expr") else {
                return Some(Err("Usage: /ftbfiltersystem set_filter <expression>".into()));
            };
            Some(handle_set_filter(host, source, expr))
        }

        ["ftbfiltersystem", "try_match"] => {
            let CommandSource::Player { player, .. } = source else {
                return Some(Err("This command must be run by a player.".into()));
            };
            Some(try_match_for_player(host, *player).map(|(_, msg)| vec![msg]))
        }

        ["ftbfiltersystem", "dump_components"] => Some(handle_dump_components(host, source, false)),

        ["ftbfiltersystem", "dump_components", "all"] => {
            Some(handle_dump_components(host, source, true))
        }

        _ => None,
    }
}

fn handle_get_filter(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    pretty: bool,
) -> Result<Vec<String>, String> {
    let CommandSource::Player { player, .. } = source else {
        return Err("This command must be run by a player.".into());
    };
    let living = host
        .living(player.entity())
        .ok_or("Player entity unavailable.")?;
    let main = living
        .hand_item(&*host, Hand::Main)
        .filter(|s| is_smart_filter(&*host, s))
        .ok_or("Hold a Smart Filter in your main hand.")?;
    let raw = read_filter_string(&main);
    if raw.is_empty() {
        return Err("This Smart Filter is not configured.".into());
    }
    if pretty {
        parse_cached(&raw)
            .map(|filter| rules::format_dump_lines(&filter))
            .map_err(|e| format!("Parse failed: {e}"))
    } else {
        Ok(vec![raw])
    }
}

fn handle_set_filter(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    expr: &str,
) -> Result<Vec<String>, String> {
    let CommandSource::Player { player, .. } = source else {
        return Err("This command must be run by a player.".into());
    };
    let filter = parse_cached(expr).map_err(|e| format!("Parse failed: {e}"))?;
    validate_filter_items(&*host, &filter).map_err(|err| format!("Parse failed: {err}"))?;
    let living = host
        .living(player.entity())
        .ok_or("Player entity unavailable.")?;
    let mut main = living
        .hand_item(&*host, Hand::Main)
        .filter(|s| is_smart_filter(&*host, s))
        .ok_or("Hold a Smart Filter in your main hand.")?;
    let normalized = rules::format_filter(&filter);
    write_filter_string(&mut main, &normalized)
        .map_err(|e| format!("Failed to save filter: {e:?}"))?;
    if !living
        .set_hand_item(host, Hand::Main, Some(main))
        .unwrap_or(false)
    {
        return Err("Failed to update main-hand item.".into());
    }
    Ok(vec![format!("Filter saved: {normalized}")])
}

fn handle_dump_components(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    all: bool,
) -> Result<Vec<String>, String> {
    let CommandSource::Player { player, .. } = source else {
        return Err("This command must be run by a player.".into());
    };
    let living = host
        .living(player.entity())
        .ok_or("Player entity unavailable.")?;
    let main = living
        .hand_item(&*host, Hand::Main)
        .ok_or("Hold an item in your main hand.")?;
    let label = item_display_label(&*host, &main);
    let mut seen = BTreeSet::new();
    let mut lines = Vec::new();
    if let Some(patch) = main.components() {
        for (k, v) in patch.as_nbt().iter() {
            let key = k.to_string_lossy();
            seen.insert(key.clone());
            lines.push(format!("{key}: {}", nbt_to_snbt(v)));
        }
    }
    if all {
        for known in [
            "minecraft:max_stack_size",
            "minecraft:max_damage",
            "minecraft:damage",
            "minecraft:damage_resistant",
            "minecraft:food",
            "minecraft:rarity",
            "minecraft:enchantments",
            "minecraft:stored_enchantments",
            "minecraft:enchantable",
            "minecraft:custom_data",
            "minecraft:custom_name",
            "minecraft:item_name",
            "minecraft:lore",
            "minecraft:attribute_modifiers",
            "minecraft:tool",
            "minecraft:equippable",
            "minecraft:unbreakable",
            "minecraft:repair_cost",
        ] {
            if !seen.contains(known) {
                if let Some(tag) = effective_component_tag(&*host, &main, known) {
                    seen.insert(known.to_owned());
                    lines.push(format!("{known}: {} (default)", nbt_to_snbt(&tag)));
                }
            }
        }
    }
    if lines.is_empty() {
        return Ok(vec![format!("No components found on {label}.")]);
    }
    let mut out = Vec::with_capacity(lines.len() + 2);
    out.push(format!("Components on {label} ({}):", lines.len()));
    if !all {
        out.push("Displaying only modified data components".into());
    }
    out.extend(lines);
    Ok(out)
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
        let HostSide::Server(server) = host else {
            return None;
        };
        let Some(player) = server.player(event.player) else {
            return None;
        };
        let crouching = player.entity().is_crouching(&*server).unwrap_or(false);
        if crouching {
            if event.hand != Hand::Main {
                return None;
            }
            match try_match_for_player(server, player) {
                Ok((_, msg)) => tell(server, event.player, msg),
                Err(err) => tell(server, event.player, err),
            }
        } else {
            let raw = read_filter_string(event.stack);
            let hand_note = if event.hand == Hand::Off {
                " Hold in main hand to edit with /ftbfiltersystem set_filter or crouch-use to test."
            } else {
                ""
            };
            if raw.is_empty() {
                tell(
                    server,
                    event.player,
                    format!(
                        "Smart Filter is unconfigured. Use /ftbfiltersystem set_filter <expr> (e.g. item(minecraft:stone)) or crouch-use with an offhand item to test.{hand_note}"
                    ),
                );
            } else {
                tell(
                    server,
                    event.player,
                    format!("Filter: {raw}  (crouch-use with offhand item to test){hand_note}"),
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
