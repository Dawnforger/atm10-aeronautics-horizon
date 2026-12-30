//! Horizon port of Ars Elemancy (`ars_elemancy`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//! Asset policy: `ARR_USE_JAR` — zero upstream textures/models/sounds/lang files are bundled;
//! client assets are layered passively from the player's local jar via `[[jar]]`.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    armor_elemental_modifiers, bangle_modifiers, classify_damage_type, focus_environmental_effects,
    focus_knockback_resistance, item_tooltip_lines, mitigate_elemental_damage, parse_command,
    total_armor_elemental_stats, BaseElement, CommandAction, Config, ElemancyItem, ElemancySchool,
    ElementalStats, EnvEffect, ItemKind, PlayerManaState, MOD_ID, TOTAL_ITEMS,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const COMMANDS: &[(&str, u8)] = &[
    ("ars_elemancy", 0),
    ("ars_elemancy info", 0),
    ("ars_elemancy schools", 0),
    ("ars_elemancy stats", 0),
    ("ars_elemancy mana", 0),
    ("ars_elemancy item <id:id>", 0),
    ("ars_elemancy give <school:word> <gear:word>", 2),
];

/// Shared mod state across hooks.
#[derive(Default)]
pub struct State {
    config: Config,
    /// ItemKey -> ElemancyItem populated during `Hooks::register`.
    items: Mutex<HashMap<ItemKey, ElemancyItem>>,
    /// Per-player mana state keyed by player UUID.
    mana: Mutex<HashMap<u128, PlayerManaState>>,
    /// Cached worn-armor elemental stats keyed by entity ID for O(1) lookup inside
    /// `living_incoming_damage` (whose host cannot query living equipment directly).
    entity_stats: Mutex<HashMap<u32, ElementalStats>>,
}

#[derive(Default)]
pub struct ArsElemancy {
    s: Arc<State>,
}

impl ArsElemancy {
    fn register_item_keys(&self, r: &mut dyn Registrar) {
        let mut map = game::lock(&self.s.items);
        map.clear();
        for def in rules::all_items() {
            let key = r.item_key(&def.full_id());
            map.insert(key, def);
        }
    }

    fn apply_item_modifiers(&self, stack: &ItemStack, modifiers: &mut ItemAttributeModifiers) {
        let def = {
            let map = game::lock(&self.s.items);
            game::lookup_item(&map, stack)
        };
        let Some(def) = def else { return };
        let path = def.path();
        let ident = |s: &str| Identifier::parse_namespaced(s).expect("valid identifier");
        match def.kind {
            ItemKind::Focus => {
                let kb = focus_knockback_resistance(def.school);
                if kb > 0.0 {
                    modifiers.add(
                        ident("minecraft:knockback_resistance"),
                        AttributeModifier::new(
                            ident(&format!("{MOD_ID}:{path}_focus_kb")),
                            kb,
                            AttributeOperation::AddValue,
                        ),
                        EquipmentSlotGroup::OffHand,
                    );
                }
            }
            ItemKind::Bangle => {
                // Default neutral biome temperature (0.8) for stateless attribute queries;
                // hot-biome Fire bonus (+0.035 speed) is documented in gaps / tooltips.
                let m = bangle_modifiers(def.school, 0.8);
                if m.movement_speed > 0.0 {
                    modifiers.add(
                        ident("minecraft:movement_speed"),
                        AttributeModifier::new(
                            ident(&format!("{MOD_ID}:{path}_bangle_speed")),
                            m.movement_speed,
                            AttributeOperation::AddValue,
                        ),
                        EquipmentSlotGroup::Hand,
                    );
                }
                if m.attack_knockback > 0.0 {
                    modifiers.add(
                        ident("minecraft:attack_knockback"),
                        AttributeModifier::new(
                            ident(&format!("{MOD_ID}:{path}_bangle_kb")),
                            m.attack_knockback,
                            AttributeOperation::AddValue,
                        ),
                        EquipmentSlotGroup::MainHand,
                    );
                }
                if m.knockback_resistance > 0.0 {
                    modifiers.add(
                        ident("minecraft:knockback_resistance"),
                        AttributeModifier::new(
                            ident(&format!("{MOD_ID}:{path}_bangle_kb_res")),
                            m.knockback_resistance,
                            AttributeOperation::AddValue,
                        ),
                        EquipmentSlotGroup::Hand,
                    );
                }
                if m.swim_speed > 0.0 {
                    modifiers.add(
                        ident("minecraft:water_movement_efficiency"),
                        AttributeModifier::new(
                            ident(&format!("{MOD_ID}:{path}_bangle_swim")),
                            m.swim_speed.min(1.0),
                            AttributeOperation::AddValue,
                        ),
                        EquipmentSlotGroup::Hand,
                    );
                }
            }
            ItemKind::Essence | ItemKind::Armor { .. } => {
                // Base armor, armor_toughness, and knockback_resistance are declared in
                // data/ars_elemancy/horizon/item/*.json components; elemental defense/power
                // modifiers are enforced dynamically in living_incoming_damage.
            }
        }
    }

    fn execute_command(
        &self,
        host: &mut dyn ServerHost,
        source: &CommandSource,
        command: &CommandInvocation,
    ) -> Option<String> {
        let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        if words.first() != Some(&"ars_elemancy") {
            return None;
        }
        let arg_word = |name: &str| -> Option<String> {
            match command.argument(name) {
                Some(CommandArgumentValue::String(s)) => Some(s.clone()),
                Some(CommandArgumentValue::Id(id)) => Some(id.to_string()),
                _ => None,
            }
        };
        let a1 = arg_word("id").or_else(|| arg_word("school"));
        let a2 = arg_word("gear");
        let action = parse_command(&words, a1.as_deref(), a2.as_deref());

        let player_opt = match source {
            CommandSource::Player { player, .. } => Some(*player),
            _ => None,
        };

        let reply = match action {
            CommandAction::Info => format!(
                "Ars Elemancy (Horizon port): {} items across {} schools (7 essences, 7 foci, 7 bangles, 84 armor pieces). Config: focus_discount={:.0}%, armor_mana=+{}, armor_regen=+{}/s.",
                TOTAL_ITEMS,
                ElemancySchool::ALL.len(),
                self.s.config.major_focus_discount * 100.0,
                self.s.config.armor_max_mana,
                self.s.config.armor_mana_regen,
            ),
            CommandAction::Schools => {
                let list: Vec<String> = ElemancySchool::ALL
                    .iter()
                    .map(|sc| {
                        let subs: Vec<&str> = sc.sub_schools().iter().map(|e| e.id()).collect();
                        format!("{} ({})", sc.id(), subs.join("+"))
                    })
                    .collect();
                format!("Schools: {}", list.join(", "))
            }
            CommandAction::Stats => {
                let Some(player) = player_opt else {
                    return Some("Command requires a player.".into());
                };
                let (worn_count, stats) = {
                    let map = game::lock(&self.s.items);
                    let living = match host.living(player.entity()) {
                        Some(l) => l,
                        None => return Some("Player living state unavailable.".into()),
                    };
                    let worn = game::read_worn_armor(&*host, living, &map);
                    (worn.len(), total_armor_elemental_stats(worn))
                };
                let mana = {
                    let mut mana_map = game::lock(&self.s.mana);
                    let entry = mana_map.entry(player.uuid()).or_default();
                    entry.refresh(worn_count, None, &self.s.config);
                    entry.clone()
                };
                game::format_stats(stats, &mana)
            }
            CommandAction::Mana => {
                let Some(player) = player_opt else {
                    return Some("Command requires a player.".into());
                };
                let mana = {
                    let mana_map = game::lock(&self.s.mana);
                    mana_map.get(&player.uuid()).cloned().unwrap_or_default()
                };
                format!(
                    "Mana: {:.1} / {:.1} (regen +{:.1}/s)",
                    mana.current, mana.max, mana.regen_per_second
                )
            }
            CommandAction::InspectItem(id) => {
                let Some(def) = ElemancyItem::from_id(&id) else {
                    return Some(format!("Unknown Ars Elemancy item '{id}'."));
                };
                let lines = item_tooltip_lines(def, &self.s.config);
                let joined: Vec<String> = lines.into_iter().map(|l| l.text).collect();
                format!("{}: {}", def.full_id(), joined.join(" | "))
            }
            CommandAction::GiveSingle { school, kind } => {
                let Some(player) = player_opt else {
                    return Some("Command requires a player.".into());
                };
                let item_id = format!("{MOD_ID}:{}_{kind}", school.id());
                if game::give_item(host, player, &item_id, 1) {
                    format!("Gave {item_id}")
                } else {
                    format!("Failed to give {item_id} (item missing?)")
                }
            }
            CommandAction::GiveSet { school, tier } => {
                let Some(player) = player_opt else {
                    return Some("Command requires a player.".into());
                };
                let mut given = 0usize;
                for slot in rules::ArmorSlot::ALL {
                    let item_id = format!("{MOD_ID}:{}_{}", school.id(), slot.item_suffix(tier));
                    if game::give_item(host, player, &item_id, 1) {
                        given += 1;
                    }
                }
                format!(
                    "Gave {given}/4 pieces of {} {} armor.",
                    school.display_name(),
                    tier.id()
                )
            }
            CommandAction::Invalid(msg) => msg,
        };
        Some(reply)
    }

    fn tick_player_server(&self, host: &mut dyn ServerHost, player: PlayerRef) {
        let Some(living) = host.living(player.entity()) else {
            return;
        };
        let uuid = player.uuid();
        let ent_id = player.entity().id();

        let (worn, focus) = {
            let map = game::lock(&self.s.items);
            let worn = game::read_worn_armor(&*host, living, &map);
            let focus = game::read_active_focus(&*host, living, &map);
            (worn, focus)
        };

        let effects = self.advance_player_state(uuid, ent_id, worn, focus, || {
            game::sample_environment(&*host, player)
        });
        for eff in effects {
            game::apply_effect(
                host,
                living,
                eff.vanilla_effect_id(),
                eff.duration_ticks(),
                eff.amplifier(),
            );
        }
    }

    fn advance_player_state(
        &self,
        uuid: u128,
        ent_id: u32,
        worn: Vec<ElemancyItem>,
        focus: Option<ElemancyItem>,
        sample_env: impl FnOnce() -> rules::EnvironmentalState,
    ) -> Vec<EnvEffect> {
        let worn_count = worn.len();
        let stats = total_armor_elemental_stats(worn);
        game::lock(&self.s.entity_stats).insert(ent_id, stats);

        let should_tick_second = {
            let mut mana_map = game::lock(&self.s.mana);
            let state = mana_map.entry(uuid).or_default();
            state.tick_counter += 1;
            state.tick_counter % 20 == 0
        };
        if !should_tick_second {
            return Vec::new();
        }

        let mut mana_regen_amp: Option<u32> = None;
        let effects = if let Some(focus_def) = focus {
            let env = sample_env();
            let fx = focus_environmental_effects(focus_def.school, env, &self.s.config);
            for eff in &fx {
                if let EnvEffect::ManaRegen { amplifier, .. } = *eff {
                    mana_regen_amp = Some(mana_regen_amp.map_or(amplifier, |a| a.max(amplifier)));
                }
            }
            fx
        } else {
            Vec::new()
        };

        let mut mana_map = game::lock(&self.s.mana);
        let state = mana_map.entry(uuid).or_default();
        state.refresh(worn_count, mana_regen_amp, &self.s.config);
        state.tick_second();
        effects
    }
}

#[mod_api::horizon_mod]
impl Hooks for ArsElemancy {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        self.register_item_keys(r);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for &(usage, level) in COMMANDS {
            let cmd = if level == 0 {
                Command::new(usage)
            } else {
                Command::op(usage, level)
            };
            event.commands.push(cmd);
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match self.execute_command(host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn player_tick_post(&self, host: HostSide<'_>, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(host) = host {
            self.tick_player_server(host, event.player);
        }
    }

    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let Ok(ent_id) = u32::try_from(event.entity) else {
            return Flow::Continue;
        };
        let Some(element) = classify_damage_type(event.source.damage_type) else {
            return Flow::Continue;
        };
        let stats = {
            let map = game::lock(&self.s.entity_stats);
            map.get(&ent_id).copied()
        };
        let Some(stats) = stats else {
            return Flow::Continue;
        };
        if stats.defense_for(element) == 0.0 {
            return Flow::Continue;
        }
        let mitigated = mitigate_elemental_damage(event.container.new_damage(), element, stats);
        let _ = event.container.set_new_damage(mitigated);
        Flow::Continue
    }

    fn item_attribute_modifier(&self, event: &mut ItemAttributeModifierEvent<'_>) {
        self.apply_item_modifiers(event.stack, event.modifiers);
    }

    fn item_tooltip(&self, _host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let def = {
            let map = game::lock(&self.s.items);
            game::lookup_item(&map, event.stack)
        };
        let Some(def) = def else { return };
        for line in item_tooltip_lines(def, &self.s.config) {
            event.lines.push((Text::literal(line.text), line.argb));
        }
    }
}

/// Expose helper for pure tests verifying `armor_elemental_modifiers` matches `total_armor_elemental_stats`.
#[allow(dead_code)]
fn _assert_imports_used() {
    let _ = armor_elemental_modifiers(ElemancySchool::Elemancer, rules::ArmorTier::Heavy);
    let _ = BaseElement::Fire;
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::prelude::ItemsHost;
    use mod_api::testing::{self, FakeHost};

    struct FakeDamageHost;
    impl LevelHost for FakeDamageHost {}
    impl LevelRandomHost for FakeDamageHost {}

    fn setup_host_with_items() -> (FakeHost, Arc<State>) {
        let mod_inst = ArsElemancy::default();
        let state = mod_inst.s.clone();
        let entries = vec![ModEntry::new(MOD_ID, Box::new(mod_inst))];
        let mut host = FakeHost::new();
        let idents: Vec<Identifier> = rules::all_items()
            .into_iter()
            .map(|d| Identifier::parse_namespaced(&d.full_id()).unwrap())
            .collect();
        host.registries.resolve_items(idents).unwrap();
        testing::with_mods(entries.into(), || {
            let _ = host.join(1, 100);
        });
        {
            let mut map = game::lock(&state.items);
            for def in rules::all_items() {
                let ident = Identifier::parse_namespaced(&def.full_id()).unwrap();
                if let Some(key) = host.item_key(&ident) {
                    map.insert(key, def);
                }
            }
        }
        (host, state)
    }

    fn key_of(host: &FakeHost, item_id: &str) -> ItemKey {
        let ident = Identifier::parse_namespaced(item_id).unwrap();
        host.item_key(&ident).unwrap()
    }

    #[test]
    fn registers_all_105_items_and_commands() {
        let (mut host, state) = setup_host_with_items();
        assert_eq!(game::lock(&state.items).len(), TOTAL_ITEMS);

        let mod_inst = ArsElemancy { s: state };
        let mut commands = Vec::new();
        let mut event = RegisterCommandsEvent { commands: &mut commands };
        mod_inst.register_commands(&mut host, &mut event);
        assert_eq!(commands.len(), COMMANDS.len());
        assert!(commands.iter().any(|c| c.usage == "ars_elemancy info"));
        assert!(commands.iter().any(|c| c.usage.contains("give") && c.level == 2));
    }

    #[test]
    fn commands_info_schools_and_inspect_item() {
        let (mut host, state) = setup_host_with_items();
        let mod_inst = ArsElemancy { s: state };
        let console = CommandSource::Console { permission: PermissionLevel::Owners };

        let info_cmd = CommandInvocation::new(
            vec!["ars_elemancy".into(), "info".into()],
            vec![],
            DimensionKey::OVERWORLD,
            [0.0; 3],
        );
        let reply = mod_inst.execute_command(&mut host, &console, &info_cmd).unwrap();
        assert!(reply.contains("105 items"));
        assert!(reply.contains("25%"));

        let schools_cmd = CommandInvocation::new(
            vec!["ars_elemancy".into(), "schools".into()],
            vec![],
            DimensionKey::OVERWORLD,
            [0.0; 3],
        );
        let sreply = mod_inst.execute_command(&mut host, &console, &schools_cmd).unwrap();
        assert!(sreply.contains("tempest"));
        assert!(sreply.contains("elemancer"));

        let inspect_cmd = CommandInvocation::new(
            vec!["ars_elemancy".into(), "item".into()],
            vec![CommandArgument::new(
                "id".into(),
                CommandArgumentValue::String("ars_elemancy:elemancer_chestplate".into()),
            )],
            DimensionKey::OVERWORLD,
            [0.0; 3],
        );
        let ireply = mod_inst.execute_command(&mut host, &console, &inspect_cmd).unwrap();
        assert!(ireply.contains("elemancer_chestplate"));
        assert!(ireply.contains("+75.0 Def"));

        // Horizon dispatches <id:id> as CommandArgumentValue::Id in live servers.
        let inspect_id_cmd = CommandInvocation::new(
            vec!["ars_elemancy".into(), "item".into()],
            vec![CommandArgument::new(
                "id".into(),
                CommandArgumentValue::Id(
                    Identifier::parse_namespaced("ars_elemancy:lava_focus").unwrap(),
                ),
            )],
            DimensionKey::OVERWORLD,
            [0.0; 3],
        );
        let id_reply = mod_inst.execute_command(&mut host, &console, &inspect_id_cmd).unwrap();
        assert!(id_reply.contains("lava_focus"));
        assert!(id_reply.contains("+0.20 Knockback Resistance"));
    }

    #[test]
    fn commands_give_stats_mana_and_error_paths() {
        let (mut host, state) = setup_host_with_items();
        let mod_inst = ArsElemancy { s: state };
        let console = CommandSource::Console { permission: PermissionLevel::Owners };

        let stats_console = mod_inst
            .execute_command(
                &mut host,
                &console,
                &CommandInvocation::new(
                    vec!["ars_elemancy".into(), "stats".into()],
                    vec![],
                    DimensionKey::OVERWORLD,
                    [0.0; 3],
                ),
            )
            .unwrap();
        assert!(stats_console.contains("requires a player"));

        let mana_console = mod_inst
            .execute_command(
                &mut host,
                &console,
                &CommandInvocation::new(
                    vec!["ars_elemancy".into(), "mana".into()],
                    vec![],
                    DimensionKey::OVERWORLD,
                    [0.0; 3],
                ),
            )
            .unwrap();
        assert!(mana_console.contains("requires a player"));

        let unknown_item = mod_inst
            .execute_command(
                &mut host,
                &console,
                &CommandInvocation::new(
                    vec!["ars_elemancy".into(), "item".into()],
                    vec![CommandArgument::new(
                        "id".into(),
                        CommandArgumentValue::Id(
                            Identifier::parse_namespaced("ars_elemancy:does_not_exist").unwrap(),
                        ),
                    )],
                    DimensionKey::OVERWORLD,
                    [0.0; 3],
                ),
            )
            .unwrap();
        assert!(unknown_item.contains("Unknown Ars Elemancy item"));

        let bad_school = mod_inst
            .execute_command(
                &mut host,
                &console,
                &CommandInvocation::new(
                    vec!["ars_elemancy".into(), "give".into()],
                    vec![
                        CommandArgument::new("school".into(), CommandArgumentValue::String("bogus".into())),
                        CommandArgument::new("gear".into(), CommandArgumentValue::String("heavy".into())),
                    ],
                    DimensionKey::OVERWORLD,
                    [0.0; 3],
                ),
            )
            .unwrap();
        assert!(bad_school.contains("Unknown school"));

        let bad_gear = mod_inst
            .execute_command(
                &mut host,
                &console,
                &CommandInvocation::new(
                    vec!["ars_elemancy".into(), "give".into()],
                    vec![
                        CommandArgument::new("school".into(), CommandArgumentValue::String("lava".into())),
                        CommandArgument::new("gear".into(), CommandArgumentValue::String("wand".into())),
                    ],
                    DimensionKey::OVERWORLD,
                    [0.0; 3],
                ),
            )
            .unwrap();
        assert!(bad_gear.contains("Unknown gear"));

        let give_console = mod_inst
            .execute_command(
                &mut host,
                &console,
                &CommandInvocation::new(
                    vec!["ars_elemancy".into(), "give".into()],
                    vec![
                        CommandArgument::new("school".into(), CommandArgumentValue::String("lava".into())),
                        CommandArgument::new("gear".into(), CommandArgumentValue::String("focus".into())),
                    ],
                    DimensionKey::OVERWORLD,
                    [0.0; 3],
                ),
            )
            .unwrap();
        assert!(give_console.contains("requires a player"));

        // Player invocation for mana runs in World phase; `stats`/`give` call
        // `living_equipment`/`player_give_stack` which FakeHost does not implement
        // (those are verified live in tests/headless_spec.json).
        let _world_phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
        let player_ref = mod_api::prelude::PlayersHost::player(&host, 1).expect("joined player 1");
        let player_src = CommandSource::Player {
            player: player_ref,
            permission: PermissionLevel::Owners,
        };
        let mana_reply = mod_inst
            .execute_command(
                &mut host,
                &player_src,
                &CommandInvocation::new(
                    vec!["ars_elemancy".into(), "mana".into()],
                    vec![],
                    DimensionKey::OVERWORLD,
                    [0.0; 3],
                ),
            )
            .unwrap();
        assert!(mana_reply.contains("Mana:"));
    }

    #[test]
    fn earth_focus_and_bangle_apply_real_attribute_modifiers() {
        let (host, state) = setup_host_with_items();
        let mod_inst = ArsElemancy { s: state };

        // Lava focus contains Earth -> +0.20 KB res in offhand
        let lava_focus_key = key_of(&host, "ars_elemancy:lava_focus");
        let lava_focus_stack = ItemStack::new(lava_focus_key, 1).unwrap();
        let mut mods = ItemAttributeModifiers::default();
        mod_inst.apply_item_modifiers(&lava_focus_stack, &mut mods);
        assert_eq!(mods.len(), 1);
        let first = mods.iter().next().unwrap();
        assert_eq!(first.attribute.to_string(), "minecraft:knockback_resistance");
        assert!((first.modifier.amount - 0.2).abs() < 1e-6);

        // Calling apply_item_modifiers again must be idempotent (no double KB res).
        mod_inst.apply_item_modifiers(&lava_focus_stack, &mut mods);
        assert_eq!(mods.len(), 1);

        // Non-Earth focus adds no knockback resistance modifier.
        let tempest_focus_key = key_of(&host, "ars_elemancy:tempest_focus");
        let tempest_focus_stack = ItemStack::new(tempest_focus_key, 1).unwrap();
        let mut tfmods = ItemAttributeModifiers::default();
        mod_inst.apply_item_modifiers(&tempest_focus_stack, &mut tfmods);
        assert_eq!(tfmods.len(), 0);

        // Tempest bangle = Water + Air -> speed (+0.06), attack_knockback (+1.2), swim (+0.5)
        let tb_key = key_of(&host, "ars_elemancy:tempest_bangle");
        let tb_stack = ItemStack::new(tb_key, 1).unwrap();
        let mut bmods = ItemAttributeModifiers::default();
        mod_inst.apply_item_modifiers(&tb_stack, &mut bmods);
        assert_eq!(bmods.len(), 3);

        // Elemancer bangle = all 4 elements -> speed, attack_kb, kb_res, swim
        let eb_key = key_of(&host, "ars_elemancy:elemancer_bangle");
        let eb_stack = ItemStack::new(eb_key, 1).unwrap();
        let mut ebmods = ItemAttributeModifiers::default();
        mod_inst.apply_item_modifiers(&eb_stack, &mut ebmods);
        assert_eq!(ebmods.len(), 4);
    }

    #[test]
    fn non_elemental_and_unknown_entity_damage_unchanged() {
        let (_host, state) = setup_host_with_items();
        let mod_inst = ArsElemancy { s: state.clone() };
        let mut dmg_host = FakeDamageHost;
        let full_heavy = total_armor_elemental_stats(rules::ArmorSlot::ALL.iter().map(|&slot| {
            ElemancyItem {
                school: ElemancySchool::Elemancer,
                kind: ItemKind::Armor { tier: rules::ArmorTier::Heavy, slot },
            }
        }));
        game::lock(&state.entity_stats).insert(100, full_heavy);

        let victim = Victim { position: [0.0; 3], view: [0.0, 0.0, 1.0] };
        let mut c1 = DamageContainer::new(12.0);
        let generic = HurtSource { damage_type: "minecraft:generic", causing: 0, direct: 0, position: None };
        let mut ev1 = LivingIncomingDamageEvent {
            entity: 100,
            kind: "minecraft:player",
            source: &generic,
            victim: &victim,
            weapon: None,
            container: &mut c1,
            cancelled: false,
        };
        mod_inst.living_incoming_damage(&mut dmg_host, &mut ev1);
        assert_eq!(ev1.container.new_damage(), 12.0);

        let mut c2 = DamageContainer::new(12.0);
        let fire = HurtSource { damage_type: "minecraft:on_fire", causing: 0, direct: 0, position: None };
        let mut ev2 = LivingIncomingDamageEvent {
            entity: 999,
            kind: "minecraft:player",
            source: &fire,
            victim: &victim,
            weapon: None,
            container: &mut c2,
            cancelled: false,
        };
        mod_inst.living_incoming_damage(&mut dmg_host, &mut ev2);
        assert_eq!(ev2.container.new_damage(), 12.0);
    }

    #[test]
    fn generated_data_and_item_asset_defs_match_rules() {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for def in rules::all_items() {
            let path = def.path();
            let data_path = base.join(format!("data/ars_elemancy/horizon/item/{path}.json"));
            let data_txt = std::fs::read_to_string(&data_path)
                .unwrap_or_else(|e| panic!("missing {}: {e}", data_path.display()));
            match def.kind {
                ItemKind::Essence => assert!(data_txt.contains("\"rarity\": \"common\""), "{path}"),
                ItemKind::Focus => {
                    assert!(data_txt.contains("\"rarity\": \"epic\""), "{path}");
                    assert!(data_txt.contains("\"minecraft:damage_resistant\""), "{path}");
                    if def.school.has_earth() {
                        let expected_id = format!("\"ars_elemancy:{path}_focus_kb\"");
                        assert!(data_txt.contains(&expected_id), "missing {expected_id} in {path}");
                    }
                }
                ItemKind::Bangle => {
                    assert!(data_txt.contains("\"rarity\": \"epic\""), "{path}");
                    assert!(data_txt.contains("\"minecraft:damage_resistant\""), "{path}");
                }
                ItemKind::Armor { tier, .. } => {
                    assert!(data_txt.contains("\"rarity\": \"epic\""), "{path}");
                    assert!(data_txt.contains("\"template\": \"minecraft:diamond_"), "{path}");
                    let dur = def.armor_durability().unwrap();
                    assert!(data_txt.contains(&format!("\"minecraft:max_damage\": {dur}")), "{path}");
                    assert!(data_txt.contains(def.school.equip_sound()), "{path}");
                    let kb = tier.knockback_resistance_for(def.school);
                    if kb > 0.0 {
                        assert!(data_txt.contains(&format!("\"amount\": {kb}")), "bad kb in {path}: {kb}");
                    }
                }
            }
            let asset_path = base.join(format!("assets/ars_elemancy/items/{path}.json"));
            let asset_txt = std::fs::read_to_string(&asset_path)
                .unwrap_or_else(|e| panic!("missing {}: {e}", asset_path.display()));
            assert!(
                asset_txt.contains(&format!("\"model\": \"ars_elemancy:item/{path}\"")),
                "bad asset def for {path}"
            );
        }
        // Verify no orphaned unregistered item defs remain.
        let count = std::fs::read_dir(base.join("assets/ars_elemancy/items"))
            .unwrap()
            .filter_map(Result::ok)
            .count();
        assert_eq!(count, TOTAL_ITEMS);
    }

    #[test]
    fn cached_armor_stats_mitigate_incoming_elemental_damage() {
        let (_host, state) = setup_host_with_items();
        let mod_inst = ArsElemancy { s: state.clone() };
        let mut dmg_host = FakeDamageHost;

        // Full heavy elemancer set: +300 defense to all 4 elements -> 100/(100+300) = 0.25x
        let full_heavy = total_armor_elemental_stats(rules::ArmorSlot::ALL.iter().map(|&slot| {
            ElemancyItem {
                school: ElemancySchool::Elemancer,
                kind: ItemKind::Armor { tier: rules::ArmorTier::Heavy, slot },
            }
        }));
        game::lock(&state.entity_stats).insert(100, full_heavy);

        let mut container = DamageContainer::new(20.0);
        let source = HurtSource {
            damage_type: "minecraft:on_fire",
            causing: 0,
            direct: 0,
            position: None,
        };
        let victim = Victim { position: [0.0; 3], view: [0.0, 0.0, 1.0] };
        let mut event = LivingIncomingDamageEvent {
            entity: 100,
            kind: "minecraft:player",
            source: &source,
            victim: &victim,
            weapon: None,
            container: &mut container,
            cancelled: false,
        };
        let flow = mod_inst.living_incoming_damage(&mut dmg_host, &mut event);
        assert_eq!(flow, Flow::Continue);
        assert!((event.container.new_damage() - 5.0).abs() < 1e-4);
    }

    #[test]
    fn weak_armor_increases_incoming_weakness_damage() {
        let (_host, state) = setup_host_with_items();
        let mod_inst = ArsElemancy { s: state.clone() };
        let mut dmg_host = FakeDamageHost;

        // Full light cinder (fire + air): weak to water (-25/piece) and earth (-25/piece) -> -100 water def
        let light_cinder = total_armor_elemental_stats(rules::ArmorSlot::ALL.iter().map(|&slot| {
            ElemancyItem {
                school: ElemancySchool::Cinder,
                kind: ItemKind::Armor { tier: rules::ArmorTier::Light, slot },
            }
        }));
        game::lock(&state.entity_stats).insert(101, light_cinder);

        let mut container = DamageContainer::new(10.0);
        let source = HurtSource {
            damage_type: "minecraft:freeze",
            causing: 0,
            direct: 0,
            position: None,
        };
        let victim = Victim { position: [0.0; 3], view: [0.0, 0.0, 1.0] };
        let mut event = LivingIncomingDamageEvent {
            entity: 101,
            kind: "minecraft:player",
            source: &source,
            victim: &victim,
            weapon: None,
            container: &mut container,
            cancelled: false,
        };
        mod_inst.living_incoming_damage(&mut dmg_host, &mut event);
        // 1.0 + 100/200 = 1.5 -> 10 * 1.5 = 15.0
        assert!((event.container.new_damage() - 15.0).abs() < 1e-4);
    }

    #[test]
    fn player_tick_updates_mana_and_stats() {
        let (_host, state) = setup_host_with_items();
        let mod_inst = ArsElemancy { s: state.clone() };
        let worn = vec![
            ElemancyItem {
                school: ElemancySchool::Tempest,
                kind: ItemKind::Armor { tier: rules::ArmorTier::Medium, slot: rules::ArmorSlot::Head },
            },
            ElemancyItem {
                school: ElemancySchool::Tempest,
                kind: ItemKind::Armor { tier: rules::ArmorTier::Medium, slot: rules::ArmorSlot::Chest },
            },
        ];
        let focus = Some(ElemancyItem {
            school: ElemancySchool::Tempest,
            kind: ItemKind::Focus,
        });
        let swim_env = rules::EnvironmentalState {
            in_water_or_rain: true,
            is_swimming: true,
            ..Default::default()
        };

        let mut last_fx = Vec::new();
        for _ in 0..20 {
            last_fx = mod_inst.advance_player_state(1, 100, worn.clone(), focus, || swim_env);
        }
        assert_eq!(
            last_fx,
            vec![
                EnvEffect::DolphinsGrace { duration_ticks: 200, amplifier: 1 },
                EnvEffect::ManaRegen { duration_ticks: 120, amplifier: 1 },
            ]
        );
        let mana_map = game::lock(&state.mana);
        let p = mana_map.get(&1).unwrap();
        assert_eq!(p.tick_counter, 20);
        // Base 100 + 2 armor pieces * 100 = 300
        assert_eq!(p.max, 300.0);
        // Base 10 + 2 * 4 + (amp 1 -> 10) = 28
        assert_eq!(p.regen_per_second, 28.0);
        let stats = *game::lock(&state.entity_stats).get(&100).unwrap();
        assert_eq!(stats.defense_for(BaseElement::Water), 50.0);
        assert_eq!(stats.defense_for(BaseElement::Air), 25.0);
    }

    #[test]
    fn tooltip_hook_adds_clean_room_lines() {
        let (host, state) = setup_host_with_items();
        let mod_inst = ArsElemancy { s: state };
        let key = key_of(&host, "ars_elemancy:tempest_focus");
        let stack = ItemStack::new(key, 1).unwrap();
        let mut lines = Vec::new();
        let display = TooltipDisplay::from_component(None, false);
        let mut event = ItemTooltipEvent {
            player: 1,
            player_entity_id: 100,
            stack: &stack,
            display: &display,
            advanced: false,
            creative: false,
            lines: &mut lines,
        };
        mod_inst.item_tooltip(&host, &mut event);
        assert!(lines.len() >= 2);
        assert!(lines[0].0.plain().contains("Tempest"));
    }
}
