//! Horizon port of Not Enough Glyphs (`not_enough_glyphs`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic/`).
//! Horizon host glue lives here and in `game.rs`.

pub mod rules;
mod game;

use std::sync::Arc;

use game::NegState;
use mod_api::*;
use rules::ContingencyTrigger;

#[derive(Default)]
pub struct NotEnoughGlyphs {
    state: Arc<NegState>,
}

impl NotEnoughGlyphs {
    fn handle_fall(&self, event: &mut LivingFallEvent<'_>) -> Flow {
        let Ok(mut st) = self.state.inner.lock() else {
            return Flow::Continue;
        };
        if st
            .contingencies
            .get_mut(&event.entity)
            .and_then(|t| t.trigger_fall(event.distance as f32))
            .is_some()
        {
            event.distance = 0.0;
            event.multiplier = 0.0;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn handle_damage_pre(&self, event: &mut LivingDamagePreEvent<'_>) {
        let Ok(mut st) = self.state.inner.lock() else {
            return;
        };
        let eid = event.entity.max(0) as u32;

        // 1. EffectFeed / Stuffed crush damage amplification: damage * (1 + 0.25 * (amp + 1)).
        if rules::is_crush_damage_source(event.source.damage_type) {
            if let Some(&amp) = st.stuffed.get(&eid) {
                let boosted = rules::stuffed_crush_damage(event.container.new_damage(), amp);
                event.container.set_new_damage(boosted);
            }
        }

        // 2. Fire contingency triggers on fire/lava/burn damage.
        if rules::is_fire_damage_source(event.source.damage_type) {
            if let Some(tracker) = st.contingencies.get_mut(&eid) {
                if tracker.trigger(ContingencyTrigger::Fire).is_some() {
                    event.container.set_new_damage(0.0);
                }
            }
        }

        // 3. Health (Heroics) contingency triggers on non-zero damage.
        if event.container.new_damage() > 0.0 {
            if let Some(tracker) = st.contingencies.get_mut(&eid) {
                let _ = tracker.trigger(ContingencyTrigger::Health);
            }
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for NotEnoughGlyphs {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Items (59), mob effects (3), thrown entity types (2), creative tab (1), and
        // crafting recipes (21) are declared declaratively under `data/not_enough_glyphs/`.
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in game::COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match game::run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        let ServerTickPhase::ServerTickEnd { world_running } = event.phase else {
            return;
        };
        if !world_running {
            return;
        }
        let notifications: Vec<(u128, String)> = {
            let Ok(mut st) = self.state.inner.lock() else {
                return;
            };
            let mut out = Vec::new();
            let eids: Vec<u32> = st.contingencies.keys().copied().collect();
            for eid in eids {
                let expired = st
                    .contingencies
                    .get_mut(&eid)
                    .map(|t| t.tick_all())
                    .unwrap_or_default();
                if let Some(&uuid) = st.entity_to_player.get(&eid) {
                    for c in expired {
                        out.push((
                            uuid,
                            format!(
                                "[Not Enough Glyphs] Contingency expired & triggered: {}",
                                c.label
                            ),
                        ));
                    }
                }
            }
            st.contingencies.retain(|_, t| !t.armed.is_empty());
            out
        };
        for (uuid, msg) in notifications {
            game::tell(host, uuid, msg);
        }
    }

    fn living_fall(
        &self,
        _context: &dyn LoopContext,
        event: &mut LivingFallEvent<'_>,
    ) -> Flow {
        self.handle_fall(event)
    }

    fn living_heal(
        &self,
        _context: &dyn LoopContext,
        event: &mut LivingHealEvent<'_>,
    ) -> Flow {
        let Ok(mut st) = self.state.inner.lock() else {
            return Flow::Continue;
        };
        if let Some(tracker) = st.contingencies.get_mut(&event.entity) {
            let _ = tracker.trigger(ContingencyTrigger::Heal);
        }
        Flow::Continue
    }

    fn living_damage_pre(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePreEvent<'_>,
    ) {
        self.handle_damage_pre(event);
    }

    fn living_death(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingDeathEvent<'_>,
    ) -> Flow {
        let notify = {
            let Ok(mut st) = self.state.inner.lock() else {
                return Flow::Continue;
            };
            let triggered = st
                .contingencies
                .get_mut(&event.entity)
                .and_then(|t| t.trigger(ContingencyTrigger::Death));
            if let Some(c) = triggered {
                Some(st.entity_to_player.get(&event.entity).copied().map(|u| {
                    (
                        u,
                        format!(
                            "[Not Enough Glyphs] {} prevented lethal damage!",
                            c.label
                        ),
                    )
                }))
            } else {
                None
            }
        };
        if let Some(maybe_msg) = notify {
            if let Some((uuid, msg)) = maybe_msg {
                game::tell(host, uuid, msg);
            }
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        let HostSide::Server(server) = host else {
            return Flow::Continue;
        };
        let item_id = event.click.stack.item().id(server);
        if !item_id.starts_with("not_enough_glyphs:") {
            return Flow::Continue;
        }
        let player_uuid = event.click.player;
        if event.click.player_entity_id > 0 {
            self.state
                .record_player(player_uuid, event.click.player_entity_id as u32);
        }
        let bare = rules::bare_id(&item_id);
        if bare == "spell_binder" {
            let msg = {
                let Ok(mut st) = self.state.inner.lock() else {
                    return Flow::Continue;
                };
                let b = st.binders.entry(player_uuid).or_default();
                let next = b.cycle_slot();
                format!(
                    "[Spell Binder] Switched to spell slot {next} (dye={})",
                    b.dye
                )
            };
            game::tell(server, player_uuid, msg);
            *event.cancellation_result = InteractionResult::SuccessServer;
            return Flow::Cancel;
        }
        if let Some(g) = rules::find_glyph(bare) {
            game::tell(
                server,
                player_uuid,
                format!(
                    "[NEG] {} | kind={} tier={} mana={} school={} — {}",
                    g.display_name,
                    g.kind.as_str(),
                    g.tier as u8,
                    g.mana_cost,
                    g.school.as_str(),
                    g.description
                ),
            );
            *event.cancellation_result = InteractionResult::SuccessServer;
            return Flow::Cancel;
        }
        if let Some(t) = rules::find_thread(bare) {
            let msg = {
                let Ok(mut st) = self.state.inner.lock() else {
                    return Flow::Continue;
                };
                let b = st.binders.entry(player_uuid).or_default();
                let added = b.toggle_thread(t.id).unwrap_or(false);
                let verb = if added { "attached to" } else { "removed from" };
                format!("[NEG] {} {verb} Spell Binder", t.display_name)
            };
            game::tell(server, player_uuid, msg);
            *event.cancellation_result = InteractionResult::SuccessServer;
            return Flow::Cancel;
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn console_source() -> CommandSource {
        CommandSource::Console {
            permission: PermissionLevel::All,
        }
    }

    fn cmd(literals: &[&str], args: Vec<(&str, CommandArgumentValue)>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args.into_iter()
                .map(|(k, v)| CommandArgument::new(k.to_string(), v))
                .collect(),
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn commands_and_binder_workflow_on_fake_host() {
        let entries = vec![ModEntry::new(
            "not_enough_glyphs",
            Box::new(NotEnoughGlyphs::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let neg = NotEnoughGlyphs::default();

            let mut cmds = Vec::new();
            neg.register_commands(&mut host, &mut RegisterCommandsEvent { commands: &mut cmds });
            assert_eq!(cmds.len(), game::COMMANDS.len());

            // Status & glyph lookup
            let out = game::run_command(&neg.state, &mut host, &console_source(), &cmd(&["neg", "status"], vec![])).unwrap();
            assert!(out.contains("glyphs=45"), "{out}");
            assert!(out.contains("threads=13"), "{out}");

            let glyph = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "glyph"], vec![("glyph", CommandArgumentValue::String("not_enough_glyphs:glyph_chaining".into()))]),
            )
            .unwrap();
            assert!(glyph.contains("mana=300"), "{glyph}");
            assert!(glyph.contains("tier=2"), "{glyph}");

            // Binder slot + dye + thread + cast discount
            let slot = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "binder", "slot"], vec![("slot", CommandArgumentValue::Integer(4))]),
            )
            .unwrap();
            assert!(slot.contains("slot set to 4"), "{slot}");

            let dye = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "binder", "dye"], vec![("color", CommandArgumentValue::String("cyan".into()))]),
            )
            .unwrap();
            assert!(dye.contains("cyan"), "{dye}");

            let th = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "binder", "thread"], vec![("thread", CommandArgumentValue::String("not_enough_glyphs:thread_cheap_damage".into()))]),
            )
            .unwrap();
            assert!(th.contains("mana_discount=50"), "{th}");

            let cast = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "binder", "cast"], vec![("base_mana", CommandArgumentValue::Integer(120))]),
            )
            .unwrap();
            assert!(cast.contains("effective_mana=70"), "{cast}");

            // Glyphs summary, light filter with amp, flatten, resize, stuffed, invalid inputs
            let glyphs = game::run_command(&neg.state, &mut host, &console_source(), &cmd(&["neg", "glyphs"], vec![])).unwrap();
            assert!(glyphs.contains("effects=8") && glyphs.contains("filters=16"), "{glyphs}");

            let flt_light = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(
                    &["neg", "filter"],
                    vec![
                        ("filter", CommandArgumentValue::Id(Identifier::parse("not_enough_glyphs:glyph_filter_light").unwrap())),
                        ("amp", CommandArgumentValue::Integer(2)),
                        ("light", CommandArgumentValue::Integer(9)),
                    ],
                ),
            )
            .unwrap();
            assert!(flt_light.contains("pass=false") && flt_light.contains("threshold=10"), "{flt_light}");

            let flt_dark = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(
                    &["neg", "filter"],
                    vec![
                        ("filter", CommandArgumentValue::Id(Identifier::parse("not_enough_glyphs:glyph_filter_dark").unwrap())),
                        ("amp", CommandArgumentValue::Integer(2)),
                        ("light", CommandArgumentValue::Integer(9)),
                    ],
                ),
            )
            .unwrap();
            assert!(flt_dark.contains("pass=true") && flt_dark.contains("threshold=10"), "{flt_dark}");

            let flat = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(
                    &["neg", "flatten"],
                    vec![
                        ("hardness", CommandArgumentValue::Integer(50)),
                        ("amp", CommandArgumentValue::Integer(0)),
                    ],
                ),
            )
            .unwrap();
            assert!(flat.contains("damage=8.41"), "{flat}");

            let grow = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "resize"], vec![("amp", CommandArgumentValue::Integer(2))]),
            )
            .unwrap();
            assert!(grow.contains("not_enough_glyphs:grow"), "{grow}");

            let shrink = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "resize"], vec![("amp", CommandArgumentValue::Integer(-1))]),
            )
            .unwrap();
            assert!(shrink.contains("not_enough_glyphs:shrink"), "{shrink}");

            let stuffed = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "stuffed"], vec![("level", CommandArgumentValue::Integer(2))]),
            )
            .unwrap();
            assert!(stuffed.contains("crush_mult=1.50x"), "{stuffed}");

            let fall_cmd = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(
                    &["neg", "contingency"],
                    vec![
                        ("trigger", CommandArgumentValue::String("fall".into())),
                        ("seconds", CommandArgumentValue::Integer(30)),
                    ],
                ),
            )
            .unwrap();
            assert!(fall_cmd.contains("threshold=5.0blocks"), "{fall_cmd}");

            let bad_slot = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "binder", "slot"], vec![("slot", CommandArgumentValue::Integer(10))]),
            )
            .unwrap();
            assert!(bad_slot.contains("Invalid slot"), "{bad_slot}");
            let bad_dye = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "binder", "dye"], vec![("color", CommandArgumentValue::String("octarine".into()))]),
            )
            .unwrap();
            assert!(bad_dye.contains("Unknown dye"), "{bad_dye}");
            let bad_glyph = game::run_command(
                &neg.state,
                &mut host,
                &console_source(),
                &cmd(&["neg", "glyph"], vec![("glyph", CommandArgumentValue::String("glyph_missing".into()))]),
            )
            .unwrap();
            assert!(bad_glyph.contains("Unknown NEG glyph"), "{bad_glyph}");
            assert!(game::run_command(&neg.state, &mut host, &console_source(), &cmd(&["other", "cmd"], vec![])).is_none());
        });
    }

    #[test]
    fn contingencies_and_stuffed_crush_hooks_fire_cleanly() {
        let entries = vec![ModEntry::new(
            "not_enough_glyphs",
            Box::new(NotEnoughGlyphs::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let neg = NotEnoughGlyphs::default();

            // Arm fall contingency on entity 7 (default 5-block threshold).
            neg.state
                .inner
                .lock()
                .unwrap()
                .contingencies
                .entry(7)
                .or_default()
                .arm(rules::ActiveContingency::new(
                    ContingencyTrigger::Fall,
                    10,
                    "contingency_fall",
                ));

            // Short fall (< 5 blocks) does NOT consume or cancel the contingency.
            let mut short_fall = LivingFallEvent {
                entity: 7,
                kind: "minecraft:player",
                distance: 3.0,
                multiplier: 1.0,
                cancelled: false,
            };
            assert_eq!(neg.handle_fall(&mut short_fall), Flow::Continue);
            assert_eq!(short_fall.distance, 3.0);

            // Tall fall (>= 5 blocks) triggers living_fall -> cancelled & distance=0.
            let mut fall = LivingFallEvent {
                entity: 7,
                kind: "minecraft:player",
                distance: 15.0,
                multiplier: 1.0,
                cancelled: false,
            };
            assert_eq!(neg.handle_fall(&mut fall), Flow::Cancel);
            assert_eq!(fall.distance, 0.0);
            assert_eq!(fall.multiplier, 0.0);

            // Second fall passes through since contingency was consumed.
            let mut fall2 = LivingFallEvent {
                entity: 7,
                kind: "minecraft:player",
                distance: 15.0,
                multiplier: 1.0,
                cancelled: false,
            };
            assert_eq!(neg.handle_fall(&mut fall2), Flow::Continue);
            assert_eq!(fall2.distance, 15.0);

            // Stuffed level 2 (amp=1) multiplies anvil crush damage by 1 + 0.25 * 2 = 1.5x.
            neg.state.inner.lock().unwrap().stuffed.insert(9, 1);
            let mut container = DamageContainer::new(10.0);
            let source = HurtSource {
                damage_type: "minecraft:anvil",
                causing: 0,
                direct: 0,
                position: None,
            };
            let mut dmg = LivingDamagePreEvent {
                entity: 9,
                kind: "minecraft:zombie",
                source: &source,
                container: &mut container,
            };
            neg.handle_damage_pre(&mut dmg);
            assert!((dmg.container.new_damage() - 15.0).abs() < 1e-4);

            // Fire contingency cancels fire damage once.
            neg.state
                .inner
                .lock()
                .unwrap()
                .contingencies
                .entry(9)
                .or_default()
                .arm(rules::ActiveContingency::new(
                    ContingencyTrigger::Fire,
                    30,
                    "contingency_fire",
                ));
            let mut fire_container = DamageContainer::new(6.0);
            let fire_source = HurtSource {
                damage_type: "minecraft:on_fire",
                causing: 0,
                direct: 0,
                position: None,
            };
            let mut fire_dmg = LivingDamagePreEvent {
                entity: 9,
                kind: "minecraft:player",
                source: &fire_source,
                container: &mut fire_container,
            };
            neg.handle_damage_pre(&mut fire_dmg);
            assert_eq!(fire_dmg.container.new_damage(), 0.0);

            // Death contingency prevents lethal damage once.
            neg.state
                .inner
                .lock()
                .unwrap()
                .contingencies
                .entry(9)
                .or_default()
                .arm(rules::ActiveContingency::new(
                    ContingencyTrigger::Death,
                    30,
                    "contingency_death",
                ));
            let mut death = LivingDeathEvent {
                entity: 9,
                kind: "minecraft:player",
                source: &source,
                weapon: None,
                cancelled: false,
            };
            assert_eq!(neg.living_death(&mut host, &mut death), Flow::Cancel);
            assert_eq!(neg.living_death(&mut host, &mut death), Flow::Continue);
        });
    }
}
