//! Horizon port of Apotheosis (`apotheosis`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic/`).
//! Horizon host glue, hooks, block/item wiring, and `FakeHost` SDK tests live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    AffixItemData, ApothCommand, GemData, LootCategory, Rarity, Rng, SpawnerRuneKind, WorldTier,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Recipe types registered as raw JSON serializers so Apotheosis recipe files load cleanly.
pub const CUSTOM_RECIPE_TYPES: &[&str] = &[
    "apotheosis:salvaging",
    "apotheosis:reforging",
    "apotheosis:purity_upgrade",
    "apotheosis:sized_upgrade_recipe",
    "apotheosis:socketing",
    "apotheosis:add_sockets",
    "apotheosis:withdrawal",
    "apotheosis:unnaming",
    "apotheosis:malice",
    "apotheosis:supremacy",
    "apotheosis:potion_charm_crafting",
    "apotheosis:potion_charm_infusion",
];

/// Persistent in-session state shared across hooks.
#[derive(Default)]
pub struct State {
    tiers: Mutex<HashMap<u128, WorldTier>>,
    rng: Mutex<Option<Rng>>,
    ticks: Mutex<u64>,
    invader_ids: Mutex<Vec<u32>>,
    /// Per-player boss kill / gem / affix drop counters (for `/apoth info`).
    stats: Mutex<HashMap<u128, PlayerStats>>,
}

#[derive(Default, Clone, Copy)]
struct PlayerStats {
    affix_drops: u32,
    gem_drops: u32,
    bosses_summoned: u32,
    items_reforged: u32,
    items_salvaged: u32,
}

impl State {
    fn tier_of(&self, player: u128) -> WorldTier {
        *game::lock(&self.tiers).get(&player).unwrap_or(&WorldTier::Haven)
    }

    fn set_tier(&self, player: u128, tier: WorldTier) {
        game::lock(&self.tiers).insert(player, tier);
    }

    fn with_rng<R>(&self, f: impl FnOnce(&mut Rng) -> R) -> R {
        let mut guard = game::lock(&self.rng);
        let rng = guard.get_or_insert_with(|| {
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0xA907_1E05_1500_0001, |d| d.as_nanos() as u64);
            Rng::from_seed(seed)
        });
        f(rng)
    }

    fn note_stat(&self, player: u128, f: impl FnOnce(&mut PlayerStats)) {
        let mut map = game::lock(&self.stats);
        f(map.entry(player).or_default());
    }

    fn format_affix_summary(&self, data: &AffixItemData) -> String {
        let mut out = format!(
            "{} [{}] ({} affixes, {}/{} sockets)",
            data.name,
            data.rarity.display_name(),
            data.affixes.len(),
            data.socketed_gems.len(),
            data.sockets
        );
        for a in &data.affixes {
            if let Some(def) = rules::find_affix(&a.id)
                && let Some(val) = def.value_for(data.rarity, a.level)
            {
                out.push_str(&format!("\n  - {}: +{:.2}", def.label, val));
            }
        }
        for g in &data.socketed_gems {
            let name = rules::find_gem(&g.id).map_or(g.id.as_str(), |d| d.display_name);
            out.push_str(&format!("\n  [◆] {} ({})", name, g.purity.display_name()));
        }
        out
    }

    fn advance_tick(&self) {
        let mut ticks = game::lock(&self.ticks);
        *ticks = ticks.wrapping_add(1);
    }

    fn apply_invader_reduction(&self, entity: u32, container: &mut DamageContainer) {
        let is_invader = game::lock(&self.invader_ids).contains(&entity);
        if is_invader {
            let dmg = rules::apply_damage_reduction(container.new_damage(), 0.15);
            container.set_new_damage(dmg);
        }
    }

    fn run_command(
        &self,
        host: &mut dyn ServerHost,
        player: u128,
        cmd: ApothCommand,
        replies: &mut Vec<Text>,
    ) {
        let push = |replies: &mut Vec<Text>, msg: String| replies.push(Text::literal(msg));

        match cmd {
            ApothCommand::Help => {
                push(
                    replies,
                    "Apotheosis commands: /apoth info | tier [name] | rarity <r> | affix <list|apply id [lvl]> | gem <list|give id [purity]|cut> | reforge [rarity] | salvage | socket <add|insert id [purity]|withdraw> | boss [tier]".into(),
                );
            }
            ApothCommand::Info => {
                let tier = self.tier_of(player);
                let aug = tier.augments();
                let stats = game::lock(&self.stats)
                    .get(&player)
                    .copied()
                    .unwrap_or_default();
                push(
                    replies,
                    format!(
                        "Apotheosis | World Tier: {} (Mob Armor +{:.0}, Pierce +{:.0}, Player XP +{:.0}%, Luck +{:.0}%)",
                        tier.display_name(),
                        aug.monster_armor,
                        aug.monster_armor_pierce,
                        aug.player_xp_mult_bonus * 100.0,
                        aug.player_luck_mult_bonus * 100.0
                    ),
                );
                push(
                    replies,
                    format!(
                        "Stats: {} affix drops, {} gem drops, {} reforges, {} salvages, {} bosses summoned",
                        stats.affix_drops,
                        stats.gem_drops,
                        stats.items_reforged,
                        stats.items_salvaged,
                        stats.bosses_summoned
                    ),
                );
                if let Some(held) = game::hand_item(host, player, Hand::Main) {
                    if let Some(data) = game::read_affix_data(&held) {
                        push(replies, self.format_affix_summary(&data));
                    } else if let Some(gem) = game::read_gem_data(&held) {
                        let name = rules::find_gem(&gem.id).map_or(gem.id.as_str(), |d| d.display_name);
                        push(
                            replies,
                            format!("Held Gem: {} ({})", name, gem.purity.display_name()),
                        );
                    }
                }
            }
            ApothCommand::TierGet => {
                let tier = self.tier_of(player);
                push(
                    replies,
                    format!(
                        "Current World Tier: {} (gem drop {:.0}%, affix drop {:.0}%)",
                        tier.display_name(),
                        tier.gem_drop_chance() * 100.0,
                        tier.affix_drop_chance() * 100.0
                    ),
                );
            }
            ApothCommand::TierSet(tier) => {
                self.set_tier(player, tier);
                let aug = tier.augments();
                push(
                    replies,
                    format!(
                        "World Tier set to {} (Mob Armor +{:.0}, Toughness +{:.0}, Pierce +{:.0}, Max Eterna Δ{:+.0})",
                        tier.display_name(),
                        aug.monster_armor,
                        aug.monster_armor_toughness,
                        aug.monster_armor_pierce,
                        aug.player_max_eterna_delta
                    ),
                );
            }
            ApothCommand::RaritySet(rarity) => {
                let Some(mut held) = game::hand_item(host, player, Hand::Main) else {
                    push(replies, "Hold an item in your main hand.".into());
                    return;
                };
                let id = game::stack_id(host, &held);
                let Some(category) = LootCategory::classify(id) else {
                    push(replies, format!("Item '{id}' cannot receive Apotheosis affixes."));
                    return;
                };
                let data = self.with_rng(|rng| rules::roll_affix_item(category, rarity, rng));
                game::write_affix_data(&mut held, &data);
                let _ = game::set_hand_item(host, player, Hand::Main, Some(held));
                push(replies, format!("Applied {}", self.format_affix_summary(&data)));
            }
            ApothCommand::AffixList => {
                let list: Vec<&str> = rules::AFFIXES.iter().map(|a| a.id).collect();
                push(
                    replies,
                    format!("Affixes ({}): {}", list.len(), list.join(", ")),
                );
            }
            ApothCommand::AffixApply { id, level } => {
                let Some(def) = rules::find_affix(&id) else {
                    push(replies, format!("Unknown affix '{id}'. Use /apoth affix list"));
                    return;
                };
                let Some(mut held) = game::hand_item(host, player, Hand::Main) else {
                    push(replies, "Hold an item in your main hand.".into());
                    return;
                };
                let item_id = game::stack_id(host, &held);
                let Some(category) = LootCategory::classify(item_id) else {
                    push(replies, format!("Item '{item_id}' is not affix-compatible."));
                    return;
                };
                let mut data = game::read_affix_data(&held).unwrap_or_else(|| {
                    self.with_rng(|rng| rules::roll_affix_item(category, Rarity::Rare, rng))
                });
                if !def.supports(category, data.rarity) {
                    push(
                        replies,
                        format!(
                            "Affix '{}' does not support {} at {} rarity.",
                            def.id,
                            category.display_name(),
                            data.rarity.display_name()
                        ),
                    );
                    return;
                }
                if let Some(existing) = data.affixes.iter_mut().find(|a| a.id == def.id) {
                    existing.level = level;
                } else {
                    data.affixes.push(rules::RolledAffix {
                        id: def.id.to_string(),
                        level,
                    });
                }
                game::write_affix_data(&mut held, &data);
                let _ = game::set_hand_item(host, player, Hand::Main, Some(held));
                push(
                    replies,
                    format!("Applied affix '{}' at {:.0}% roll.", def.label, level * 100.0),
                );
            }
            ApothCommand::GemList => {
                let list: Vec<&str> = rules::GEMS
                    .iter()
                    .map(|g| g.id.strip_prefix("apotheosis:").unwrap_or(g.id))
                    .collect();
                push(replies, format!("Gems ({}): {}", list.len(), list.join(", ")));
            }
            ApothCommand::GemGive { id, purity } => {
                let Some(def) = rules::find_gem(&id) else {
                    push(replies, format!("Unknown gem '{id}'. Use /apoth gem list"));
                    return;
                };
                let clamped_purity = purity.max(def.min_purity);
                let gem = GemData {
                    id: def.id.to_string(),
                    purity: clamped_purity,
                };
                let Some(stack) = game::make_gem_stack(host, &gem) else {
                    push(replies, "apotheosis:gem item is not registered yet.".into());
                    return;
                };
                let _ = game::give(host, player, stack);
                push(
                    replies,
                    format!(
                        "Granted {} ({}).",
                        def.display_name,
                        clamped_purity.display_name()
                    ),
                );
            }
            ApothCommand::GemCut => {
                let Some(mut held) = game::hand_item(host, player, Hand::Main) else {
                    push(replies, "Hold a gem in your main hand.".into());
                    return;
                };
                let Some(mut gem) = game::read_gem_data(&held) else {
                    push(replies, "Held item is not an Apotheosis gem.".into());
                    return;
                };
                let Some(next) = gem.purity.next() else {
                    push(replies, "Gem is already Perfect purity.".into());
                    return;
                };
                let name = rules::find_gem(&gem.id).map_or(gem.id.as_str(), |d| d.display_name);
                let cost = gem.purity.upgrade_cost().map_or(0, |c| c.gem_dust);
                gem.purity = next;
                game::write_gem_data(&mut held, &gem);
                let _ = game::set_hand_item(host, player, Hand::Main, Some(held));
                push(
                    replies,
                    format!(
                        "Cut {} to {} purity (standard recipe cost: {} gem dust).",
                        name,
                        next.display_name(),
                        cost
                    ),
                );
            }
            ApothCommand::Reforge(requested) => {
                let Some(mut held) = game::hand_item(host, player, Hand::Main) else {
                    push(replies, "Hold a weapon, tool, shield, or armor piece.".into());
                    return;
                };
                let id = game::stack_id(host, &held);
                let Some(category) = LootCategory::classify(id) else {
                    push(replies, format!("Item '{id}' cannot be reforged."));
                    return;
                };
                let tier = self.tier_of(player);
                let data = self.with_rng(|rng| {
                    let rarity = requested.unwrap_or_else(|| Rarity::roll(tier, 0.0, rng));
                    rules::roll_affix_item(category, rarity, rng)
                });
                let cost = data.rarity.reforge_cost();
                game::write_affix_data(&mut held, &data);
                let _ = game::set_hand_item(host, player, Hand::Main, Some(held));
                self.note_stat(player, |s| s.items_reforged += 1);
                push(
                    replies,
                    format!(
                        "Reforged {} (recipe cost: {} lvl, {} mat, {} sigil)",
                        self.format_affix_summary(&data),
                        cost.level_cost,
                        cost.material_cost,
                        cost.sigil_cost
                    ),
                );
            }
            ApothCommand::Salvage => {
                let Some(held) = game::hand_item(host, player, Hand::Main) else {
                    push(replies, "Hold an item to salvage.".into());
                    return;
                };
                let id = game::stack_id(host, &held);
                let output = if let Some(data) = game::read_affix_data(&held) {
                    vec![self.with_rng(|rng| rules::salvage_affix_item(data.rarity, rng))]
                } else if let Some(gem) = game::read_gem_data(&held) {
                    vec![self.with_rng(|rng| rules::salvage_gem(gem.purity, rng))]
                } else if let Some(outs) = rules::vanilla_salvage_outputs(id) {
                    self.with_rng(|rng| {
                        outs.iter()
                            .map(|o| (o.item_id.to_string(), rng.range_u32(o.min, o.max)))
                            .filter(|(_, q)| *q > 0)
                            .collect()
                    })
                } else {
                    push(replies, format!("Item '{id}' has no salvaging recipe."));
                    return;
                };
                let _ = game::set_hand_item(host, player, Hand::Main, None);
                let mut desc = Vec::new();
                for (mat_id, qty) in output {
                    desc.push(format!("{qty}x {mat_id}"));
                    if let Some(stack) = game::make_stack(host, &mat_id, qty) {
                        let _ = game::give(host, player, stack);
                    }
                }
                self.note_stat(player, |s| s.items_salvaged += 1);
                push(replies, format!("Salvaged into: {}", desc.join(", ")));
            }
            ApothCommand::SocketAdd => {
                let Some(mut held) = game::hand_item(host, player, Hand::Main) else {
                    push(replies, "Hold an affix item.".into());
                    return;
                };
                let id = game::stack_id(host, &held);
                let Some(category) = LootCategory::classify(id) else {
                    push(replies, format!("Item '{id}' cannot have sockets."));
                    return;
                };
                let mut data = game::read_affix_data(&held).unwrap_or_else(|| {
                    self.with_rng(|rng| rules::roll_affix_item(category, Rarity::Common, rng))
                });
                if !data.add_socket(4) {
                    push(replies, "Item already has the maximum of 4 sockets.".into());
                    return;
                }
                game::write_affix_data(&mut held, &data);
                let _ = game::set_hand_item(host, player, Hand::Main, Some(held));
                push(
                    replies,
                    format!(
                        "Added socket ({}/{} empty).",
                        data.empty_sockets(),
                        data.sockets
                    ),
                );
            }
            ApothCommand::SocketInsert { id, purity } => {
                let Some(def) = rules::find_gem(&id) else {
                    push(replies, format!("Unknown gem '{id}'."));
                    return;
                };
                let Some(mut held) = game::hand_item(host, player, Hand::Main) else {
                    push(replies, "Hold a socketed item.".into());
                    return;
                };
                let Some(mut data) = game::read_affix_data(&held) else {
                    push(replies, "Item has no sockets. Use /apoth socket add first.".into());
                    return;
                };
                let clamped = purity.max(def.min_purity);
                let gem = GemData {
                    id: def.id.to_string(),
                    purity: clamped,
                };
                if !data.insert_gem(gem) {
                    push(
                        replies,
                        "Cannot socket gem (no empty sockets or duplicate unique gem).".into(),
                    );
                    return;
                }
                game::write_affix_data(&mut held, &data);
                let _ = game::set_hand_item(host, player, Hand::Main, Some(held));
                push(
                    replies,
                    format!(
                        "Socketed {} ({}).",
                        def.display_name,
                        clamped.display_name()
                    ),
                );
            }
            ApothCommand::SocketWithdraw => {
                let Some(mut held) = game::hand_item(host, player, Hand::Main) else {
                    push(replies, "Hold a socketed item.".into());
                    return;
                };
                let Some(mut data) = game::read_affix_data(&held) else {
                    push(replies, "Held item has no socket data.".into());
                    return;
                };
                let withdrawn = data.withdraw_gems();
                if withdrawn.is_empty() {
                    push(replies, "No gems are socketed in this item.".into());
                    return;
                }
                game::write_affix_data(&mut held, &data);
                let _ = game::set_hand_item(host, player, Hand::Main, Some(held));
                for g in &withdrawn {
                    if let Some(s) = game::make_gem_stack(host, g) {
                        let _ = game::give(host, player, s);
                    }
                }
                push(replies, format!("Withdrew {} gem(s).", withdrawn.len()));
            }
            ApothCommand::Boss(tier_opt) => {
                let tier = tier_opt.unwrap_or_else(|| self.tier_of(player));
                let dim = host.dimension().to_string();
                let pos = host
                    .player(player)
                    .map(PlayerRef::entity)
                    .and_then(|e| e.position(host))
                    .unwrap_or([0.0, 64.0, 0.0]);
                let tpl = self.with_rng(|rng| rules::pick_invader(tier, &dim, rng));
                let mut nbt = Compound::new();
                let custom_name = format!("{} Invader", tpl.title);
                nbt.insert(
                    "CustomName".into(),
                    Tag::String(custom_name.as_str().into()),
                );
                let spawn_pos = [pos[0] + 2.0, pos[1], pos[2] + 2.0];
                let spawned = game::summon(host, &dim, tpl.entity_id, spawn_pos, nbt);
                if let Some(eid) = spawned {
                    game::lock(&self.invader_ids).push(eid);
                }
                self.note_stat(player, |s| s.bosses_summoned += 1);
                push(
                    replies,
                    format!(
                        "Summoned {} {} Invader (Tier: {}, +{} bonus HP).",
                        tpl.title,
                        tpl.entity_id,
                        tier.display_name(),
                        tpl.bonus_health
                    ),
                );
            }
        }
    }
}

#[derive(Default)]
pub struct Apotheosis {
    state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for Apotheosis {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Register Apotheosis custom recipe types so JSON recipe files parse without refusal.
        for kind in CUSTOM_RECIPE_TYPES {
            r.register_recipe_type(kind);
            r.register_raw_recipe_serializer(kind, kind);
        }

        // Register block entity types for Apotheosis functional blocks.
        let _ = r
            .block_entity_type("boss_spawner")
            .blocks(&["apotheosis:boss_spawner"])
            .build();
        let _ = r
            .block_entity_type("gem_case")
            .blocks(&["apotheosis:gem_case", "apotheosis:ender_gem_case"])
            .build();
    }

    fn player_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerCommandEvent<'_>,
    ) -> Flow {
        let Some(parsed) = rules::parse_command(event.command) else {
            return Flow::Continue;
        };
        match parsed {
            Ok(cmd) => self
                .state
                .run_command(host, event.player, cmd, event.replies),
            Err(msg) => event.replies.push(Text::literal(msg)),
        }
        Flow::Cancel
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        let Some((_eid, kind)) = event.context.entity else {
            return;
        };
        if !rules::is_hostile_mob(kind) {
            return;
        }
        let Some(player) = event.context.player else {
            return;
        };
        let tier = self.state.tier_of(player);
        let dim = event.context.dimension;
        let luck = tier.augments().player_luck_mult_bonus as f32 * 2.0;

        let (drop_affix, drop_gem, rarity, base_id, gem_data) = self.state.with_rng(|rng| {
            let da = rng.next_f32() < tier.affix_drop_chance();
            let dg = rng.next_f32() < tier.gem_drop_chance();
            let rar = Rarity::roll(tier, luck, rng);
            let base = game::random_base_item_for_rarity(rar, rng);
            let gem = rules::roll_gem(tier, dim, luck, rng);
            (da, dg, rar, base, gem)
        });

        if drop_affix
            && let Some(category) = LootCategory::classify(base_id)
            && let Some(mut stack) = game::make_stack(host, base_id, 1)
        {
            let data = self
                .state
                .with_rng(|rng| rules::roll_affix_item(category, rarity, rng));
            game::write_affix_data(&mut stack, &data);
            event.drops.push(stack);
            self.state.note_stat(player, |s| s.affix_drops += 1);
        }

        if drop_gem && let Some(gem_stack) = game::make_gem_stack(host, &gem_data) {
            event.drops.push(gem_stack);
            self.state.note_stat(player, |s| s.gem_drops += 1);
        }
    }

    fn item_attribute_modifier(&self, event: &mut ItemAttributeModifierEvent<'_>) {
        let Some(data) = game::read_affix_data(event.stack) else {
            return;
        };
        let item_id = game::known_item_name(event.stack.item());
        let slot = LootCategory::classify(item_id)
            .map(game::slot_group_for)
            .unwrap_or(EquipmentSlotGroup::MainHand);

        for (idx, a) in data.affixes.iter().enumerate() {
            if let Some(def) = rules::find_affix(&a.id)
                && let Some(attr_name) = def.attribute
                && let Some(val) = def.value_for(data.rarity, a.level)
                && let Ok(attr_id) = Identifier::parse(attr_name)
                && let Ok(mod_id) = Identifier::from_parts("apotheosis", &format!("affix_{idx}"))
            {
                let modifier = AttributeModifier::new(mod_id, f64::from(val), game::to_api_op(def.op));
                let _ = event.modifiers.add(attr_id, modifier, slot);
            }
        }

        for (idx, g) in data.socketed_gems.iter().enumerate() {
            if let Some(def) = rules::find_gem(&g.id) {
                let val = def.value_at(g.purity);
                if val > 0.0
                    && let Ok(attr_id) = Identifier::parse(def.attribute)
                    && let Ok(mod_id) = Identifier::from_parts("apotheosis", &format!("gem_{idx}"))
                {
                    let modifier =
                        AttributeModifier::new(mod_id, f64::from(val), game::to_api_op(def.op));
                    let _ = event.modifiers.add(attr_id, modifier, slot);
                }
            }
        }
    }

    fn item_tooltip(&self, _host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        if let Some(data) = game::read_affix_data(event.stack) {
            let color = data.rarity.color_rgba();
            event.lines.push((
                Text::literal(format!("{} [{}]", data.name, data.rarity.display_name())),
                color,
            ));
            for a in &data.affixes {
                if let Some(def) = rules::find_affix(&a.id)
                    && let Some(val) = def.value_for(data.rarity, a.level)
                {
                    event.lines.push((
                        Text::literal(format!("  • {}: +{:.2}", def.label, val)),
                        color,
                    ));
                }
            }
            for g in &data.socketed_gems {
                let name = rules::find_gem(&g.id).map_or(g.id.as_str(), |d| d.display_name);
                event.lines.push((
                    Text::literal(format!("  ◆ {} ({})", name, g.purity.display_name())),
                    g.purity.color_rgba(),
                ));
            }
            for _ in 0..data.empty_sockets() {
                event
                    .lines
                    .push((Text::literal("  ◇ Empty Socket"), 0xAAAAAA_FF));
            }
        } else if let Some(gem) = game::read_gem_data(event.stack) {
            let name = rules::find_gem(&gem.id).map_or(gem.id.as_str(), |d| d.display_name);
            event.lines.push((
                Text::literal(format!("{} ({})", name, gem.purity.display_name())),
                gem.purity.color_rgba(),
            ));
            if let Some(def) = rules::find_gem(&gem.id) {
                let val = def.value_at(gem.purity);
                event.lines.push((
                    Text::literal(format!("  +{:.2} {}", val, def.attribute)),
                    0x55FF55_FF,
                ));
            }
        } else if game::is_charm_enabled(event.stack) {
            event
                .lines
                .push((Text::literal("Active (Right-click to toggle)"), 0x55FF55_FF));
        }
    }

    fn living_damage_pre(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePreEvent<'_>,
    ) {
        self.state
            .apply_invader_reduction(event.entity as u32, event.container);
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(server) = host else {
            return Flow::Continue;
        };
        let pos = event.click.pos;
        let dim = server.dimension();
        let state_str = server
            .level(dim)
            .and_then(|lvl| lvl.block_state(&*server, pos))
            .and_then(|s| server.block_state_string(s))
            .unwrap_or_default();
        let name = state_str.split('[').next().unwrap_or("");

        let message = match name {
            "apotheosis:simple_reforging_table" => Some(
                "Simple Reforging Table: hold gear and run /apoth reforge <common|uncommon|rare>.",
            ),
            "apotheosis:reforging_table" => {
                Some("Reforging Table: hold gear and run /apoth reforge [rarity].")
            }
            "apotheosis:salvaging_table" => {
                Some("Salvaging Table: hold gear/gem and run /apoth salvage.")
            }
            "apotheosis:gem_cutting_table" => {
                Some("Gem Cutting Table: hold a gem and run /apoth gem cut.")
            }
            "apotheosis:augmenting_table" => {
                Some("Augmenting Table: hold affix gear and run /apoth affix apply <id> [level].")
            }
            "apotheosis:gem_case" | "apotheosis:ender_gem_case" => {
                Some("Gem Case: use /apoth gem list or /apoth gem give <id> [purity].")
            }
            "apotheosis:boss_spawner" => {
                Some("Apothic Boss Spawner: triggers an invader boss when approached.")
            }
            _ => None,
        };

        if let Some(msg) = message {
            game::tell(server, event.click.player, msg);
            return Flow::Continue;
        }

        // Handle spawner rune right-click info feedback on vanilla spawners.
        if name == "minecraft:spawner"
            && let Some(held) = game::hand_item(&*server, event.click.player, event.click.hand)
            && let Some(rune) = SpawnerRuneKind::from_item_id(game::stack_id(&*server, &held))
        {
            game::tell(
                server,
                event.click.player,
                format!("Spawner Rune applied: {}", rune.description()),
            );
        }

        Flow::Continue
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        let HostSide::Server(server) = host else {
            return Flow::Continue;
        };
        let id = game::stack_id(&*server, event.click.stack);
        match id {
            "apotheosis:boss_summoner" => {
                let mut replies = Vec::new();
                self.state.run_command(
                    server,
                    event.click.player,
                    ApothCommand::Boss(None),
                    &mut replies,
                );
                for line in replies {
                    if let Some(p) = server.player(event.click.player) {
                        let _ = p.tell(server, line);
                    }
                }
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            }
            "apotheosis:potion_charm" => {
                let mut updated = event.click.stack.clone();
                let next = !game::is_charm_enabled(&updated);
                game::set_charm_enabled(&mut updated, next);
                let _ = game::set_hand_item(
                    server,
                    event.click.player,
                    event.click.hand,
                    Some(updated),
                );
                game::tell(
                    server,
                    event.click.player,
                    format!("Potion Charm {}", if next { "Enabled" } else { "Disabled" }),
                );
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        self.state.advance_tick();
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in [
            "apoth",
            "apoth help",
            "apoth info",
            "apoth tier",
            "apoth tier <name:word>",
            "apoth rarity <r:word>",
            "apoth affix list",
            "apoth affix apply <id:string>",
            "apoth affix apply <id:string> <level:number>",
            "apoth gem list",
            "apoth gem cut",
            "apoth gem give <id:string>",
            "apoth gem give <id:string> <purity:word>",
            "apoth reforge",
            "apoth reforge <rarity:word>",
            "apoth salvage",
            "apoth socket add",
            "apoth socket insert <id:string>",
            "apoth socket insert <id:string> <purity:word>",
            "apoth socket withdraw",
            "apoth boss",
            "apoth boss <tier:word>",
        ] {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let inv = event.command;
        if inv.literals.first().map(String::as_str) != Some("apoth") {
            return Flow::Continue;
        }
        let mut parts: Vec<String> = inv.literals.clone();
        for arg in &inv.arguments {
            match &arg.value {
                CommandArgumentValue::String(s) => parts.push(s.clone()),
                CommandArgumentValue::Integer(n) => parts.push(n.to_string()),
                CommandArgumentValue::Long(n) => parts.push(n.to_string()),
                CommandArgumentValue::Number(n) => parts.push(n.to_string()),
                CommandArgumentValue::Boolean(b) => parts.push(b.to_string()),
                _ => {}
            }
        }
        let line = parts.join(" ");
        let cmd = match rules::parse_command(&line) {
            Some(Ok(c)) => c,
            Some(Err(err)) => {
                let _ = host.commands().feedback(Text::literal(err));
                return Flow::Cancel;
            }
            None => return Flow::Continue,
        };
        let player = match event.source {
            CommandSource::Player { player, .. } => player.uuid(),
            _ => 0,
        };
        let mut replies = Vec::new();
        self.state.run_command(host, player, cmd, &mut replies);
        for r in replies {
            let _ = host.commands().feedback(r);
        }
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("apotheosis_horizon", Box::new(Apotheosis::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(CUSTOM_RECIPE_TYPES.len(), 12);
        });
    }

    #[test]
    fn player_command_tier_info_and_help_on_fake_host() {
        let mod_impl = Apotheosis::default();
        let mut host = FakeHost::new();
        let player = 1001u128;

        let mut replies = Vec::new();
        let mut canceled = false;
        let mut ev = PlayerCommandEvent {
            player,
            name: "Tester",
            command: "apoth tier pinnacle",
            replies: &mut replies,
            cancelled: canceled,
        };
        let flow = mod_impl.player_command(&mut host, &mut ev);
        assert!(matches!(flow, Flow::Cancel));
        assert_eq!(mod_impl.state.tier_of(player), WorldTier::Pinnacle);
        assert!(replies.len() == 1);
        canceled = matches!(flow, Flow::Cancel);
        assert!(canceled);

        let mut replies2 = Vec::new();
        let mut ev2 = PlayerCommandEvent {
            player,
            name: "Tester",
            command: "apoth info",
            replies: &mut replies2,
            cancelled: false,
        };
        let flow2 = mod_impl.player_command(&mut host, &mut ev2);
        assert!(matches!(flow2, Flow::Cancel));
        assert!(replies2.len() >= 2);

        let mut replies3 = Vec::new();
        let mut ev3 = PlayerCommandEvent {
            player,
            name: "Tester",
            command: "apoth gem list",
            replies: &mut replies3,
            cancelled: false,
        };
        let flow3 = mod_impl.player_command(&mut host, &mut ev3);
        assert!(matches!(flow3, Flow::Cancel));
        assert!(!replies3.is_empty());

        let mut replies4 = Vec::new();
        let mut ev4 = PlayerCommandEvent {
            player,
            name: "Tester",
            command: "say not_apoth",
            replies: &mut replies4,
            cancelled: false,
        };
        let flow4 = mod_impl.player_command(&mut host, &mut ev4);
        assert!(matches!(flow4, Flow::Continue));
        assert!(replies4.is_empty());
    }

    #[test]
    fn affix_and_gem_component_round_trip() {
        use mod_api::prelude::ItemsHost;
        let entries = vec![ModEntry::new("apotheosis_horizon", Box::new(Apotheosis::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let sword_id = Identifier::parse("minecraft:diamond_sword").unwrap();
            let gem_id = Identifier::parse("apotheosis:gem").unwrap();
            host.registries
                .resolve_items([sword_id.clone(), gem_id.clone()])
                .expect("resolve items");
            let sword_key = host.item_key(&sword_id).expect("sword key");
            let gem_key = host.item_key(&gem_id).expect("gem key");

            let mut rng = Rng::from_seed(2026);
            let original = rules::roll_affix_item(LootCategory::MeleeWeapon, Rarity::Epic, &mut rng);
            let mut item = ItemStack::new(sword_key, 1).expect("item stack");
            game::write_affix_data(&mut item, &original);
            let decoded = game::read_affix_data(&item).expect("decoded affix data");
            assert_eq!(decoded, original);

            let gem = GemData {
                id: "apotheosis:core/ballast".into(),
                purity: rules::Purity::Perfect,
            };
            let mut gem_item = ItemStack::new(gem_key, 1).expect("gem stack");
            game::write_gem_data(&mut gem_item, &gem);
            assert_eq!(game::read_gem_data(&gem_item), Some(gem));

            game::set_charm_enabled(&mut gem_item, true);
            assert!(game::is_charm_enabled(&gem_item));
            game::set_charm_enabled(&mut gem_item, false);
            assert!(!game::is_charm_enabled(&gem_item));
        });
    }

    #[test]
    fn living_damage_pre_reduces_invader_damage() {
        let mod_impl = Apotheosis::default();
        game::lock(&mod_impl.state.invader_ids).push(42);
        let mut container = DamageContainer::new(20.0);
        mod_impl.state.apply_invader_reduction(42, &mut container);
        assert!((container.new_damage() - 17.0).abs() < 1e-4);

        let mut non_invader = DamageContainer::new(20.0);
        mod_impl.state.apply_invader_reduction(99, &mut non_invader);
        assert!((non_invader.new_damage() - 20.0).abs() < 1e-4);
    }

    #[test]
    fn server_tick_increments_counter() {
        let mod_impl = Apotheosis::default();
        mod_impl.state.advance_tick();
        mod_impl.state.advance_tick();
        assert_eq!(*game::lock(&mod_impl.state.ticks), 2);
    }

    #[test]
    fn register_commands_includes_all_subcommands() {
        let mod_impl = Apotheosis::default();
        let mut host = FakeHost::new();
        let mut commands = Vec::new();
        let mut ev = RegisterCommandsEvent {
            commands: &mut commands,
        };
        mod_impl.register_commands(&mut host, &mut ev);
        let usages: Vec<String> = commands.iter().map(|c| c.usage.clone()).collect();
        for expected in [
            "apoth",
            "apoth help",
            "apoth info",
            "apoth tier <name:word>",
            "apoth affix list",
            "apoth affix apply <id:string>",
            "apoth affix apply <id:string> <level:number>",
            "apoth gem list",
            "apoth gem give <id:string>",
            "apoth gem give <id:string> <purity:word>",
            "apoth socket add",
            "apoth socket insert <id:string>",
            "apoth socket insert <id:string> <purity:word>",
            "apoth socket withdraw",
            "apoth boss <tier:word>",
        ] {
            assert!(
                usages.iter().any(|u| u == expected),
                "missing registered command usage: {expected}"
            );
        }
    }

    #[test]
    fn player_command_help_affix_list_and_errors_on_fake_host() {
        let mod_impl = Apotheosis::default();
        let mut host = FakeHost::new();
        let player = 2002u128;

        for (cmd, expected_substr) in [
            ("apoth help", "Apotheosis commands:"),
            ("apoth affix list", "Affixes ("),
            ("apoth tier bogus", "Unknown world tier"),
            ("apoth gem give core/ballast bogus", "Unknown purity"),
        ] {
            let mut replies = Vec::new();
            let mut ev = PlayerCommandEvent {
                player,
                name: "Tester",
                command: cmd,
                replies: &mut replies,
                cancelled: false,
            };
            let flow = mod_impl.player_command(&mut host, &mut ev);
            assert!(matches!(flow, Flow::Cancel), "expected cancel for {cmd}");
            assert!(!replies.is_empty(), "expected reply for {cmd}");
            let joined = format!("{:?}", replies);
            assert!(
                joined.contains(expected_substr),
                "reply for '{cmd}' missing '{expected_substr}': {joined}"
            );
        }
    }
}
