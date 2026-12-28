//! Horizon 26.4.1 native port of Living Things (`livingthings`).
//!
//! Pure rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here and in `game.rs`.
//! Asset policy: `ARR_USE_JAR` — clean-room Rust behavior with client-side assets layered from the
//! player's local jar via `[[jar]]`.

pub mod rules;
mod game;

use mod_api::*;
use std::sync::{Arc, Mutex};

/// Entity spawn queued from a `LevelWriteHost` hook (such as `random_tick`) to run on `server_tick`.
#[derive(Clone, Debug, PartialEq)]
struct QueuedSpawn {
    dimension: String,
    kind: String,
    at: [f64; 3],
    baby: bool,
}

/// Cached registry keys captured once during `Hooks::register` for `LevelHost`-only hooks.
#[derive(Clone, Copy, Debug, Default)]
struct CachedKeys {
    jungle_leaves: Option<BlockKey>,
    shears: Option<ItemKey>,
    banana: Option<ItemKey>,
}

/// Shared runtime state across `Hooks` and attached `Part`s.
pub struct State {
    rng: Mutex<rules::DeterministicRng>,
    queued_spawns: Mutex<Vec<QueuedSpawn>>,
    keys: Mutex<CachedKeys>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            rng: Mutex::new(rules::DeterministicRng::new(0x4c49_5649_4e47_5448)),
            queued_spawns: Mutex::new(Vec::new()),
            keys: Mutex::new(CachedKeys::default()),
        }
    }
}

impl State {
    fn next_unit(&self) -> f64 {
        game::lock(&self.rng).next_unit_f64()
    }

    fn next_mod(&self, modulus: u32) -> u32 {
        game::lock(&self.rng).next_u32_mod(modulus)
    }

    fn queue_spawn(&self, spawn: QueuedSpawn) {
        game::lock(&self.queued_spawns).push(spawn);
    }

    fn drain_spawns(&self) -> Vec<QueuedSpawn> {
        std::mem::take(&mut *game::lock(&self.queued_spawns))
    }

    fn cached_keys(&self) -> CachedKeys {
        *game::lock(&self.keys)
    }
}

/// Block part attached to `livingthings:ostrich_nest` for random-tick incubation & hatching.
struct OstrichNestPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for OstrichNestPart {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let egg = level.state_property(event.state, "egg");
        let hatch = level.state_property(event.state, "hatch");
        let current = rules::NestState::from_props(egg, hatch);
        if !current.has_egg {
            return Flow::Continue;
        }
        // LevelWriteHost does not expose world time_of_day, so random-tick incubation uses the
        // exact 1/175 fallback probability from OstrichNestBlock.canGrow.
        let roll = self.0.next_mod(rules::NEST_RANDOM_GROW_DENOMINATOR);
        let outcome = rules::tick_nest(current, 0.25, roll);
        if outcome.next != current {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            let _ = level.set_block_property(pos, "egg", outcome.next.egg_str(), 2);
            let _ = level.set_block_property(pos, "hatch", outcome.next.hatch_str(), 2);
        }
        if outcome.hatched {
            self.0.queue_spawn(QueuedSpawn {
                dimension: event.dimension.key().id().to_string(),
                kind: rules::OSTRICH_ENTITY.to_string(),
                at: [
                    f64::from(event.pos.x) + 0.5,
                    f64::from(event.pos.y) + 0.5,
                    f64::from(event.pos.z) + 0.5,
                ],
                baby: true,
            });
            return Flow::Cancel;
        }
        Flow::Continue
    }
}

#[derive(Default)]
pub struct Livingthings {
    s: Arc<State>,
}

/// Commands registered by Living Things.
const COMMANDS: &[&str] = &[
    "livingthings",
    "livingthings list",
    "livingthings ritual",
    "livingthings info <target:id>",
    "livingthings github",
    "livingthings issue",
    "livingthings wiki",
    "livingthings discord",
    "livingthings curseforge",
    "livingthings modrinth",
];

/// Dispatch a parsed `/livingthings` command and return feedback text.
fn run_command(command: &CommandInvocation) -> Option<Text> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"livingthings") {
        return None;
    }
    let msg = match words.as_slice() {
        ["livingthings"] => rules::lexicon_overview(),
        ["livingthings", "list"] => rules::entity_list_text(),
        ["livingthings", "ritual"] => rules::ritual_guide(),
        ["livingthings", "info"] => {
            let target = match command.argument("target") {
                Some(CommandArgumentValue::Id(id)) => format!("{}:{}", id.namespace(), id.path()),
                Some(CommandArgumentValue::String(s)) => s.clone(),
                _ => return Some(Text::literal("Usage: /livingthings info <target:id>")),
            };
            rules::lexicon_entry(&target)
                .unwrap_or_else(|| format!("Unknown Living Things entry: {target}"))
        }
        ["livingthings", key] => {
            let link = rules::find_link(key)?;
            format!("{} {}", link.message, link.url)
        }
        _ => return None,
    };
    Some(Text::literal(msg))
}

#[mod_api::horizon_mod]
impl Hooks for Livingthings {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let nest = r.block_key(rules::OSTRICH_NEST_BLOCK);
        r.block_part(nest, OstrichNestPart(self.s.clone()));
        *game::lock(&self.s.keys) = CachedKeys {
            jungle_leaves: Some(r.block_key("minecraft:jungle_leaves")),
            shears: Some(r.item_key("minecraft:shears")),
            banana: Some(r.item_key(rules::BANANA_ITEM)),
        };
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        for spawn in self.s.drain_spawns() {
            let mut nbt = Compound::new();
            if spawn.baby {
                nbt.insert("Age".into(), Tag::Int(-24000));
            }
            let _ = game::summon(host, &spawn.dimension, &spawn.kind, spawn.at, nbt);
        }
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let click = event.click;
        let dim = host.dimension();
        let Some(level) = host.level(dim) else {
            return Flow::Continue;
        };
        let Some(block_key) = level.block(&*host, click.pos) else {
            return Flow::Continue;
        };
        if game::block_id(&*host, block_key) != rules::OSTRICH_NEST_BLOCK {
            return Flow::Continue;
        }

        let egg_prop = level.block_property(&*host, click.pos, "egg");
        let hatch_prop = level.block_property(&*host, click.pos, "hatch");
        let state = rules::NestState::from_props(egg_prop.as_deref(), hatch_prop.as_deref());
        let held = click.stack.map(|s| game::item_id(&*host, s));

        match rules::nest_interact(state, held.as_deref()) {
            rules::NestInteract::ShowGuide => {
                if click.hand == Hand::Main
                    && let Some(entry) = rules::lexicon_entry(rules::OSTRICH_NEST_BLOCK)
                {
                    game::tell(host, click.player, entry);
                }
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            }
            rules::NestInteract::InsertEgg => {
                if game::consume_one(host, click.player, click.hand) {
                    let _ = host.set_block_property(click.pos, "egg", "true");
                    let _ = host.set_block_property(click.pos, "hatch", "0");
                    *event.cancellation_result = InteractionResult::Success;
                    return Flow::Cancel;
                }
                Flow::Continue
            }
            rules::NestInteract::RemoveEgg => {
                let _ = host.set_block_property(click.pos, "egg", "false");
                let _ = host.set_block_property(click.pos, "hatch", "0");
                if let Some(egg) = game::make_stack(&*host, rules::OSTRICH_EGG_ITEM, 1) {
                    game::give_or_drop(host, click.player, egg, click.pos);
                }
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            }
            rules::NestInteract::Pass => Flow::Continue,
        }
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        if game::item_id(&*host, event.click.stack) == rules::LEXICON_ITEM {
            if event.click.hand == Hand::Main {
                game::tell(host, event.click.player, rules::lexicon_overview());
            }
            *event.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let held = event.stack.map(|s| game::item_id(&*host, s));
        if held.as_deref() != Some(rules::LEXICON_ITEM) {
            return None;
        }
        let entry = rules::lexicon_entry(event.kind)?;
        if let Some(player) = host.players().acting_player() {
            let _ = player.tell(host, Text::literal(entry));
        }
        Some(InteractionResult::Success)
    }

    fn block_drops(&self, _level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        // Matches BlockEvents.onBlockBreak: survival player breaks #livingthings:drops_bananas
        // (minecraft:jungle_leaves) without Shears or Silk Touch -> 45% banana drop.
        if event.breaker.is_none() {
            return Flow::Continue;
        }
        let keys = self.s.cached_keys();
        let drops_bananas = keys.jungle_leaves == Some(event.state.block());
        if !drops_bananas {
            return Flow::Continue;
        }
        let is_shears = event
            .tool
            .is_some_and(|t| keys.shears == Some(t.item()));
        let has_silk_touch = event
            .tool
            .is_some_and(|t| game::has_enchantment(t, "minecraft:silk_touch"));
        let roll = self.s.next_unit();
        if rules::should_drop_banana(drops_bananas, false, has_silk_touch, is_shears, roll)
            && let Some(banana_key) = keys.banana
            && let Some(banana_stack) = ItemStack::new(banana_key, 1)
        {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            event.drops.push(game::block_item_drop(banana_stack, pos));
        }
        Flow::Continue
    }

    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        // Only player placements (matches BlockEvents.onBlockPlace).
        if event.placer.is_none() {
            return Flow::Continue;
        }
        let placed_name = game::block_id(&*host, event.state.block());
        if placed_name != "minecraft:jack_o_lantern" && placed_name != "minecraft:dragon_egg" {
            return Flow::Continue;
        }
        let dim = host.dimension().to_string();
        let Some(level) = host.level(&dim) else {
            return Flow::Continue;
        };
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let below1_pos = [pos[0], pos[1] - 1, pos[2]];
        let below2_pos = [pos[0], pos[1] - 2, pos[2]];
        let below1_name = level
            .block(&*host, below1_pos)
            .map(|k| game::block_id(&*host, k))
            .unwrap_or_default();
        let below2_name = level
            .block(&*host, below2_pos)
            .map(|k| game::block_id(&*host, k))
            .unwrap_or_default();

        // Ritual 1: Ancient Blaze (Jack o'Lantern atop 2 Glowstone blocks).
        if rules::is_ancient_blaze_ritual(&placed_name, &below1_name, &below2_name) {
            if let Some(air) = host.block_state_id("minecraft:air") {
                let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
                let _ = level.set_block(host, pos, air, flags);
                let _ = level.set_block(host, below1_pos, air, flags);
                let _ = level.set_block(host, below2_pos, air, flags);
            }
            let at = [
                f64::from(pos[0]) + 0.5,
                f64::from(below2_pos[1]) + 0.2,
                f64::from(pos[2]) + 0.5,
            ];
            let mut nbt = Compound::new();
            nbt.insert("InvulnerableTime".into(), Tag::Int(rules::ANCIENT_BLAZE_CHARGING_TICKS));
            let _ = game::summon(host, &dim, rules::ANCIENT_BLAZE_ENTITY, at, nbt);
            return Flow::Continue;
        }

        // Ritual 2: Baby Ender Dragon (Dragon Egg atop vertical Purpur Pillar under open sky).
        let below1_axis = level.block_property(&*host, below1_pos, "axis");
        let has_ceiling = rules::dimension_has_ceiling(&dim);
        if rules::is_baby_ender_dragon_ritual(
            &placed_name,
            &below1_name,
            below1_axis.as_deref(),
            has_ceiling,
        ) {
            if let Some(air) = host.block_state_id("minecraft:air") {
                let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
                let _ = level.set_block(host, pos, air, flags);
            }
            for bolt_at in rules::dragon_ritual_lightning_ring(pos) {
                let _ = game::summon(host, &dim, "minecraft:lightning_bolt", bolt_at, Compound::new());
            }
            let at = [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 0.1,
                f64::from(pos[2]) + 0.5,
            ];
            let _ = game::summon(host, &dim, rules::BABY_ENDER_DRAGON_ENTITY, at, Compound::new());
        }
        Flow::Continue
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(event.command) {
            Some(line) => {
                let _ = host.commands().feedback(line);
                Flow::Cancel
            }
            None => Flow::Continue,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_cmd(literals: &[&str], args: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("livingthings", Box::new(Livingthings::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut reg_ev = RegisterCommandsEvent { commands: &mut cmds };
            let m = Livingthings::default();
            m.register_commands(&mut host, &mut reg_ev);
            assert_eq!(cmds.len(), COMMANDS.len());
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn command_dispatch_returns_clean_room_info_and_links() {
        let list = make_cmd(&["livingthings", "list"], vec![]);
        let list_txt = run_command(&list).expect("list command handled").plain();
        assert!(list_txt.contains("20"));
        assert!(list_txt.contains("ostrich"));
        assert!(list_txt.contains("ancient_blaze"));

        let ritual = make_cmd(&["livingthings", "ritual"], vec![]);
        let ritual_txt = run_command(&ritual).expect("ritual handled").plain();
        assert!(ritual_txt.contains("Glowstone"));
        assert!(ritual_txt.contains("Purpur Pillar"));

        let gh = make_cmd(&["livingthings", "github"], vec![]);
        let gh_txt = run_command(&gh).expect("github handled").plain();
        assert!(gh_txt.contains("https://github.com/tristankechlo/LivingThings"));

        let info = make_cmd(
            &["livingthings", "info"],
            vec![CommandArgument::new(
                "target".into(),
                CommandArgumentValue::Id(
                    Identifier::from_parts("livingthings", "ancient_blaze").unwrap(),
                ),
            )],
        );
        let info_txt = run_command(&info).expect("info handled").plain();
        assert!(info_txt.contains("250 HP"));
        assert!(info_txt.contains("Ancient Helmet"));

        let unknown = make_cmd(
            &["livingthings", "info"],
            vec![CommandArgument::new(
                "target".into(),
                CommandArgumentValue::Id(Identifier::from_parts("minecraft", "cow").unwrap()),
            )],
        );
        let unknown_txt = run_command(&unknown).expect("unknown handled").plain();
        assert!(unknown_txt.contains("Unknown Living Things entry"));

        let foreign = make_cmd(&["other"], vec![]);
        assert!(run_command(&foreign).is_none());
    }

    #[test]
    fn state_queue_and_rng_are_deterministic() {
        let s1 = State::default();
        let s2 = State::default();
        assert_eq!(s1.next_unit().to_bits(), s2.next_unit().to_bits());
        assert_eq!(s1.next_mod(175), s2.next_mod(175));

        s1.queue_spawn(QueuedSpawn {
            dimension: "minecraft:overworld".into(),
            kind: rules::OSTRICH_ENTITY.into(),
            at: [0.5, 64.5, 0.5],
            baby: true,
        });
        let drained = s1.drain_spawns();
        assert_eq!(drained.len(), 1);
        assert!(drained[0].baby);
        assert!(s1.drain_spawns().is_empty());
    }
}
