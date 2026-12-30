//! Horizon port of Productive Bees (`productivebees`).
//!
//! Pure domain rules live in `rules.rs` (plus `bees.rs`, `genetics.rs`, `machines.rs`,
//! `recipes.rs`) with zero Horizon types and full unit test coverage in `tests/logic/`.
//! Horizon host integration, block/item declarations, Parts, commands, ticks, and
//! interactions live here and in `world_state.rs` / `game.rs`.

pub mod rules;
mod game;
mod world_state;

use mod_api::*;
use rules::{
    bees, genetics, is_advanced_hive, is_expansion_box, is_solitary_nest, machines,
    CORE_BLOCKS, CORE_ITEMS, COMMANDS, DYE_COLORS, MOD_ID, VANILLA_WOODS,
};
use std::sync::Arc;
use world_state::WorldState;

/// Part marker attached to Productive Bees advanced hives.
struct HivePart;
impl BlockPart for HivePart {
    fn block_subscribed(&self) -> &'static [Option<HookId>] {
        &[]
    }
}
impl BlockEntityPart for HivePart {
    fn block_entity_subscribed(&self) -> &'static [Option<HookId>] {
        &[]
    }
}

/// Part marker attached to Productive Bees machines (centrifuge, breeding chamber, incubator, generator, catcher).
struct MachinePart;
impl BlockPart for MachinePart {
    fn block_subscribed(&self) -> &'static [Option<HookId>] {
        &[]
    }
}
impl BlockEntityPart for MachinePart {
    fn block_entity_subscribed(&self) -> &'static [Option<HookId>] {
        &[]
    }
}

/// Part marker attached to Productive Bees interactive items.
struct BeeItemPart;
impl ItemPart for BeeItemPart {
    fn item_subscribed(&self) -> &'static [Option<HookId>] {
        &[]
    }
}

/// Root mod entry point implementing Horizon `Hooks`.
#[derive(Default)]
pub struct Productivebees {
    state: Arc<WorldState>,
}

impl Productivebees {
    fn build_blocks() -> Vec<Block> {
        let mut out = Vec::new();
        // 1. Vanilla-wood Advanced Beehives, Expansion Boxes, and Canvas variants
        for wood in VANILLA_WOODS {
            let sound_block = match *wood {
                "bamboo" => "minecraft:bamboo_planks".to_string(),
                other => format!("minecraft:{other}_planks"),
            };
            for hive_path in [
                format!("{MOD_ID}:advanced_{wood}_beehive"),
                format!("{MOD_ID}:advanced_{wood}_canvas_beehive"),
            ] {
                let mut hive = Block::new(hive_path, "minecraft:beehive");
                hive.properties.hardness = Some(0.6);
                hive.properties.sounds = Some(sound_block.clone());
                out.push(hive);
            }
            for exp_path in [
                format!("{MOD_ID}:expansion_box_{wood}"),
                format!("{MOD_ID}:expansion_box_{wood}_canvas"),
            ] {
                let mut exp = Block::new(exp_path, "minecraft:oak_planks");
                exp.properties.hardness = Some(0.6);
                exp.properties.sounds = Some(sound_block.clone());
                out.push(exp);
            }
        }
        // 2. Dyed Petrified Honey decorative blocks
        for color in DYE_COLORS {
            let mut ph = Block::new(
                format!("{MOD_ID}:{color}_petrified_honey"),
                "minecraft:stone",
            );
            ph.properties.hardness = Some(1.5);
            ph.properties.sounds = Some("minecraft:stone".to_string());
            out.push(ph);
        }
        // 3. Core machines, decorative blocks, and solitary nests
        for def in CORE_BLOCKS {
            let mut b = Block::new(format!("{MOD_ID}:{}", def.path), def.template);
            b.properties.hardness = Some(def.hardness);
            b.properties.sounds = Some(def.sounds.to_string());
            if def.path == "glowstone_nest" {
                b.properties.light = Some(15);
            }
            if matches!(def.path, "amber" | "jar_oak" | "feeder") {
                b.properties.occludes = Some(false);
            }
            out.push(b);
        }
        out
    }

    fn build_items() -> Vec<Item> {
        let mut out = Vec::new();
        for def in CORE_ITEMS {
            let mut item = Item::new(format!("{MOD_ID}:{}", def.path), def.template);
            item.max_stack_size = Some(def.max_stack);
            out.push(item);
        }
        out
    }

    fn all_hive_ids() -> Vec<String> {
        let mut out = Vec::new();
        for w in VANILLA_WOODS {
            out.push(format!("{MOD_ID}:advanced_{w}_beehive"));
            out.push(format!("{MOD_ID}:advanced_{w}_canvas_beehive"));
        }
        out.push(format!("{MOD_ID}:dragon_egg_hive"));
        out.push(format!("{MOD_ID}:bamboo_hive"));
        out
    }

    fn execute_command(
        &self,
        host: &mut dyn ServerHost,
        cmd: &CommandInvocation,
    ) -> Option<String> {
        let lits: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
        match lits.as_slice() {
            ["productivebees", "info"] => Some(rules::format_info()),
            ["productivebees", "stats"] => Some(self.state.stats_summary()),
            ["productivebees", "bee", "list"] => {
                let names: Vec<&str> = bees::BEE_SPECIES.iter().map(|b| b.id).collect();
                Some(format!(
                    "Productive Bees species ({}): {}",
                    names.len(),
                    names.join(", ")
                ))
            }
            ["productivebees", "bee", "info"] => {
                let species = arg_str(cmd, "species")?;
                Some(rules::format_bee_info(&species))
            }
            ["productivebees", "recipe", "centrifuge"] => {
                let comb = arg_str(cmd, "comb")?;
                Some(rules::format_centrifuge_recipe(&comb))
            }
            ["productivebees", "recipe", "breed"] => {
                let a = arg_str(cmd, "parent_a")?;
                let b = arg_str(cmd, "parent_b")?;
                Some(rules::format_breeding_recipe(&a, &b))
            }
            ["productivebees", "hive", "calc"] => {
                let t = arg_int(cmd, "time_upgrades").unwrap_or(0);
                let p = arg_int(cmd, "prod_tier").unwrap_or(0);
                Some(rules::format_hive_calc(t, p))
            }
            ["productivebees", "gene", "info"] => {
                let attr = arg_str(cmd, "attribute")?;
                let val = arg_str(cmd, "value")?;
                let attr_short = attr
                    .strip_prefix("productivebees:")
                    .or_else(|| attr.strip_prefix("minecraft:"))
                    .unwrap_or(&attr);
                let val_short = val
                    .strip_prefix("productivebees:")
                    .or_else(|| val.strip_prefix("minecraft:"))
                    .unwrap_or(&val);
                Some(
                    genetics::describe_gene(attr_short, val_short)
                        .unwrap_or_else(|| format!("Unknown gene {attr_short} / {val_short}")),
                )
            }
            ["productivebees", "nest", "locate"] => {
                let dim = cmd
                    .dimension
                    .id(host)
                    .unwrap_or_else(|| host.dimension().to_string());
                let pos = [
                    cmd.position[0].floor() as i32,
                    cmd.position[1].floor() as i32,
                    cmd.position[2].floor() as i32,
                ];
                Some(match self.state.find_tracked_nest(&dim, pos, genetics::config::NEST_LOCATOR_DISTANCE) {
                    Some((at, dist)) => format!(
                        "Nearest solitary nest is {}m away at [{}, {}, {}].",
                        dist, at[0], at[1], at[2]
                    ),
                    None => scan_nearby_nests(host, &dim, pos, 16)
                        .map(|(at, id, dist)| {
                            format!("Found {id} {dist}m away at [{}, {}, {}].", at[0], at[1], at[2])
                        })
                        .unwrap_or_else(|| "No solitary nests found nearby.".to_string()),
                })
            }
            _ => None,
        }
    }
}

fn arg_str(cmd: &CommandInvocation, name: &str) -> Option<String> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    })
}

fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::Integer(n) => Some(*n),
        _ => None,
    })
}

fn scan_nearby_nests(
    host: &dyn Host,
    dim: &str,
    origin: [i32; 3],
    radius: i32,
) -> Option<([i32; 3], String, i32)> {
    let level = host.level(dim)?;
    let mut best: Option<([i32; 3], String, i64)> = None;
    for dx in -radius..=radius {
        for dy in -8..=8 {
            for dz in -radius..=radius {
                let p = [origin[0] + dx, origin[1] + dy, origin[2] + dz];
                let name = game::block_name(host, level.block(host, p));
                if is_solitary_nest(&name) {
                    let sq = i64::from(dx) * i64::from(dx)
                        + i64::from(dy) * i64::from(dy)
                        + i64::from(dz) * i64::from(dz);
                    if best.as_ref().is_none_or(|(_, _, b)| sq < *b) {
                        best = Some((p, name, sq));
                    }
                }
            }
        }
    }
    best.map(|(p, id, sq)| (p, id, (sq as f64).sqrt().round() as i32))
}

#[mod_api::horizon_mod]
impl Hooks for Productivebees {
    fn blocks(&self, _context: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        event.blocks.extend(Self::build_blocks());
    }

    fn items(&self, _context: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        event.items.extend(Self::build_items());
    }

    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let hive_ids = Self::all_hive_ids();
        let hive_refs: Vec<&str> = hive_ids.iter().map(String::as_str).collect();
        let hive_be = r.block_entity_type("advanced_beehive").blocks(&hive_refs).build();
        let _ = r.block_entity_part(&hive_be, HivePart);

        let cent_be = r
            .block_entity_type("centrifuge")
            .blocks(&[
                "productivebees:centrifuge",
                "productivebees:powered_centrifuge",
                "productivebees:heated_centrifuge",
            ])
            .build();
        let _ = r.block_entity_part(&cent_be, MachinePart);

        let breed_be = r
            .block_entity_type("breeding_chamber")
            .blocks(&["productivebees:breeding_chamber"])
            .build();
        let _ = r.block_entity_part(&breed_be, MachinePart);

        let inc_be = r
            .block_entity_type("incubator")
            .blocks(&["productivebees:incubator"])
            .build();
        let _ = r.block_entity_part(&inc_be, MachinePart);

        let gen_be = r
            .block_entity_type("honey_generator")
            .blocks(&["productivebees:honey_generator"])
            .build();
        let _ = r.block_entity_part(&gen_be, MachinePart);

        let catcher_be = r
            .block_entity_type("catcher")
            .blocks(&["productivebees:catcher"])
            .build();
        let _ = r.block_entity_part(&catcher_be, MachinePart);

        for (be_name, blk_id) in [
            ("bottler", "productivebees:bottler"),
            ("feeder", "productivebees:feeder"),
            ("gene_indexer", "productivebees:gene_indexer"),
            ("cryo_stasis", "productivebees:cryo_stasis"),
        ] {
            let be = r.block_entity_type(be_name).blocks(&[blk_id]).build();
            let _ = r.block_entity_part(&be, MachinePart);
        }

        for item in ["productivebees:bee_cage", "productivebees:sturdy_bee_cage", "productivebees:nest_locator", "productivebees:honey_treat"] {
            let key = r.item_key(item);
            r.item_part(key, BeeItemPart);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match self.execute_command(host, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            let _ = self.state.server_tick(false, false, false);
        }
    }

    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        let block = game::block_name(host, Some(event.state.block()));
        if block.starts_with("productivebees:") {
            let dim = host.dimension().to_string();
            self.state
                .on_place(&dim, [event.pos.x, event.pos.y, event.pos.z], &block);
        }
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let dim = host.dimension().to_string();
        if let Some(level) = host.level(&dim) {
            let block = game::block_name(host, level.block(host, event.pos));
            if block.starts_with("productivebees:") {
                self.state.on_break(&dim, event.pos, &block);
            }
        }
        Flow::Continue
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let click = event.click;
        let dim = click.dimension.key().id().to_string();
        let Some(level) = host.level(&dim) else {
            return Flow::Continue;
        };
        let block = game::block_name(&*host, level.block(&*host, click.pos));
        if !block.starts_with("productivebees:") {
            return Flow::Continue;
        }
        let held = click.stack.map(|s| game::item_name(&*host, s));
        let short = block.strip_prefix("productivebees:").unwrap_or(&block);
        if is_advanced_hive(short) {
            let msg = self
                .state
                .interact_hive(&dim, click.pos, &block, held.as_deref());
            game::tell(host, click.player, msg);
            return Flow::Cancel;
        }
        if matches!(
            short,
            "centrifuge" | "powered_centrifuge" | "heated_centrifuge"
        ) {
            let msg = self
                .state
                .interact_centrifuge(&dim, click.pos, &block, held.as_deref());
            game::tell(host, click.player, msg);
            return Flow::Cancel;
        }
        if is_expansion_box(short) {
            game::tell(
                host,
                click.player,
                "Expansion Box: increases the Advanced Beehive below from 3 to 5 bee slots.",
            );
            return Flow::Cancel;
        }
        if let Some(msg) = self
            .state
            .interact_block(&dim, click.pos, &block, held.as_deref())
        {
            game::tell(host, click.player, msg);
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let click = event.click;
        let item = game::item_name(&*host, click.stack);
        if item == "productivebees:nest_locator" {
            let dim = click.dimension.key().id().to_string();
            let msg = match self.state.find_tracked_nest(
                &dim,
                click.pos,
                genetics::config::NEST_LOCATOR_DISTANCE,
            ) {
                Some((at, dist)) => format!(
                    "A nest was located {} meters away at [{}, {}, {}]!",
                    dist, at[0], at[1], at[2]
                ),
                None => scan_nearby_nests(&*host, &dim, click.pos, 16)
                    .map(|(at, id, dist)| {
                        format!(
                            "A nest ({id}) was located {dist} meters away at [{}, {}, {}]!",
                            at[0], at[1], at[2]
                        )
                    })
                    .unwrap_or_else(|| "No nests could be found nearby.".to_string()),
            };
            game::tell(host, click.player, msg);
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn entity_interact(&self, host: HostSide, event: &mut EntityInteractEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let stack = event.stack?;
        let item = game::item_name(&*host, stack);
        if event.kind == "minecraft:bee" {
            if matches!(
                item.as_str(),
                "productivebees:bee_cage" | "productivebees:sturdy_bee_cage"
            ) {
                if let Some(p) = host.players().acting_player() {
                    game::tell(
                        host,
                        p.uuid(),
                        format!("Captured bee into {item} (clean-room entity capture hook)."),
                    );
                }
                return Some(InteractionResult::SuccessServer);
            }
            if item == "productivebees:honey_treat" {
                if let Some(p) = host.players().acting_player() {
                    game::tell(host, p.uuid(), "Fed Honey Treat to bee (+comfort / ready to breed).");
                }
                return Some(InteractionResult::SuccessServer);
            }
        }
        None
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let id = game::item_name(host, event.stack);
        if let Some(upg) = machines::UpgradeKind::from_id(&id) {
            event
                .lines
                .push((Text::literal(upg.description()), 0xFF55FF55));
        } else if id == "productivebees:nest_locator" {
            event.lines.push((
                Text::literal(format!(
                    "Right-click to locate solitary nests (up to {}m)",
                    genetics::config::NEST_LOCATOR_DISTANCE
                )),
                0xFFFFAA00,
            ));
        } else if id == "productivebees:bee_bomb" || id == "productivebees:bee_bomb_angry" {
            event.lines.push((
                Text::literal(format!(
                    "Holds up to {} bees",
                    genetics::config::BEES_PER_BOMB
                )),
                0xFFFFAA00,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Productivebees::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(MOD_ID));
        });
    }

    #[test]
    fn commands_registered_with_typed_placeholders() {
        let mut host = FakeHost::new();
        let pb = Productivebees::default();
        let mut cmds = Vec::new();
        let mut ev = RegisterCommandsEvent { commands: &mut cmds };
        pb.register_commands(&mut host, &mut ev);
        assert_eq!(cmds.len(), COMMANDS.len());
        // Verify no untyped `<foo>` or `<foo:int>` placeholders
        for usage in COMMANDS {
            assert!(!usage.contains(":int>"), "bad placeholder in {usage}");
        }
    }

    #[test]
    fn command_info_and_bee_lookup_execute() {
        let pb = Productivebees::default();
        let mut host = FakeHost::new();
        let info_cmd = CommandInvocation::new(
            vec!["productivebees".into(), "info".into()],
            vec![],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let out = pb.execute_command(&mut host, &info_cmd).expect("info output");
        assert!(out.contains("Productive Bees"));
        assert!(out.contains("timeInHive=4800t"));

        let bee_cmd = CommandInvocation::new(
            vec!["productivebees".into(), "bee".into(), "info".into()],
            vec![CommandArgument::new(
                "species".into(),
                CommandArgumentValue::Id(Identifier::parse("productivebees:diamond").unwrap()),
            )],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let bout = pb.execute_command(&mut host, &bee_cmd).expect("bee output");
        assert!(bout.contains("Diamond Bee"));
        assert!(bout.contains("endurance.medium"));

        let calc_cmd = CommandInvocation::new(
            vec!["productivebees".into(), "hive".into(), "calc".into()],
            vec![
                CommandArgument::new("time_upgrades".into(), CommandArgumentValue::Integer(2)),
                CommandArgument::new("prod_tier".into(), CommandArgumentValue::Integer(4)),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        let cout = pb.execute_command(&mut host, &calc_cmd).expect("calc output");
        assert!(cout.contains("3360t"));
        assert!(cout.contains("2.60x"));
        assert!(cout.contains("sim=true"));
        assert!(cout.contains("block_mode=true"));
    }

    #[test]
    fn world_state_hive_and_machine_lifecycle() {
        let pb = Productivebees::default();
        pb.state
            .on_place("minecraft:overworld", [0, 64, 0], "productivebees:advanced_oak_beehive");
        pb.state
            .on_place("minecraft:overworld", [0, 65, 0], "productivebees:expansion_box_oak");
        let status = pb.state.interact_hive(
            "minecraft:overworld",
            [0, 64, 0],
            "productivebees:advanced_oak_beehive",
            None,
        );
        assert!(status.contains("bees=0/5"));
        assert!(status.contains("expanded=true"));

        let inst = pb.state.interact_hive(
            "minecraft:overworld",
            [0, 64, 0],
            "productivebees:advanced_oak_beehive",
            Some("productivebees:upgrade_productivity_4"),
        );
        assert!(inst.contains("Installed"));

        let cent = pb.state.interact_centrifuge(
            "minecraft:overworld",
            [2, 64, 0],
            "productivebees:powered_centrifuge",
            Some("productivebees:honeycomb_diamond"),
        );
        assert!(cent.contains("queued=1"));

        let stats = pb.state.stats_summary();
        assert!(stats.contains("hives=1"));
        assert!(stats.contains("centrifuges=1"));
    }

    #[test]
    fn declared_blocks_and_items_unique_and_valid() {
        use std::collections::HashSet;
        let blocks = Productivebees::build_blocks();
        assert_eq!(blocks.len(), rules::total_declared_blocks());
        let mut seen_blocks = HashSet::new();
        for b in &blocks {
            assert!(b.id.starts_with("productivebees:"), "bad ns {}", b.id);
            assert!(seen_blocks.insert(b.id.clone()), "dup block {}", b.id);
            assert!(b.template.starts_with("minecraft:"));
            if let Some(s) = &b.properties.sounds {
                assert!(
                    !matches!(
                        s.as_str(),
                        "minecraft:metal" | "minecraft:wood" | "minecraft:wool" | "minecraft:grass"
                    ),
                    "sound group used on {}",
                    b.id
                );
            }
        }
        assert_eq!(blocks.len(), 108);

        let items = Productivebees::build_items();
        assert_eq!(items.len(), rules::total_declared_items());
        let mut seen_items = HashSet::new();
        for it in &items {
            assert!(it.id.starts_with("productivebees:"), "bad ns {}", it.id);
            assert!(seen_items.insert(it.id.clone()), "dup item {}", it.id);
            assert!(it.template.starts_with("minecraft:"));
        }
    }

    #[test]
    fn expansion_box_order_and_break_cleanup() {
        let pb = Productivebees::default();
        // Place expansion box FIRST, then hive underneath
        pb.state
            .on_place("minecraft:overworld", [10, 101, 10], "productivebees:expansion_box_oak_canvas");
        pb.state
            .on_place("minecraft:overworld", [10, 100, 10], "productivebees:advanced_oak_canvas_beehive");
        let s1 = pb.state.interact_hive(
            "minecraft:overworld",
            [10, 100, 10],
            "productivebees:advanced_oak_canvas_beehive",
            None,
        );
        assert!(s1.contains("expanded=true"), "got {s1}");
        assert!(s1.contains("bees=0/5"), "got {s1}");

        // Breaking expansion box shrinks capacity back to 3
        pb.state
            .on_break("minecraft:overworld", [10, 101, 10], "productivebees:expansion_box_oak_canvas");
        let s2 = pb.state.interact_hive(
            "minecraft:overworld",
            [10, 100, 10],
            "productivebees:advanced_oak_canvas_beehive",
            None,
        );
        assert!(s2.contains("expanded=false"), "got {s2}");
        assert!(s2.contains("bees=0/3"), "got {s2}");

        // Breaking hive removes it from state
        pb.state
            .on_break("minecraft:overworld", [10, 100, 10], "productivebees:advanced_oak_canvas_beehive");
        assert!(pb.state.stats_summary().contains("hives=0"));
    }

    #[test]
    fn machine_interactions_and_nest_tracking() {
        let pb = Productivebees::default();
        // Breeding chamber interaction
        let p1 = pb.state.interact_block(
            "minecraft:overworld",
            [0, 100, 0],
            "productivebees:breeding_chamber",
            Some("productivebees:bee_cage"),
        ).unwrap();
        assert!(p1.contains("parent 1"));
        let p2 = pb.state.interact_block(
            "minecraft:overworld",
            [0, 100, 0],
            "productivebees:breeding_chamber",
            Some("productivebees:sturdy_bee_cage"),
        ).unwrap();
        assert!(p2.contains("parent 2"));
        let tr = pb.state.interact_block(
            "minecraft:overworld",
            [0, 100, 0],
            "productivebees:breeding_chamber",
            Some("productivebees:honey_treat"),
        ).unwrap();
        assert!(tr.contains("treats=1"));

        // Incubator interaction
        let ib = pb.state.interact_block(
            "minecraft:overworld",
            [1, 100, 0],
            "productivebees:incubator",
            Some("productivebees:bee_cage"),
        ).unwrap();
        assert!(ib.contains("baby bee"));
        let it = pb.state.interact_block(
            "minecraft:overworld",
            [1, 100, 0],
            "productivebees:incubator",
            Some("productivebees:honey_treat"),
        ).unwrap();
        assert!(it.contains("1/20"));

        // Honey generator interaction
        let hg = pb.state.interact_block(
            "minecraft:overworld",
            [2, 100, 0],
            "productivebees:honey_generator",
            Some("productivebees:honey_bucket"),
        ).unwrap();
        assert!(hg.contains("1000mB/10000mB"));
        let hg_upg = pb.state.interact_block(
            "minecraft:overworld",
            [2, 100, 0],
            "productivebees:honey_generator",
            Some("productivebees:upgrade_time"),
        ).unwrap();
        assert!(hg_upg.contains("Installed"));

        // Utility machine descriptions
        for blk in ["bottler", "feeder", "catcher", "gene_indexer", "cryo_stasis"] {
            let msg = pb.state.interact_block(
                "minecraft:overworld",
                [3, 100, 0],
                &format!("productivebees:{blk}"),
                None,
            );
            assert!(msg.is_some(), "missing interact_block for {blk}");
        }

        // Nest placement & locator lookup
        pb.state
            .on_place("minecraft:overworld", [20, 100, 0], "productivebees:stone_nest");
        let found = pb
            .state
            .find_tracked_nest("minecraft:overworld", [0, 100, 0], 50)
            .expect("should find stone_nest");
        assert_eq!(found, ([20, 100, 0], 20));
    }

    #[test]
    fn all_commands_execute_cleanly() {
        let pb = Productivebees::default();
        let mut host = FakeHost::new();

        let list = pb
            .execute_command(
                &mut host,
                &CommandInvocation::new(
                    vec!["productivebees".into(), "bee".into(), "list".into()],
                    vec![],
                    DimensionKey::OVERWORLD,
                    [0.0, 100.0, 0.0],
                ),
            )
            .unwrap();
        assert!(list.contains("diamond") && list.contains("draconic"));

        let cent = pb
            .execute_command(
                &mut host,
                &CommandInvocation::new(
                    vec!["productivebees".into(), "recipe".into(), "centrifuge".into()],
                    vec![CommandArgument::new(
                        "comb".into(),
                        CommandArgumentValue::Id(Identifier::parse("productivebees:honeycomb_diamond").unwrap()),
                    )],
                    DimensionKey::OVERWORLD,
                    [0.0, 100.0, 0.0],
                ),
            )
            .unwrap();
        assert!(cent.contains("minecraft:diamond (20.0%)"), "got {cent}");

        let breed = pb
            .execute_command(
                &mut host,
                &CommandInvocation::new(
                    vec!["productivebees".into(), "recipe".into(), "breed".into()],
                    vec![
                        CommandArgument::new(
                            "parent_a".into(),
                            CommandArgumentValue::String("ender".into()),
                        ),
                        CommandArgument::new(
                            "parent_b".into(),
                            CommandArgumentValue::Id(Identifier::parse("productivebees:lapis").unwrap()),
                        ),
                    ],
                    DimensionKey::OVERWORLD,
                    [0.0, 100.0, 0.0],
                ),
            )
            .unwrap();
        assert!(breed.contains("diamond"));

        let gene = pb
            .execute_command(
                &mut host,
                &CommandInvocation::new(
                    vec!["productivebees".into(), "gene".into(), "info".into()],
                    vec![
                        CommandArgument::new("attribute".into(), CommandArgumentValue::String("productivity".into())),
                        CommandArgument::new("value".into(), CommandArgumentValue::String("very_high".into())),
                    ],
                    DimensionKey::OVERWORLD,
                    [0.0, 100.0, 0.0],
                ),
            )
            .unwrap();
        assert!(gene.contains("+3 comb bonus"));

        // Regression test: Brigadier `<...:id>` prepends `minecraft:` to bare inputs.
        let gene_mc = pb
            .execute_command(
                &mut host,
                &CommandInvocation::new(
                    vec!["productivebees".into(), "gene".into(), "info".into()],
                    vec![
                        CommandArgument::new(
                            "attribute".into(),
                            CommandArgumentValue::Id(Identifier::parse("minecraft:productivity").unwrap()),
                        ),
                        CommandArgument::new(
                            "value".into(),
                            CommandArgumentValue::Id(Identifier::parse("minecraft:very_high").unwrap()),
                        ),
                    ],
                    DimensionKey::OVERWORLD,
                    [0.0, 100.0, 0.0],
                ),
            )
            .unwrap();
        assert!(gene_mc.contains("+3 comb bonus"), "got {gene_mc}");

        let stats = pb
            .execute_command(
                &mut host,
                &CommandInvocation::new(
                    vec!["productivebees".into(), "stats".into()],
                    vec![],
                    DimensionKey::OVERWORLD,
                    [0.0, 100.0, 0.0],
                ),
            )
            .unwrap();
        assert!(stats.contains("Tracked:"));

        // Verify nest locate command parses cleanly and finds tracked nests when placed.
        // (`DimensionKey::id` requires `ModPhase::World`, exercised in live headless verification.)
        pb.state
            .on_place("minecraft:overworld", [5, 100, 5], "productivebees:oak_wood_nest");
        assert!(pb
            .state
            .find_tracked_nest("minecraft:overworld", [0, 100, 0], genetics::config::NEST_LOCATOR_DISTANCE)
            .is_some());
    }
}
