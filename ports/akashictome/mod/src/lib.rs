//! Horizon port of Akashic Tome (`akashictome`).
//!
//! Clean-room Rust rewrite matching `AkashicTome-1.8-30.jar`:
//! - Pure rules live in `rules.rs` (zero Horizon types; unit-tested in `tests/logic`).
//! - Horizon host/item-component glue lives in `game.rs`.
//! - Clean-room client book picker screen & crosshair hint live in `picker.rs`.
//! - `Hooks`, `CraftingRecipeKindV2`, payloads, and commands live here.

pub mod rules;
mod game;
mod picker;

use mod_api::*;
use rules::{
    Config, CHANNEL_MORPH, CHANNEL_UNMORPH, COMP_CUSTOM_TOME_NAME, COMP_DEFINED_MOD,
    COMP_IS_MORPHED, COMP_OG_DISPLAY_NAME, COMP_TOOL_CONTENT, MOD_ID, RECIPE_ATTACHMENT, TOME_ID,
};
use std::sync::Arc;

/// Shared runtime state across hooks and payload handlers.
#[derive(Default)]
pub struct State {
    pub config: Config,
    picker: picker::Picker,
}

#[derive(Default)]
pub struct Akashictome {
    s: Arc<State>,
}

fn morph_channel() -> PayloadId {
    PayloadId(CHANNEL_MORPH.into())
}

fn unmorph_channel() -> PayloadId {
    PayloadId(CHANNEL_UNMORPH.into())
}

/// Decoded data for `akashictome:attachment` (parameterless special crafting recipe).
#[derive(Clone, Debug, Default, PartialEq, Eq, mod_api::Wire)]
pub struct AttachmentRecipeData;

/// Custom crafting serializer for attaching books to an Akashic Tome.
///
/// Mirrors `vazkii.akashictome.AttachementRecipe`.
pub struct AttachmentKind {
    tome_key: ItemKey,
    config: Config,
}

impl AttachmentKind {
    pub fn new(r: &mut dyn Registrar, config: Config) -> Self {
        Self {
            tome_key: r.item_key(TOME_ID),
            config,
        }
    }

    fn resolve_item_id(context: &dyn LoopContext, item: ItemKey) -> Option<String> {
        let names = context.registry("minecraft:item")?;
        let slot = mod_api::__private::parts_installation::item_key_slot(item) as usize;
        names.get(slot).cloned()
    }

    fn find_pair(
        &self,
        context: &dyn LoopContext,
        grid: &CraftingGrid,
    ) -> Option<(ItemStack, ItemStack, String)> {
        if !rules::can_craft_in_dimensions(grid.width as usize, grid.height as usize) {
            return None;
        }
        let mut tome: Option<ItemStack> = None;
        let mut target: Option<(ItemStack, String)> = None;

        for stack in grid.cells.iter().flatten() {
            if stack.item() == self.tome_key && !game::is_morphed_flag(stack) {
                if tome.is_some() {
                    return None;
                }
                tome = Some(stack.clone());
            } else {
                let id = Self::resolve_item_id(context, stack.item())?;
                if !rules::is_target(
                    &self.config,
                    &id,
                    stack.damage(),
                    stack.item() == self.tome_key,
                    game::is_morphed_flag(stack),
                ) {
                    return None;
                }
                if target.is_some() {
                    return None;
                }
                target = Some((stack.clone(), id));
            }
        }
        let tome = tome?;
        let (book, book_id) = target?;
        Some((tome, book, book_id))
    }
}

impl CraftingRecipeKindV2 for AttachmentKind {
    type Value = AttachmentRecipeData;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, _json: &str) -> Result<Self::Value, String> {
        Ok(AttachmentRecipeData)
    }

    fn write(&self, _value: &Self::Value) -> Result<String, String> {
        Ok("{}".to_string())
    }

    fn matches(&self, context: &dyn LoopContext, _value: &Self::Value, grid: CraftingGrid) -> bool {
        self.find_pair(context, &grid).is_some()
    }

    fn assemble(
        &self,
        context: &dyn LoopContext,
        _value: &Self::Value,
        grid: CraftingGrid,
    ) -> Option<ItemStack> {
        let (tome, book, book_id) = self.find_pair(context, &grid)?;
        let mut stored = match tome.get(&game::Nbt(COMP_TOOL_CONTENT)) {
            Some(Tag::Compound(c)) => match c.get(&"items".into()) {
                Some(Tag::List(list)) => list.clone(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        let existing_mods: Vec<String> = stored
            .iter()
            .filter_map(|tag| match tag {
                Tag::Compound(c) => {
                    let comps = c.get(&"components".into()).and_then(|t| match t {
                        Tag::Compound(cc) => Some(cc),
                        _ => None,
                    });
                    if let Some(dm) = comps
                        .and_then(|cc| cc.get(&COMP_DEFINED_MOD.into()))
                        .and_then(|t| match t {
                            Tag::String(s) => Some(s.to_string_lossy()),
                            _ => None,
                        })
                    {
                        return Some(dm);
                    }
                    c.get(&"id".into()).and_then(|t| match t {
                        Tag::String(s) => Some(rules::mod_from_item_id(&self.config, &s.to_string_lossy())),
                        _ => None,
                    })
                }
                _ => None,
            })
            .collect();

        let base_mod = rules::mod_from_item_id(&self.config, &book_id);
        let defined_mod = rules::unique_defined_mod(&existing_mods, &base_mod);

        let mut attached = book;
        let _ = attached.set_count(1);
        game::write_string(&mut attached, COMP_DEFINED_MOD, defined_mod);

        // Encode the attached book into NBT using its known id and component patch.
        let mut entry = Compound::new();
        entry.insert("id".into(), Tag::String(book_id.as_str().into()));
        entry.insert("count".into(), Tag::Int(1));
        if let Some(comps) = attached.components() {
            entry.insert("components".into(), Tag::Compound(comps.as_nbt().clone()));
        }
        stored.push(Tag::Compound(entry));

        let mut out = tome;
        let _ = out.set_count(1);
        let mut container = Compound::new();
        container.insert("items".into(), Tag::List(stored));
        let _ = out.set(&game::Nbt(COMP_TOOL_CONTENT), Tag::Compound(container));
        if out.get(&game::Nbt(COMP_IS_MORPHED)).is_none() {
            game::write_bool(&mut out, COMP_IS_MORPHED, false);
        }
        Some(out)
    }
}

/// Client -> Server payload: morph the held Akashic Tome to `mod_id`.
struct MorphRequest(Arc<State>);

impl IPayloadHandler for MorphRequest {
    fn handle(
        &self,
        bytes: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let failed = |e| PayloadHandleError::Failed(format!("{e:?}"));
        let player = context.player().map_err(failed)?.uuid();
        let host = context.server_host().map_err(failed)?;
        if let Some(target_mod) = rules::decode_morph_payload(&bytes.0) {
            game::morph_player_hand(host, &self.0.config, player, &target_mod);
        }
        Ok(())
    }
}

/// Client -> Server payload: unmorph the held morphed Akashic Tome back to base form.
struct UnmorphRequest(Arc<State>);

impl IPayloadHandler for UnmorphRequest {
    fn handle(
        &self,
        _bytes: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let failed = |e| PayloadHandleError::Failed(format!("{e:?}"));
        let player = context.player().map_err(failed)?.uuid();
        let host = context.server_host().map_err(failed)?;
        game::unmorph_player_hand(host, &self.0.config, player);
        Ok(())
    }
}

/// Data component IDs registered by this mod.
const COMPONENT_IDS: [&str; 5] = [
    COMP_TOOL_CONTENT,
    COMP_IS_MORPHED,
    COMP_OG_DISPLAY_NAME,
    COMP_DEFINED_MOD,
    COMP_CUSTOM_TOME_NAME,
];

/// Server commands exposed by this port.
const COMMANDS: [&str; 6] = [
    "akashictome info",
    "akashictome list",
    "akashictome morph <mod_id:word>",
    "akashictome unmorph",
    "akashictome extract",
    "akashictome attach <item:word>",
];

fn run_command(
    s: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Option<String>> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&MOD_ID) {
        return None;
    }
    let CommandSource::Player { player, .. } = source else {
        return Some(Some("Akashic Tome commands require a player.".to_string()));
    };
    let uuid = player.uuid();
    let entity = player.entity();

    let msg = match words.as_slice() {
        ["akashictome", "info"] => {
            let living = host.living(entity)?;
            match living.hand_item(&*host, Hand::Main) {
                Some(held) if game::is_akashic_tome(&*host, &held) => {
                    let stored = game::read_tool_content(&*host, &held);
                    let active = if game::is_morphed_tome(&*host, &held) {
                        format!(
                            "morphed ({} / {})",
                            game::item_id(&*host, &held),
                            game::effective_mod(&*host, &s.config, &held)
                        )
                    } else {
                        "base tome".to_string()
                    };
                    format!("Akashic Tome: {active}, {} stored book(s).", stored.len())
                }
                _ => "Hold an Akashic Tome in your main hand.".to_string(),
            }
        }
        ["akashictome", "list"] => {
            let living = host.living(entity)?;
            match living.hand_item(&*host, Hand::Main) {
                Some(held) if game::is_akashic_tome(&*host, &held) => {
                    let stored = game::read_tool_content(&*host, &held);
                    if stored.is_empty() {
                        "Akashic Tome contains no stored books.".to_string()
                    } else {
                        let summary: Vec<String> = stored
                            .iter()
                            .map(|b| {
                                format!(
                                    "{} [{}]",
                                    game::stack_display_name(&*host, b),
                                    game::effective_mod(&*host, &s.config, b)
                                )
                            })
                            .collect();
                        format!("Stored books ({}): {}", summary.len(), summary.join(", "))
                    }
                }
                _ => "Hold an Akashic Tome in your main hand.".to_string(),
            }
        }
        ["akashictome", "morph"] => {
            let Some(CommandArgumentValue::String(target_mod)) = command.argument("mod_id") else {
                return Some(Some("Usage: /akashictome morph <mod_id>".to_string()));
            };
            if game::morph_player_hand(host, &s.config, uuid, target_mod) {
                format!("Morphed Akashic Tome to {target_mod}.")
            } else {
                format!("No stored book matching '{target_mod}' found.")
            }
        }
        ["akashictome", "unmorph"] => {
            if game::unmorph_player_hand(host, &s.config, uuid) {
                "Unmorphed Akashic Tome.".to_string()
            } else {
                "Hold a morphed Akashic Tome to unmorph.".to_string()
            }
        }
        ["akashictome", "extract"] => {
            let living = host.living(entity)?;
            let Some(held) = living.hand_item(&*host, Hand::Main) else {
                return Some(Some("Hold a morphed Akashic Tome to extract.".to_string()));
            };
            let Some((clean_book, remaining_tome)) = game::extract_morphed(&*host, &s.config, &held)
            else {
                return Some(Some("Hold a morphed Akashic Tome to extract.".to_string()));
            };
            let extracted_id = game::item_id(&*host, &clean_book);
            let _ = living.set_hand_item(host, Hand::Main, Some(remaining_tome));
            let _ = game::give(host, uuid, clean_book);
            format!("Extracted {extracted_id} from Akashic Tome.")
        }
        ["akashictome", "attach"] => {
            let Some(CommandArgumentValue::String(target_id)) = command.argument("item") else {
                return Some(Some("Usage: /akashictome attach <item_id>".to_string()));
            };
            if !rules::is_target(&s.config, target_id, 0, false, false) {
                return Some(Some(format!("'{target_id}' is not a valid Akashic Tome target.")));
            }
            let Some(book_key) = game::item_key(&*host, target_id) else {
                return Some(Some(format!("Unknown item '{target_id}'.")));
            };
            let Some(book_stack) = ItemStack::new(book_key, 1) else {
                return Some(Some(format!("Could not construct '{target_id}'.")));
            };
            let living = host.living(entity)?;
            let Some(held) = living.hand_item(&*host, Hand::Main) else {
                return Some(Some("Hold an unmorphed Akashic Tome in your main hand.".to_string()));
            };
            let Some(updated) = game::attach_book(&*host, &s.config, &held, &book_stack) else {
                return Some(Some("Hold an unmorphed Akashic Tome in your main hand.".to_string()));
            };
            let _ = living.set_hand_item(host, Hand::Main, Some(updated));
            format!("Attached {target_id} to Akashic Tome.")
        }
        _ => return None,
    };
    Some(Some(msg))
}

#[mod_api::horizon_mod]
impl Hooks for Akashictome {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let attachment = AttachmentKind::new(r, self.s.config.clone());
        r.register_crafting_recipe_serializer_v2(RECIPE_ATTACHMENT, attachment);

        r.payload_handlers().registrar("1").play_to_server(
            morph_channel(),
            Arc::new(MorphRequest(self.s.clone())),
        );
        r.payload_handlers().registrar("1").play_to_server(
            unmorph_channel(),
            Arc::new(UnmorphRequest(self.s.clone())),
        );
    }

    fn component_types(&self, _ctx: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.extend(COMPONENT_IDS.iter().map(|s| (*s).to_string()));
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match run_command(&self.s, host, event.source, event.command) {
            None => Flow::Continue,
            Some(Some(line)) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
            Some(None) => Flow::Cancel,
        }
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let click = event.click;
        let Some(stack) = click.stack else {
            return Flow::Continue;
        };

        // Both base tome and morphed books shift-right-click morph to the target block's mod.
        match host {
            HostSide::Server(host) => {
                if !game::is_akashic_tome(&*host, stack) {
                    return Flow::Continue;
                }
                let Some(player) = host.player(click.player) else {
                    return Flow::Continue;
                };
                if !player.entity().is_shift_key_down(&*host).unwrap_or(false) {
                    return Flow::Continue;
                }
                let level = host
                    .level(click.dimension.key().id())
                    .or_else(|| host.level(host.dimension()));
                let block_id = game::block_name(&*host, level.and_then(|l| l.block(&*host, click.pos)));
                if block_id.is_empty() {
                    return Flow::Continue;
                }
                let target_mod = rules::mod_from_item_id(&self.s.config, &block_id);
                if let Some(morphed) =
                    game::get_shift_stack_for_mod(&*host, &self.s.config, stack, &target_mod)
                {
                    if let Some(living) = host.living(player.entity()) {
                        let _ = living.set_hand_item(host, click.hand, Some(morphed));
                        *event.use_item = TriState::False;
                        return Flow::Cancel;
                    }
                }
                Flow::Continue
            }
            HostSide::Client(host) => {
                if !game::is_akashic_tome(host, stack) {
                    return Flow::Continue;
                }
                let Some(player) = host.local_player() else {
                    return Flow::Continue;
                };
                if !player.entity().is_shift_key_down(&*host).unwrap_or(false) {
                    return Flow::Continue;
                }
                let level = host
                    .level(click.dimension.key().id())
                    .or_else(|| host.level(host.dimension()));
                let block_id = game::block_name(host, level.and_then(|l| l.block(host, click.pos)));
                let target_mod = rules::mod_from_item_id(&self.s.config, &block_id);
                if game::get_shift_stack_for_mod(host, &self.s.config, stack, &target_mod).is_some()
                {
                    *event.use_item = TriState::False;
                    return Flow::Cancel;
                }
                Flow::Continue
            }
        }
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        match host {
            HostSide::Client(host) => {
                if game::is_base_tome(host, event.click.stack)
                    && self.s.picker.open(host, &self.s.config, event.click.stack)
                {
                    host.mod_screen_open(MOD_ID);
                    return Flow::Cancel;
                }
                Flow::Continue
            }
            HostSide::Server(_) => Flow::Continue,
        }
    }

    fn left_click_empty(&self, host: &mut dyn ClientHost, _event: &mut LeftClickEmptyEvent) {
        let Some(player) = host.local_player() else {
            return;
        };
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        if let Some(held) = living.hand_item(&*host, Hand::Main) {
            if game::is_morphed_tome(&*host, &held) {
                let _ = host.send_payload_to_server(&unmorph_channel(), PayloadBytes(Vec::new()));
            }
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if let Some(target_mod) = self.s.picker.take_pending_morph() {
            let bytes = rules::encode_morph_payload(&target_mod);
            let _ = host.send_payload_to_server(&morph_channel(), PayloadBytes(bytes));
        }
    }

    fn item_toss(&self, host: &mut dyn ServerHost, event: &mut ItemTossEvent) -> Flow {
        let Some(player) = host.player(event.player) else {
            return Flow::Continue;
        };
        if !player.entity().is_shift_key_down(&*host).unwrap_or(false) {
            return Flow::Continue;
        }
        let Some(stack) = event.item.stack(&*host) else {
            return Flow::Continue;
        };
        if !game::is_morphed_tome(&*host, &stack) {
            return Flow::Continue;
        }
        let Some((clean_book, remaining_tome)) = game::extract_morphed(&*host, &self.s.config, &stack)
        else {
            return Flow::Continue;
        };

        // Replace tossed stack with the clean extracted book.
        let _ = event.item.set_stack(host, clean_book);

        // Spawn the remaining unmorphed tome at the same location (fall back to inventory).
        let at = event
            .item
            .entity()
            .position(&*host)
            .or_else(|| player.entity().position(&*host))
            .unwrap_or([0.0, 0.0, 0.0]);
        let dim = host.dimension();
        let spawned = remaining_tome.to_nbt(&*host).and_then(|item_nbt| {
            let mut nbt = Compound::new();
            nbt.insert("Item".into(), Tag::Compound(item_nbt));
            nbt.insert("PickupDelay".into(), Tag::Short(10));
            host.summon(dim, "minecraft:item", at, nbt)
        });
        if spawned.is_none() {
            let _ = game::give(host, event.player, remaining_tome);
        }
        Flow::Continue
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        if !game::is_akashic_tome(host, event.stack) {
            return;
        }
        let entries = game::tooltip_entries(host, &self.s.config, event.stack);
        if entries.is_empty() {
            return;
        }
        let shift = host.modifiers().shift();
        for (text, argb) in rules::build_tooltip_lines(&entries, shift) {
            event.lines.push((Text::literal(text), argb));
        }
    }

    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
        if event.layer == "crosshair" {
            picker::draw_crosshair_hint(host, &self.s.config, &mut *event.draw);
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if self.s.picker.is_open() {
            self.s.picker.draw(host, &mut *event.draw, event.screen);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if self.s.picker.is_open() {
            return self.s.picker.press(event.screen, event.button);
        }
        Flow::Continue
    }

    fn screen_key_pressed_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if self.s.picker.is_open() {
            return self.s.picker.key(event.screen, event.key);
        }
        Flow::Continue
    }

    fn screen_closing(&self, _host: &dyn ClientHost, event: &mut ScreenClosingEvent<'_>) {
        self.s.picker.closed(event.screen);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::MINECRAFT;
    use mod_api::testing::{self, FakeHost};

    fn setup_host() -> FakeHost {
        let mut host = FakeHost::new();
        host.registries
            .resolve_items([
                Identifier::parse(TOME_ID).unwrap(),
                Identifier::parse("occultism:dictionary_of_spirits").unwrap(),
                Identifier::parse("botania:lexicon").unwrap(),
                Identifier::parse("botania:petal_book").unwrap(),
                Identifier::parse("minecraft:book").unwrap(),
                Identifier::parse("minecraft:diamond_sword").unwrap(),
            ])
            .expect("resolve test items");
        host
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Akashictome::default()))];
        testing::with_mods(entries.into(), || {
            let host = setup_host();
            assert!(rules::is_valid_id(MOD_ID));
            assert!(game::item_key(&host, TOME_ID).is_some());
        });
    }

    #[test]
    fn attach_morph_unmorph_roundtrip_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Akashictome::default()))];
        testing::with_mods(entries.into(), || {
            let host = setup_host();
            let cfg = Config::default();
            let tome_key = game::item_key(&host, TOME_ID).unwrap();
            let occ_key = game::item_key(&host, "occultism:dictionary_of_spirits").unwrap();
            let bot_key = game::item_key(&host, "botania:lexicon").unwrap();
            let sword_key = game::item_key(&host, "minecraft:diamond_sword").unwrap();

            let tome = ItemStack::new(tome_key, 1).unwrap();
            let occ = ItemStack::new(occ_key, 1).unwrap();
            let bot = ItemStack::new(bot_key, 1).unwrap();
            let sword = ItemStack::new(sword_key, 1).unwrap();

            // Vanilla sword cannot be attached.
            assert!(game::attach_book(&host, &cfg, &tome, &sword).is_none());

            // Attach two modded books.
            let tome = game::attach_book(&host, &cfg, &tome, &occ).unwrap();
            let tome = game::attach_book(&host, &cfg, &tome, &bot).unwrap();
            assert_eq!(game::read_tool_content(&host, &tome).len(), 2);

            // Morph to occultism.
            let morphed_occ = game::get_shift_stack_for_mod(&host, &cfg, &tome, "occultism").unwrap();
            assert!(game::is_morphed_tome(&host, &morphed_occ));
            assert_eq!(game::item_id(&host, &morphed_occ), "occultism:dictionary_of_spirits");
            assert_eq!(game::read_tool_content(&host, &morphed_occ).len(), 1);
            assert!(game::read_custom_name(&morphed_occ).unwrap().contains("Akashic Tome"));

            // Morph directly from occultism -> botania.
            let morphed_bot = game::get_shift_stack_for_mod(&host, &cfg, &morphed_occ, "botania").unwrap();
            assert_eq!(game::item_id(&host, &morphed_bot), "botania:lexicon");
            assert_eq!(game::read_tool_content(&host, &morphed_bot).len(), 1);

            // Unmorph back to base tome: both books preserved.
            let base = game::get_shift_stack_for_mod(&host, &cfg, &morphed_bot, MINECRAFT).unwrap();
            assert!(game::is_base_tome(&host, &base));
            assert!(!game::is_morphed_tome(&host, &base));
            assert_eq!(game::read_tool_content(&host, &base).len(), 2);
        });
    }

    #[test]
    fn extract_morphed_strips_components_and_preserves_remaining_tome() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Akashictome::default()))];
        testing::with_mods(entries.into(), || {
            let host = setup_host();
            let cfg = Config::default();
            let tome = ItemStack::new(game::item_key(&host, TOME_ID).unwrap(), 1).unwrap();
            let occ = ItemStack::new(game::item_key(&host, "occultism:dictionary_of_spirits").unwrap(), 1).unwrap();
            let bot = ItemStack::new(game::item_key(&host, "botania:lexicon").unwrap(), 1).unwrap();

            let tome = game::attach_book(&host, &cfg, &tome, &occ).unwrap();
            let tome = game::attach_book(&host, &cfg, &tome, &bot).unwrap();
            let morphed = game::get_shift_stack_for_mod(&host, &cfg, &tome, "occultism").unwrap();

            let (clean, remaining) = game::extract_morphed(&host, &cfg, &morphed).unwrap();
            assert_eq!(game::item_id(&host, &clean), "occultism:dictionary_of_spirits");
            assert!(!game::is_morphed_flag(&clean));
            assert!(clean.get(&game::Nbt(COMP_TOOL_CONTENT)).is_none());
            assert!(clean.get(&game::Nbt(COMP_DEFINED_MOD)).is_none());
            assert!(game::read_custom_name(&clean).is_none());

            assert!(game::is_base_tome(&host, &remaining));
            let left = game::read_tool_content(&host, &remaining);
            assert_eq!(left.len(), 1);
            assert_eq!(game::item_id(&host, &left[0]), "botania:lexicon");
        });
    }

    #[test]
    fn commands_and_components_register_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Akashictome::default()))];
        testing::with_mods(entries.into(), || {
            let _world = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut host = setup_host();
            let _ = host.join(1, 1);

            let mod_impl = Akashictome::default();
            let mut commands = Vec::new();
            let mut cmd_ev = RegisterCommandsEvent {
                commands: &mut commands,
            };
            mod_impl.register_commands(&mut host, &mut cmd_ev);
            assert_eq!(commands.len(), 6);

            assert_eq!(COMMANDS.len(), 6);
            assert_eq!(COMPONENT_IDS.len(), 5);

            // Non-akashictome command passes through; non-player source gets a clear message.
            let s = State::default();
            let dim = DimensionKey::OVERWORLD;
            let other = CommandInvocation::new(vec!["say".into()], vec![], dim, [0.0, 0.0, 0.0]);
            let console = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            assert!(run_command(&s, &mut host, &console, &other).is_none());
            let info = CommandInvocation::new(
                vec!["akashictome".into(), "info".into()],
                vec![],
                dim,
                [0.0, 0.0, 0.0],
            );
            assert_eq!(
                run_command(&s, &mut host, &console, &info).flatten().as_deref(),
                Some("Akashic Tome commands require a player.")
            );

            // Full give() + tooltip_entries() roundtrip via FakeHost ENTITY_ITEMS capability.
            let tome = ItemStack::new(game::item_key(&host, TOME_ID).unwrap(), 1).unwrap();
            let occ = ItemStack::new(
                game::item_key(&host, "occultism:dictionary_of_spirits").unwrap(),
                1,
            )
            .unwrap();
            let tome = game::attach_book(&host, &s.config, &tome, &occ).unwrap();
            let entries = game::tooltip_entries(&host, &s.config, &tome);
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].0, "occultism");
            assert!(game::is_base_tome(&host, &tome));
            assert!(!game::is_morphed_tome(&host, &tome));
            assert!(game::is_akashic_tome(&host, &tome));
            // Verify NBT roundtrip of attached book list inside FakeHost.
            let nbt = tome.to_nbt(&host).expect("tome serializes to NBT");
            let roundtripped = ItemStack::from_nbt(&host, &nbt).expect("tome restores from NBT");
            assert_eq!(game::read_tool_content(&host, &roundtripped).len(), 1);
        });
    }
}
