//! Thin helpers bridging `rules` and Horizon host/item-component APIs.

use crate::rules::{
    self, Config, COMP_CUSTOM_TOME_NAME, COMP_DEFINED_MOD, COMP_IS_MORPHED, COMP_OG_DISPLAY_NAME,
    COMP_TOOL_CONTENT, MINECRAFT, TOME_ID,
};
use mod_api::*;

/// Returns the namespaced id string for `item`.
pub fn item_name(host: &dyn Host, item: ItemKey) -> String {
    item.id(host)
}

/// Looks up the `ItemKey` for a namespaced item id.
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    let parsed = Identifier::parse(id).ok()?;
    host.item_key(&parsed)
}

pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    item_name(host, stack.item())
}

pub fn block_name(host: &dyn Host, block: Option<BlockKey>) -> String {
    let Some(b) = block else {
        return String::new();
    };
    b.id(host)
}

/// Raw NBT wrapper component for reading/writing our namespaced data components.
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

pub fn read_bool(stack: &ItemStack, id: &'static str) -> bool {
    match stack.get(&Nbt(id)) {
        Some(Tag::Byte(b)) => b != 0,
        Some(Tag::Int(i)) => i != 0,
        _ => false,
    }
}

pub fn write_bool(stack: &mut ItemStack, id: &'static str, value: bool) {
    let _ = stack.set(&Nbt(id), Tag::Byte(i8::from(value)));
}

pub fn read_string(stack: &ItemStack, id: &'static str) -> Option<String> {
    match stack.get(&Nbt(id)) {
        Some(Tag::String(s)) => {
            let out = s.to_string_lossy();
            if out.is_empty() { None } else { Some(out) }
        }
        _ => None,
    }
}

pub fn write_string(stack: &mut ItemStack, id: &'static str, value: impl Into<String>) {
    let s: String = value.into();
    let _ = stack.set(&Nbt(id), Tag::String(s.as_str().into()));
}

pub fn remove_comp(stack: &mut ItemStack, id: &'static str) {
    stack.remove(&Nbt(id));
}

pub fn read_custom_name(stack: &ItemStack) -> Option<String> {
    match stack.get(&Nbt("minecraft:custom_name")) {
        Some(Tag::String(s)) => Some(s.to_string_lossy()),
        Some(Tag::Compound(c)) => c
            .get(&"text".into())
            .and_then(|t| match t {
                Tag::String(s) => Some(s.to_string_lossy()),
                _ => None,
            }),
        _ => None,
    }
}

pub fn write_custom_name(stack: &mut ItemStack, name: impl Into<String>) {
    let s: String = name.into();
    let _ = stack.set(&Nbt("minecraft:custom_name"), Tag::String(s.as_str().into()));
}

/// Reads the stored book stacks from `akashictome:tool_content`.
pub fn read_tool_content(host: &dyn Host, stack: &ItemStack) -> Vec<ItemStack> {
    let Some(Tag::Compound(c)) = stack.get(&Nbt(COMP_TOOL_CONTENT)) else {
        return Vec::new();
    };
    let Some(Tag::List(items)) = c.get(&"items".into()) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|tag| match tag {
            Tag::Compound(entry) => ItemStack::from_nbt(host, entry),
            _ => None,
        })
        .collect()
}

/// Writes stored book stacks to `akashictome:tool_content`.
pub fn write_tool_content(host: &dyn Host, stack: &mut ItemStack, items: &[ItemStack]) {
    let mut list = Vec::with_capacity(items.len());
    for item in items {
        if let Some(nbt) = item.to_nbt(host) {
            list.push(Tag::Compound(nbt));
        }
    }
    let mut c = Compound::new();
    c.insert("items".into(), Tag::List(list));
    let _ = stack.set(&Nbt(COMP_TOOL_CONTENT), Tag::Compound(c));
}

/// True if `stack` is the unmorphed `akashictome:tome`.
pub fn is_base_tome(host: &dyn Host, stack: &ItemStack) -> bool {
    item_id(host, stack) == TOME_ID
}

/// True if `stack` carries `akashictome:is_morphed = true`.
pub fn is_morphed_flag(stack: &ItemStack) -> bool {
    read_bool(stack, COMP_IS_MORPHED)
}

/// True if `stack` is either the base Akashic Tome or a morphed Akashic Tome.
pub fn is_akashic_tome(host: &dyn Host, stack: &ItemStack) -> bool {
    is_base_tome(host, stack) || is_morphed_flag(stack)
}

/// True if `stack` is specifically a morphed book (not the base tome).
pub fn is_morphed_tome(host: &dyn Host, stack: &ItemStack) -> bool {
    is_akashic_tome(host, stack) && !is_base_tome(host, stack)
}

/// Returns the best available display name for `stack`.
pub fn stack_display_name(host: &dyn Host, stack: &ItemStack) -> String {
    if let Some(og) = read_string(stack, COMP_OG_DISPLAY_NAME) {
        return og;
    }
    if let Some(name) = stack.display_name_plain(host) {
        if !name.is_empty() {
            return name;
        }
    }
    if let Some(custom) = read_custom_name(stack) {
        if !custom.is_empty() {
            return custom;
        }
    }
    let id = item_id(host, stack);
    rules::format_mod_display_name(rules::path_of(&id))
}

/// Resolves the active mod id of `stack` (alias-aware).
pub fn mod_from_stack(host: &dyn Host, cfg: &Config, stack: &ItemStack) -> String {
    let id = item_id(host, stack);
    rules::mod_from_item_id(cfg, &id)
}

/// Resolves the effective mod key of `stack`: `defined_mod` if set, else `mod_from_stack`.
pub fn effective_mod(host: &dyn Host, cfg: &Config, stack: &ItemStack) -> String {
    if let Some(dm) = read_string(stack, COMP_DEFINED_MOD) {
        return dm;
    }
    mod_from_stack(host, cfg, stack)
}

/// Finds the stored book index matching `target_mod`: exact `defined_mod` match first,
/// then fallback to alias-resolved item namespace.
pub fn find_book_index_for_mod(
    host: &dyn Host,
    cfg: &Config,
    stored: &[ItemStack],
    target_mod: &str,
) -> Option<usize> {
    stored
        .iter()
        .position(|s| read_string(s, COMP_DEFINED_MOD).as_deref() == Some(target_mod))
        .or_else(|| {
            stored
                .iter()
                .position(|s| mod_from_stack(host, cfg, s) == target_mod)
        })
}

/// Strips Akashic Tome tracking components from `stack`, yielding a clean extracted book.
pub fn strip_tome_components(stack: &mut ItemStack) {
    remove_comp(stack, COMP_TOOL_CONTENT);
    remove_comp(stack, COMP_IS_MORPHED);
    remove_comp(stack, "minecraft:custom_name");
    remove_comp(stack, COMP_OG_DISPLAY_NAME);
    remove_comp(stack, COMP_DEFINED_MOD);
    remove_comp(stack, COMP_CUSTOM_TOME_NAME);
}

/// Attaches `book` into `tome` (mirroring `AttachementRecipe.assemble`).
/// Returns `None` if `tome` is not a base tome or `book` is not a valid target.
pub fn attach_book(
    host: &dyn Host,
    cfg: &Config,
    tome: &ItemStack,
    book: &ItemStack,
) -> Option<ItemStack> {
    if !is_base_tome(host, tome) {
        return None;
    }
    let book_id = item_id(host, book);
    if !rules::is_target(cfg, &book_id, book.damage(), is_base_tome(host, book), is_morphed_flag(book)) {
        return None;
    }
    let mut stored = read_tool_content(host, tome);
    let existing_mods: Vec<String> = stored
        .iter()
        .filter_map(|s| read_string(s, COMP_DEFINED_MOD).or_else(|| Some(mod_from_stack(host, cfg, s))))
        .collect();
    let base_mod = rules::mod_from_item_id(cfg, &book_id);
    let defined_mod = rules::unique_defined_mod(&existing_mods, &base_mod);

    let mut attached = book.clone();
    let _ = attached.set_count(1);
    write_string(&mut attached, COMP_DEFINED_MOD, defined_mod);
    stored.push(attached);

    let mut out = tome.clone();
    let _ = out.set_count(1);
    write_tool_content(host, &mut out, &stored);
    if out.get(&Nbt(COMP_IS_MORPHED)).is_none() {
        write_bool(&mut out, COMP_IS_MORPHED, false);
    }
    Some(out)
}

/// Morphs `stack` into `target_mod` (or unmorphs to `akashictome:tome` when `target_mod == "minecraft"`).
/// When `remove_old` is `true`, the currently active book is NOT put back into `tool_content`.
pub fn make_morphed_stack(
    host: &dyn Host,
    cfg: &Config,
    stack: &ItemStack,
    target_mod: &str,
    remove_old: bool,
) -> Option<ItemStack> {
    let mut current = stack.clone();
    let current_mod = effective_mod(host, cfg, &current);
    let mut stored = read_tool_content(host, &current);
    remove_comp(&mut current, COMP_TOOL_CONTENT);

    // Remember custom tome name before replacing the stack.
    let saved_custom_name = read_string(&current, COMP_CUSTOM_TOME_NAME).or_else(|| {
        if is_base_tome(host, &current) {
            read_custom_name(&current)
        } else {
            None
        }
    });

    if !remove_old && !rules::is_tome_sentinel_mod(&current_mod) {
        let mut to_store = current.clone();
        let _ = to_store.set_count(1);
        stored.push(to_store);
    }

    let mut next = if target_mod == MINECRAFT {
        let tome_key = item_key(host, TOME_ID)?;
        let mut base = ItemStack::new(tome_key, 1)?;
        // Restore custom_name without persisting COMP_CUSTOM_TOME_NAME on the base tome,
        // matching upstream MorphingHandler so later anvil renames take effect.
        if let Some(ref custom) = saved_custom_name {
            write_custom_name(&mut base, custom.clone());
        }
        base
    } else if let Some(idx) = find_book_index_for_mod(host, cfg, &stored, target_mod) {
        stored.remove(idx)
    } else {
        let tome_key = item_key(host, TOME_ID)?;
        let mut base = ItemStack::new(tome_key, 1)?;
        if let Some(ref custom) = saved_custom_name {
            write_custom_name(&mut base, custom.clone());
        }
        base
    };

    let morphed = !is_base_tome(host, &next);
    write_tool_content(host, &mut next, &stored);
    write_bool(&mut next, COMP_IS_MORPHED, morphed);

    if morphed {
        if let Some(ref custom) = saved_custom_name {
            write_string(&mut next, COMP_CUSTOM_TOME_NAME, custom.clone());
        }
        let og_name = stack_display_name(host, &next);
        write_string(&mut next, COMP_OG_DISPLAY_NAME, og_name.clone());
        let formatted = rules::format_morphed_name(saved_custom_name.as_deref(), &og_name);
        write_custom_name(&mut next, formatted);
    }

    let _ = next.set_count(1);
    Some(next)
}

/// Returns the morphed stack for `target_mod`, or `None` if `stack` is not a tome or is already
/// showing `target_mod`.
pub fn get_shift_stack_for_mod(
    host: &dyn Host,
    cfg: &Config,
    stack: &ItemStack,
    target_mod: &str,
) -> Option<ItemStack> {
    if !is_akashic_tome(host, stack) {
        return None;
    }
    if stack.get(&Nbt(COMP_TOOL_CONTENT)).is_none() {
        return None;
    }
    let current_mod = effective_mod(host, cfg, stack);
    if current_mod == target_mod {
        return None;
    }
    // Only morph into a non-minecraft target if the tome actually holds a book for that mod.
    if target_mod != MINECRAFT {
        let stored = read_tool_content(host, stack);
        if find_book_index_for_mod(host, cfg, &stored, target_mod).is_none() {
            return None;
        }
    }
    make_morphed_stack(host, cfg, stack, target_mod, false)
}

/// Extracts the currently morphed book cleanly and returns `(clean_book, unmorphed_tome)`.
pub fn extract_morphed(
    host: &dyn Host,
    cfg: &Config,
    morphed: &ItemStack,
) -> Option<(ItemStack, ItemStack)> {
    if !is_morphed_tome(host, morphed) {
        return None;
    }
    let remaining_tome = make_morphed_stack(host, cfg, morphed, MINECRAFT, true)?;
    let mut clean_book = morphed.clone();
    strip_tome_components(&mut clean_book);
    let _ = clean_book.set_count(1);
    Some((clean_book, remaining_tome))
}

/// Morphs the tome held by `player` (main hand first, then off hand) to `target_mod`.
pub fn morph_player_hand(
    host: &mut dyn ServerHost,
    cfg: &Config,
    player_uuid: u128,
    target_mod: &str,
) -> bool {
    let Some(entity) = host.player(player_uuid).map(PlayerRef::entity) else {
        return false;
    };
    let Some(living) = host.living(entity) else {
        return false;
    };
    for hand in [Hand::Main, Hand::Off] {
        let Some(held) = living.hand_item(&*host, hand) else {
            continue;
        };
        if !is_akashic_tome(&*host, &held) {
            continue;
        }
        if let Some(morphed) = get_shift_stack_for_mod(&*host, cfg, &held, target_mod) {
            return living.set_hand_item(host, hand, Some(morphed)).unwrap_or(false);
        }
        return false;
    }
    false
}

/// Unmorphs a morphed tome in `player`'s main hand (or off hand if not in main).
pub fn unmorph_player_hand(host: &mut dyn ServerHost, cfg: &Config, player_uuid: u128) -> bool {
    let Some(entity) = host.player(player_uuid).map(PlayerRef::entity) else {
        return false;
    };
    let Some(living) = host.living(entity) else {
        return false;
    };
    for hand in [Hand::Main, Hand::Off] {
        let Some(held) = living.hand_item(&*host, hand) else {
            continue;
        };
        if !is_morphed_tome(&*host, &held) {
            continue;
        }
        if let Some(base) = get_shift_stack_for_mod(&*host, cfg, &held, MINECRAFT) {
            return living.set_hand_item(host, hand, Some(base)).unwrap_or(false);
        }
        return false;
    }
    false
}

/// Gives `stack` to `player`, returning any leftover items that did not fit.
pub fn give(host: &mut dyn ServerHost, player: u128, stack: ItemStack) -> Option<ItemStack> {
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return Some(stack);
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return Some(stack);
    };
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let went = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    resource.to_stack(count - went.min(count))
}

/// Sends a plain chat message to `player`.
#[allow(dead_code)]
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Collects `(resolved_mod_id, display_name)` entries for tooltips from `stack`'s stored books.
pub fn tooltip_entries(host: &dyn Host, cfg: &Config, stack: &ItemStack) -> Vec<(String, String)> {
    read_tool_content(host, stack)
        .into_iter()
        .map(|book| {
            let m = mod_from_stack(host, cfg, &book);
            let name = stack_display_name(host, &book);
            (m, name)
        })
        .collect()
}
