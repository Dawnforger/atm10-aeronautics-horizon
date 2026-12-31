//! Horizon port of Create Aeronautics: Delivery Required (`createdeliveryrequired`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic/`).
//! Horizon host glue, BlockParts, ItemParts, commands, and ticks live here.

mod game;
pub mod rules;

use game::{arg_int, arg_player, arg_str, block_pos, lock, source_is_admin, source_player_uuid, tell};
use mod_api::*;
use rules::{
    facing_toward_yaw, format_spurs, DeliveryWorldState, BLOCK_ADMIN_MARKET, BLOCK_CONTRACTOR,
    BLOCK_MARKET, BLOCK_P2P_LINK, BLOCK_P2P_TERMINAL, DEFAULT_POTION_IDS, ITEM_DELIVERY_MARKER,
    ITEM_NUMISMATICS_MONOCLE,
};
use std::sync::{Arc, Mutex};

/// Shared mod state across hooks and parts.
pub struct State {
    pub world: Mutex<DeliveryWorldState>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            world: Mutex::new(DeliveryWorldState::default()),
        }
    }
}

/// Top-level Horizon mod entry point.
#[derive(Default)]
pub struct Createdeliveryrequired {
    pub state: Arc<State>,
}

impl Createdeliveryrequired {
    /// Advance the internal world simulation clock by one tick.
    pub fn advance_tick(&self) -> usize {
        let mut w = lock(&self.state.world);
        w.tick(1)
    }
}

fn placed_facing(level: &dyn LevelHost, event: &StateForPlacementEvent<'_>) -> Option<Option<BlockState>> {
    let facing = facing_toward_yaw(event.context.yaw);
    level.state_with_property(event.state, "facing", facing).map(Some)
}

fn open_contractor(state: &State, host: &mut dyn ServerHost, player: u128) {
    let msg = {
        let w = lock(&state.world);
        let rank = w.rank_of(player);
        let need = rules::next_rank_xp(rank.rank_index, &w.config);
        if let Some(c) = w.active_contract_for(player) {
            format!(
                "[CDR Contractor] Rank {} ({}/{} XP) | Active #{}: {} {}/{} ({}★, {}sp) — use /cadr contracts deliver",
                rank.display_rank(),
                rank.xp,
                need,
                c.id,
                c.item_id,
                c.delivered,
                c.amount,
                c.rating,
                c.reward_spurs
            )
        } else {
            format!(
                "[CDR Contractor] Rank {} ({}/{} XP) | {} offers open — use /cadr contracts offers",
                rank.display_rank(),
                rank.xp,
                need,
                w.contract_offers.len()
            )
        }
    };
    tell(host, player, msg);
}

fn open_market(state: &State, host: &mut dyn ServerHost, player: u128) {
    let msg = {
        let w = lock(&state.world);
        format!(
            "[CDR Market] {} bulk offers open (up to {:.0}% discount) — use /cadr market list",
            w.market_offers.len(),
            w.config.market_max_discount_percent
        )
    };
    tell(host, player, msg);
}

fn open_p2p_terminal(state: &State, host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    let dim = host.dimension().to_string();
    let msg = {
        let w = lock(&state.world);
        if let Some(owner) = w.p2p_terminal_owner(&dim, pos)
            && owner != player
        {
            "[CDR] Only the owner of this P2P Terminal may access it.".to_string()
        } else {
            let listings = w.p2p_listings.iter().filter(|l| l.dimension == dim).count();
            let reqs = w.p2p_requests.iter().filter(|r| r.dimension == dim).count();
            format!(
                "[CDR P2P Terminal] {listings} listings, {reqs} requests in {dim} — use /cadr p2p listings|requests"
            )
        }
    };
    tell(host, player, msg);
}

fn bind_p2p_link(state: &State, host: &mut dyn ServerHost, player: u128, pos: [i32; 3], announce: bool) {
    let dim = host.dimension().to_string();
    let player_name = host
        .player(player)
        .and_then(|p| p.name(&*host))
        .unwrap_or_else(|| "Player".to_string());
    let link = {
        let mut w = lock(&state.world);
        w.register_p2p_link(player, &dim, pos, format!("{player_name}'s Link"))
    };
    if announce {
        tell(
            host,
            player,
            format!(
                "[CDR P2P Link] #{} '{}' bound at ({}, {}, {}).",
                link.id, link.name, pos[0], pos[1], pos[2]
            ),
        );
    }
}

fn interact_p2p_link(state: &State, host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    let dim = host.dimension().to_string();
    let existing = {
        let w = lock(&state.world);
        w.p2p_link_at(&dim, pos).cloned()
    };
    match existing {
        Some(link) if link.owner != player => {
            tell(host, player, "[CDR] Only the owner of this P2P Link may modify it.");
        }
        Some(link) => {
            tell(
                host,
                player,
                format!(
                    "[CDR P2P Link] #{} '{}' at ({}, {}, {}) — owned by you.",
                    link.id, link.name, pos[0], pos[1], pos[2]
                ),
            );
        }
        None => {
            // Unbound link (e.g. placed via /setblock without set_placed_by) binds on first interact.
            bind_p2p_link(state, host, player, pos, true);
        }
    }
}

fn open_admin_market(
    state: &State,
    host: &mut dyn ServerHost,
    player: u128,
    held: Option<&ItemStack>,
) {
    let allowed = host.player(player).is_some_and(|p| {
        p.is_creative(&*host).unwrap_or(false)
            || p.permission_level(&*host).unwrap_or(0) >= 2
    });
    if !allowed {
        tell(
            host,
            player,
            "[CDR] Creative mode or operator rank is required here.",
        );
        return;
    }
    if let Some(stack) = held {
        let id = game::stack_id(&*host, stack);
        let msg = {
            let w = lock(&state.world);
            let c = w.prices.contract_unit_price(id, &w.config);
            let m = w.prices.market_unit_price(id, &w.config);
            format!(
                "[CDR Creative Price Worldshaper] {id}: contract={}, market={}",
                c.map_or("not priced".into(), |v| format!("{v}sp")),
                m.map_or("not priced".into(), |v| format!("{v}sp"))
            )
        };
        tell(host, player, msg);
    } else {
        tell(
            host,
            player,
            "[CDR Creative Price Worldshaper] Hold an item to inspect, or run /cadr admin prices check <item>.",
        );
    }
}

/// Contractor block part: horizontal facing + contract board summary on right-click.
struct ContractorBlockPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for ContractorBlockPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        placed_facing(level, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_contractor(&self.0, host, event.click.player);
        Some(InteractionResult::SuccessServer)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        open_contractor(&self.0, host, event.click.player);
        Some(InteractionResult::SuccessServer)
    }
}

/// Market block part: horizontal facing + bulk offer summary on right-click.
struct MarketBlockPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for MarketBlockPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        placed_facing(level, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_market(&self.0, host, event.click.player);
        Some(InteractionResult::SuccessServer)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        open_market(&self.0, host, event.click.player);
        Some(InteractionResult::SuccessServer)
    }
}

/// P2P Terminal block part: horizontal facing + placer ownership + P2P listing/request summary on right-click.
struct P2PTerminalBlockPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for P2PTerminalBlockPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        placed_facing(level, event)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if let Some(uuid) = event.placer.and_then(|placer| placer.uuid(host)) {
            let dim = host.dimension().to_string();
            lock(&self.0.world).register_p2p_terminal(uuid, dim, event.pos);
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_p2p_terminal(&self.0, host, event.click.player, event.click.pos);
        Some(InteractionResult::SuccessServer)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        open_p2p_terminal(&self.0, host, event.click.player, event.click.pos);
        Some(InteractionResult::SuccessServer)
    }
}

/// P2P Link block part: horizontal facing + binds to placing player + ownership-checked status on right-click.
struct P2PLinkBlockPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for P2PLinkBlockPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        placed_facing(level, event)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if let Some(uuid) = event.placer.and_then(|placer| placer.uuid(host)) {
            bind_p2p_link(&self.0, host, uuid, event.pos, true);
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        interact_p2p_link(&self.0, host, event.click.player, event.click.pos);
        Some(InteractionResult::SuccessServer)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        interact_p2p_link(&self.0, host, event.click.player, event.click.pos);
        Some(InteractionResult::SuccessServer)
    }
}

/// Creative Price Worldshaper block part: horizontal facing + held-item appraisal for Creative players.
struct AdminMarketBlockPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for AdminMarketBlockPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        placed_facing(level, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_admin_market(&self.0, host, event.click.player, None);
        Some(InteractionResult::SuccessServer)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.hand != Hand::Main {
            return None;
        }
        open_admin_market(&self.0, host, event.click.player, event.click.stack);
        Some(InteractionResult::SuccessServer)
    }
}

/// Delivery Marker tool: right-click a block to toggle/mark a horizontal delivery zone.
struct DeliveryMarkerPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for DeliveryMarkerPart {
    fn use_on(
        &self,
        host: HostSide<'_>,
        event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let dim = host.dimension().to_string();
        let center = event.pos;
        let player = event.player;
        let message = {
            let mut w = lock(&self.0.world);
            if let Some(existing_id) = w
                .zones
                .iter()
                .find(|z| z.owner == player && z.dimension == dim && z.center == center)
                .map(|z| z.id)
            {
                w.delete_zone(existing_id);
                format!(
                    "[CDR] Unmarked delivery zone #{existing_id} at ({}, {}, {}).",
                    center[0], center[1], center[2]
                )
            } else {
                let radius = w.config.p2p_request_zone_radius;
                let z = w.create_zone(
                    player,
                    &dim,
                    center,
                    radius,
                    format!("Zone @ {},{}", center[0], center[2]),
                );
                let active_msg = w
                    .active_contract_for(player)
                    .map(|c| {
                        format!(
                            " (active contract #{}: {} {}/{})",
                            c.id, c.item_id, c.delivered, c.amount
                        )
                    })
                    .unwrap_or_default();
                format!(
                    "[CDR] Marked delivery zone #{} at ({}, {}, {}) radius {} ({}x{}){active_msg}.",
                    z.id,
                    center[0],
                    center[1],
                    center[2],
                    z.radius,
                    z.radius * 2 + 1,
                    z.radius * 2 + 1
                )
            }
        };
        tell(host, player, message);
        Some(InteractionResult::SuccessServer)
    }
}

/// Numismatics Monocle item: adds clean-room appraisal tooltip.
struct MonoclePart;

#[mod_api::horizon_part]
impl ItemPart for MonoclePart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((
            Text::literal(
                "Displays contract and market values in spurs (/cadr admin prices check <item>).",
            ),
            u32::MAX,
        ));
    }
}

/// All player-accessible `/cadr` command usages (strict Horizon 26.4.1 argument syntax).
pub const COMMANDS: [&str; 29] = [
    "cadr",
    "cadr status",
    "cadr balance",
    "cadr expire",
    "cadr zones list",
    "cadr zones show <id:integer>",
    "cadr zones delete <id:integer>",
    "cadr zones clear",
    "cadr zones create <radius:integer>",
    "cadr pickups list",
    "cadr pickups clear",
    "cadr contracts list",
    "cadr contracts offers",
    "cadr contracts accept <id:integer>",
    "cadr contracts deliver",
    "cadr contracts cancel",
    "cadr contracts clear",
    "cadr market list",
    "cadr market buy <id:integer> <amount:integer>",
    "cadr p2p links",
    "cadr p2p listings",
    "cadr p2p requests",
    "cadr p2p request <item:id> <count:integer> <price:integer>",
    "cadr p2p listing <item:id> <count:integer> <price:integer>",
    "cadr p2p close <id:integer>",
    "cadr admin prices check <item:id>",
    "cadr admin fluids list",
    "cadr admin potions list",
    "cadr admin rank debugxp <rating:integer> <distance:integer> <remaining:integer> <items:integer>",
];

/// Read-only admin info commands accessible to players.
pub const INFO_ADMIN_COMMANDS: [&str; 3] = [
    "cadr admin rank get <player:player>",
    "cadr admin config list",
    "cadr admin config get <key:word>",
];

/// Operator-only (`level >= 2`) mutating `/cadr admin` commands.
pub const OP_ADMIN_COMMANDS: [&str; 9] = [
    "cadr admin clear",
    "cadr admin prices reload",
    "cadr admin prices reset",
    "cadr admin prices reset confirm",
    "cadr admin prices set <item:id> <price:integer>",
    "cadr admin rank set <player:player> <rank:integer>",
    "cadr admin rank addxp <player:player> <xp:integer>",
    "cadr admin rank reset <player:player>",
    "cadr admin config set <key:word> <value:word>",
];

#[mod_api::horizon_mod]
impl Hooks for Createdeliveryrequired {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let contractor = r.block_key(BLOCK_CONTRACTOR);
        r.block_part(contractor, ContractorBlockPart(self.state.clone()));

        let market = r.block_key(BLOCK_MARKET);
        r.block_part(market, MarketBlockPart(self.state.clone()));

        let p2p_terminal = r.block_key(BLOCK_P2P_TERMINAL);
        r.block_part(p2p_terminal, P2PTerminalBlockPart(self.state.clone()));

        let p2p_link = r.block_key(BLOCK_P2P_LINK);
        r.block_part(p2p_link, P2PLinkBlockPart(self.state.clone()));

        let admin_market = r.block_key(BLOCK_ADMIN_MARKET);
        r.block_part(admin_market, AdminMarketBlockPart(self.state.clone()));

        let marker = r.item_key(ITEM_DELIVERY_MARKER);
        r.item_part(marker, DeliveryMarkerPart(self.state.clone()));

        let monocle = r.item_key(ITEM_NUMISMATICS_MONOCLE);
        r.item_part(monocle, MonoclePart);
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(
            event.phase,
            ServerTickPhase::ServerTickEnd {
                world_running: true
            }
        ) {
            let _ = self.advance_tick();
        }
    }

    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        let dim = host.dimension().to_string();
        let mut w = lock(&self.state.world);
        let _ = w.remove_p2p_link_at(&dim, event.pos);
        let _ = w.remove_p2p_terminal_at(&dim, event.pos);
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in COMMANDS.iter().chain(INFO_ADMIN_COMMANDS.iter()) {
            event.commands.push(Command::new(*usage));
        }
        for usage in OP_ADMIN_COMMANDS.iter() {
            event.commands.push(Command::op(*usage, 2));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match run_cadr_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

/// Dispatch any `/cadr ...` command invocation using `host.dimension()`. Returns `None` if unrelated to `cadr`.
pub fn run_cadr_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<String> {
    let dim = host.dimension().to_string();
    run_cadr_command_in_dim(state, host, source, cmd, &dim)
}

/// Dispatch any `/cadr ...` command invocation in an explicit dimension ID.
pub fn run_cadr_command_in_dim(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
    dim: &str,
) -> Option<String> {
    let words: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"cadr") {
        return None;
    }
    let actor = source_player_uuid(source).unwrap_or(0);
    let is_admin = source_is_admin(source);
    let pos = block_pos(cmd.position);

    let reply = match words.as_slice() {
        ["cadr"] | ["cadr", "status"] => {
            let w = lock(&state.world);
            let rank = w.rank_of(actor);
            let need = rules::next_rank_xp(rank.rank_index, &w.config);
            let bal = w.balance_of(actor);
            let links = w.p2p_links.iter().filter(|l| l.owner == actor).count();
            let active = w
                .active_contract_for(actor)
                .map(|c| {
                    format!(
                        "#{} {} {}/{} ({}sp)",
                        c.id, c.item_id, c.delivered, c.amount, c.reward_spurs
                    )
                })
                .unwrap_or_else(|| "none".into());
            format!(
                "[CDR] Rank {} ({}/{} XP) | Balance: {} | Active contract: {} | P2P links: {} | Zones: {}",
                rank.display_rank(),
                rank.xp,
                need,
                format_spurs(bal),
                active,
                links,
                w.zones.len()
            )
        }
        ["cadr", "balance"] => {
            let w = lock(&state.world);
            format!("[CDR] Balance: {}", format_spurs(w.balance_of(actor)))
        }
        ["cadr", "expire"] => {
            let mut w = lock(&state.world);
            let now = w.now_tick;
            let n = w.expire_all(now);
            format!("[CDR] Removed {n} expired deliveries.")
        }
        ["cadr", "zones", "list"] => {
            let w = lock(&state.world);
            if w.zones.is_empty() {
                "[CDR] No delivery zones registered.".into()
            } else {
                let items: Vec<String> = w
                    .zones
                    .iter()
                    .take(8)
                    .map(|z| {
                        format!(
                            "#{} {} ({},{},{}) r={}",
                            z.id, z.label, z.center[0], z.center[1], z.center[2], z.radius
                        )
                    })
                    .collect();
                format!("[CDR] Zones ({}): {}", w.zones.len(), items.join("; "))
            }
        }
        ["cadr", "zones", "show"] => {
            let id = arg_int(cmd, "id").unwrap_or(-1) as u32;
            let w = lock(&state.world);
            match w.zones.iter().find(|z| z.id == id) {
                Some(z) => format!(
                    "[CDR] Zone #{} '{}' in {} at ({},{},{}) radius {} ({}x{})",
                    z.id,
                    z.label,
                    z.dimension,
                    z.center[0],
                    z.center[1],
                    z.center[2],
                    z.radius,
                    z.radius * 2 + 1,
                    z.radius * 2 + 1
                ),
                None => format!("[CDR] Delivery zone #{id} not found."),
            }
        }
        ["cadr", "zones", "create"] => {
            let radius = arg_int(cmd, "radius").unwrap_or(4);
            let mut w = lock(&state.world);
            let z = w.create_zone(
                actor,
                dim,
                pos,
                radius,
                format!("Zone @ {},{}", pos[0], pos[2]),
            );
            format!(
                "[CDR] Created delivery zone #{} at ({},{},{}) radius {}.",
                z.id, z.center[0], z.center[1], z.center[2], z.radius
            )
        }
        ["cadr", "zones", "delete"] => {
            let id = arg_int(cmd, "id").unwrap_or(-1) as u32;
            let mut w = lock(&state.world);
            if w.delete_zone(id) {
                format!("[CDR] Deleted delivery zone #{id}.")
            } else {
                format!("[CDR] Delivery zone #{id} not found.")
            }
        }
        ["cadr", "zones", "clear"] => {
            let mut w = lock(&state.world);
            let n = w.zones.len();
            w.zones.clear();
            format!("[CDR] Cleared {n} delivery zones.")
        }
        ["cadr", "pickups", "list"] => {
            let w = lock(&state.world);
            if w.pickups.is_empty() {
                "[CDR] No active market pickups.".into()
            } else {
                let items: Vec<String> = w
                    .pickups
                    .iter()
                    .take(8)
                    .map(|p| {
                        format!(
                            "#{} {}x {} @ ({},{},{})",
                            p.id,
                            p.amount,
                            p.item_id,
                            p.pickup_pos[0],
                            p.pickup_pos[1],
                            p.pickup_pos[2]
                        )
                    })
                    .collect();
                format!("[CDR] Pickups ({}): {}", w.pickups.len(), items.join("; "))
            }
        }
        ["cadr", "pickups", "clear"] => {
            let mut w = lock(&state.world);
            let n = w.pickups.len();
            w.pickups.clear();
            format!("[CDR] Cleared {n} market pickups.")
        }
        ["cadr", "contracts", "list"] => {
            let w = lock(&state.world);
            if w.active_contracts.is_empty() {
                "[CDR] No active contracts.".into()
            } else {
                let items: Vec<String> = w
                    .active_contracts
                    .iter()
                    .take(8)
                    .map(|c| {
                        format!(
                            "#{} {} {}/{} ({}★, {}sp)",
                            c.id, c.item_id, c.delivered, c.amount, c.rating, c.reward_spurs
                        )
                    })
                    .collect();
                format!(
                    "[CDR] Active contracts ({}): {}",
                    w.active_contracts.len(),
                    items.join("; ")
                )
            }
        }
        ["cadr", "contracts", "offers"] => {
            let w = lock(&state.world);
            if w.contract_offers.is_empty() {
                "[CDR] No contract offers available.".into()
            } else {
                let items: Vec<String> = w
                    .contract_offers
                    .iter()
                    .take(5)
                    .map(|o| {
                        format!(
                            "#{} {}x {} ({}★, {}m, {}sp)",
                            o.id, o.amount, o.item_id, o.rating, o.base_distance_blocks, o.reward_spurs
                        )
                    })
                    .collect();
                format!(
                    "[CDR] Offers ({} total, showing top 5): {}",
                    w.contract_offers.len(),
                    items.join(" | ")
                )
            }
        }
        ["cadr", "contracts", "accept"] => {
            let id = arg_int(cmd, "id").unwrap_or(-1) as u32;
            let mut w = lock(&state.world);
            match w.accept_offer(id, actor, dim, pos) {
                Ok(c) => format!(
                    "[CDR] Accepted contract #{}: deliver {}x {} ({}★, reward {}sp). Run /cadr contracts deliver with items in inventory.",
                    c.id, c.amount, c.item_id, c.rating, c.reward_spurs
                ),
                Err(e) => format!("[CDR] {e}"),
            }
        }
        ["cadr", "contracts", "deliver"] => {
            let target = {
                let w = lock(&state.world);
                w.active_contract_for(actor)
                    .map(|c| (c.item_id.clone(), c.remaining_items()))
            };
            let Some((item_id, remaining)) = target else {
                return Some("[CDR] You have no active contract.".into());
            };
            let taken = game::take_player_items(host, actor, &item_id, remaining);
            if taken <= 0 {
                return Some(format!(
                    "[CDR] Carry {item_id} in your inventory to deliver ({remaining} still needed)."
                ));
            }
            let mut w = lock(&state.world);
            match w.deliver_items(actor, &item_id, taken) {
                Ok((acc, Some(done))) => format!(
                    "[CDR] Delivered {acc}x {item_id} — Contract #{} COMPLETE! Paid {}, +{} XP (Rank {}, {}/{} XP).",
                    done.contract_id,
                    format_spurs(done.reward_spurs.max(0) as u32),
                    done.xp_gained,
                    done.new_display_rank,
                    done.new_xp,
                    rules::next_rank_xp(done.new_display_rank - 1, &w.config)
                ),
                Ok((acc, None)) => {
                    let left = w
                        .active_contract_for(actor)
                        .map(|c| c.remaining_items())
                        .unwrap_or(0);
                    format!("[CDR] Delivered {acc}x {item_id} ({left} remaining).")
                }
                Err(e) => format!("[CDR] {e}"),
            }
        }
        ["cadr", "contracts", "cancel"] => {
            let mut w = lock(&state.world);
            match w.cancel_contract_for(actor) {
                Some(c) => format!("[CDR] Cancelled contract #{} ({}).", c.id, c.item_id),
                None => "[CDR] No active contract to cancel.".into(),
            }
        }
        ["cadr", "contracts", "clear"] => {
            let mut w = lock(&state.world);
            let n = w.active_contracts.len();
            w.active_contracts.clear();
            format!("[CDR] Cleared {n} active contracts.")
        }
        ["cadr", "market", "list"] => {
            let w = lock(&state.world);
            if w.market_offers.is_empty() {
                "[CDR] No market offers available.".into()
            } else {
                let items: Vec<String> = w
                    .market_offers
                    .iter()
                    .take(5)
                    .map(|o| {
                        format!(
                            "#{} {} ({}sp/ea, max {}, {}m)",
                            o.id, o.item_id, o.unit_price_spurs, o.max_amount, o.pickup_distance_blocks
                        )
                    })
                    .collect();
                format!(
                    "[CDR] Market offers ({}): {}",
                    w.market_offers.len(),
                    items.join(" | ")
                )
            }
        }
        ["cadr", "market", "buy"] => {
            let id = arg_int(cmd, "id").unwrap_or(-1) as u32;
            let amount = arg_int(cmd, "amount").unwrap_or(0);
            let mut w = lock(&state.world);
            match w.buy_market_offer(id, actor, dim, amount, pos) {
                Ok(p) => {
                    let gave = game::give_player_items(host, actor, &p.item_id, p.amount);
                    format!(
                        "[CDR] Bought {}x {} for {} (delivered {gave} directly; pickup #{} @ {},{},{}).",
                        p.amount,
                        p.item_id,
                        format_spurs(p.cost_spurs.max(0) as u32),
                        p.id,
                        p.pickup_pos[0],
                        p.pickup_pos[1],
                        p.pickup_pos[2]
                    )
                }
                Err(e) => format!("[CDR] {e}"),
            }
        }
        ["cadr", "p2p", "links"] => {
            let w = lock(&state.world);
            let mine: Vec<String> = w
                .p2p_links
                .iter()
                .filter(|l| l.dimension == dim)
                .take(8)
                .map(|l| format!("#{} '{}' ({},{},{})", l.id, l.name, l.pos[0], l.pos[1], l.pos[2]))
                .collect();
            if mine.is_empty() {
                "[CDR] No P2P Links in this dimension.".into()
            } else {
                format!("[CDR] P2P Links: {}", mine.join("; "))
            }
        }
        ["cadr", "p2p", "listings"] => {
            let w = lock(&state.world);
            let list: Vec<String> = w
                .p2p_listings
                .iter()
                .filter(|l| l.dimension == dim)
                .take(8)
                .map(|l| format!("#{} {}x {} @ {}sp", l.id, l.amount, l.item_id, l.unit_price_spurs))
                .collect();
            if list.is_empty() {
                "[CDR] There are no active P2P listings in the current dimension.".into()
            } else {
                format!("[CDR] P2P listings: {}", list.join("; "))
            }
        }
        ["cadr", "p2p", "requests"] => {
            let w = lock(&state.world);
            let list: Vec<String> = w
                .p2p_requests
                .iter()
                .filter(|r| r.dimension == dim)
                .take(8)
                .map(|r| {
                    format!(
                        "#{} {} {}/{} ({}sp)",
                        r.id, r.item_id, r.delivered, r.amount, r.total_reward_spurs
                    )
                })
                .collect();
            if list.is_empty() {
                "[CDR] There are no open P2P requests in the current dimension.".into()
            } else {
                format!("[CDR] P2P requests: {}", list.join("; "))
            }
        }
        ["cadr", "p2p", "request"] => {
            let item = arg_str(cmd, "item").unwrap_or_default();
            let count = arg_int(cmd, "count").unwrap_or(0);
            let price = arg_int(cmd, "price").unwrap_or(0);
            let mut w = lock(&state.world);
            match w.create_p2p_request(actor, &dim, item, count, price) {
                Ok(r) => format!(
                    "[CDR] Created P2P request #{}: {}x {} ({}sp total).",
                    r.id, r.amount, r.item_id, r.total_reward_spurs
                ),
                Err(e) => format!("[CDR] Could not create P2P request: {e}"),
            }
        }
        ["cadr", "p2p", "listing"] => {
            let item = arg_str(cmd, "item").unwrap_or_default();
            let count = arg_int(cmd, "count").unwrap_or(0);
            let price = arg_int(cmd, "price").unwrap_or(0);
            let mut w = lock(&state.world);
            match w.create_p2p_listing(actor, &dim, item, count, price) {
                Ok(l) => format!(
                    "[CDR] Created P2P listing #{}: {}x {} @ {}sp/ea.",
                    l.id, l.amount, l.item_id, l.unit_price_spurs
                ),
                Err(e) => format!("[CDR] Could not create P2P listing: {e}"),
            }
        }
        ["cadr", "p2p", "close"] => {
            let id = arg_int(cmd, "id").unwrap_or(-1) as u32;
            let mut w = lock(&state.world);
            if w.close_p2p(id, actor, is_admin) {
                format!("[CDR] Closed P2P entry #{id}.")
            } else {
                format!("[CDR] P2P entry #{id} not found or not owned by you.")
            }
        }
        ["cadr", "admin", "clear"] => {
            if !is_admin {
                return Some("[CDR] Operator permission required.".into());
            }
            let mut w = lock(&state.world);
            let c = w.clear_all();
            format!(
                "[CDR] Cleared {} pickups, {} contracts, {} plain zones, {} claimed offers, {} P2P listings, and {} P2P requests.",
                c.pickups, c.contracts, c.zones, c.offers, c.p2p_listings, c.p2p_requests
            )
        }
        ["cadr", "admin", "prices", "reload"] => {
            if !is_admin {
                return Some("[CDR] Operator permission required.".into());
            }
            let mut w = lock(&state.world);
            let now = w.now_tick;
            w.refresh_offers(now);
            format!(
                "[CDR] Reloaded prices ({} contract entries, {} market entries) and refreshed offers.",
                w.prices.contract.len(),
                w.prices.market.len()
            )
        }
        ["cadr", "admin", "prices", "reset"] => {
            if !is_admin {
                return Some("[CDR] Operator permission required.".into());
            }
            "[CDR] This will erase both current price tables and restore built-in defaults. Run /cadr admin prices reset confirm.".into()
        }
        ["cadr", "admin", "prices", "reset", "confirm"] => {
            if !is_admin {
                return Some("[CDR] Operator permission required.".into());
            }
            let mut w = lock(&state.world);
            w.prices.reset_defaults();
            format!(
                "[CDR] Reset default prices ({} contract, {} market).",
                w.prices.contract.len(),
                w.prices.market.len()
            )
        }
        ["cadr", "admin", "prices", "check"] => {
            let item = arg_str(cmd, "item").unwrap_or_default();
            let w = lock(&state.world);
            let c = w.prices.contract_unit_price(&item, &w.config);
            let m = w.prices.market_unit_price(&item, &w.config);
            format!(
                "[CDR] Price check {item}: contract={}, market={}",
                c.map_or("not priced".into(), |v| format!("{v}sp")),
                m.map_or("not priced".into(), |v| format!("{v}sp"))
            )
        }
        ["cadr", "admin", "prices", "set"] => {
            if !is_admin {
                return Some("[CDR] Operator permission required.".into());
            }
            let item = arg_str(cmd, "item").unwrap_or_default();
            let price = arg_int(cmd, "price").unwrap_or(0);
            let mut w = lock(&state.world);
            w.prices.set_price(&item, Some(price), Some(price));
            format!("[CDR] Set {item} price to {price}sp.")
        }
        ["cadr", "admin", "fluids", "list"] => {
            let w = lock(&state.world);
            let fluids: Vec<String> = w
                .prices
                .contract
                .keys()
                .filter(|k| k.starts_with("fluid:"))
                .map(|k| {
                    let c = w.prices.base_contract_price(k).unwrap_or(0);
                    let m = w.prices.base_market_price(k).unwrap_or(0);
                    format!("{k} (contract={c}sp, market={m}sp)")
                })
                .collect();
            format!("[CDR] Priced fluids ({}): {}", fluids.len(), fluids.join(", "))
        }
        ["cadr", "admin", "potions", "list"] => {
            format!(
                "[CDR] Default potion ids ({}): {}",
                DEFAULT_POTION_IDS.len(),
                DEFAULT_POTION_IDS.join(", ")
            )
        }
        ["cadr", "admin", "rank", "get"] => {
            let target = arg_player(cmd, "player");
            let uid = target.map(|p| p.uuid()).unwrap_or(actor);
            let name = target
                .and_then(|p| p.name(&*host))
                .unwrap_or_else(|| "player".to_string());
            let w = lock(&state.world);
            let r = w.rank_of(uid);
            format!(
                "[CDR] {name} rank: {} ({}/{} XP)",
                r.display_rank(),
                r.xp,
                rules::next_rank_xp(r.rank_index, &w.config)
            )
        }
        ["cadr", "admin", "rank", "set"] => {
            if !is_admin {
                return Some("[CDR] Operator permission required.".into());
            }
            let target = arg_player(cmd, "player");
            let uid = target.map(|p| p.uuid()).unwrap_or(actor);
            let rank = arg_int(cmd, "rank").unwrap_or(1);
            let mut w = lock(&state.world);
            let entry = w.ranks.entry(uid).or_default();
            entry.set_display_rank(rank);
            format!("[CDR] Set rank to {} (0 XP).", entry.display_rank())
        }
        ["cadr", "admin", "rank", "addxp"] => {
            if !is_admin {
                return Some("[CDR] Operator permission required.".into());
            }
            let target = arg_player(cmd, "player");
            let uid = target.map(|p| p.uuid()).unwrap_or(actor);
            let xp = arg_int(cmd, "xp").unwrap_or(0);
            let mut w = lock(&state.world);
            let cfg = w.config.clone();
            let entry = w.ranks.entry(uid).or_default();
            let gained = entry.add_xp(xp, &cfg);
            format!(
                "[CDR] Added {xp} XP (+{gained} ranks). Rank: {} ({}/{} XP)",
                entry.display_rank(),
                entry.xp,
                rules::next_rank_xp(entry.rank_index, &cfg)
            )
        }
        ["cadr", "admin", "rank", "reset"] => {
            if !is_admin {
                return Some("[CDR] Operator permission required.".into());
            }
            let target = arg_player(cmd, "player");
            let uid = target.map(|p| p.uuid()).unwrap_or(actor);
            let mut w = lock(&state.world);
            w.ranks.entry(uid).or_default().reset();
            "[CDR] Reset rank to 1 (0 XP).".into()
        }
        ["cadr", "admin", "rank", "debugxp"] => {
            let rating = arg_int(cmd, "rating").unwrap_or(1);
            let distance = arg_int(cmd, "distance").unwrap_or(0);
            let remaining = arg_int(cmd, "remaining").unwrap_or(0);
            let items = arg_int(cmd, "items").unwrap_or(0);
            let w = lock(&state.world);
            let xp = rules::completion_xp(rating, distance, remaining, items, &w.config);
            format!(
                "[CDR] XP preview: {xp} XP (rating {rating}, distance {distance}, remaining {remaining}s, items {items})"
            )
        }
        ["cadr", "admin", "config", "list"] => {
            format!(
                "[CDR] Server config keys ({}): {}",
                rules::DeliveryConfig::KEYS.len(),
                rules::DeliveryConfig::KEYS.join(", ")
            )
        }
        ["cadr", "admin", "config", "get"] => {
            let key = arg_str(cmd, "key").unwrap_or_default();
            let w = lock(&state.world);
            match w.config.get(&key) {
                Some(v) => format!("[CDR] {key} = {v}"),
                None => format!("[CDR] Unknown config key '{key}'."),
            }
        }
        ["cadr", "admin", "config", "set"] => {
            if !is_admin {
                return Some("[CDR] Operator permission required.".into());
            }
            let key = arg_str(cmd, "key").unwrap_or_default();
            let val = arg_str(cmd, "value").unwrap_or_default();
            let mut w = lock(&state.world);
            match w.config.set(&key, &val) {
                Ok(v) => format!("[CDR] Set {key} = {v}"),
                Err(e) => format!("[CDR] {e}"),
            }
        }
        _ => return None,
    };
    Some(reply)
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
            [10.0, 64.0, -20.0],
        )
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "createdeliveryrequired",
            Box::new(Createdeliveryrequired::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("createdeliveryrequired"));
            assert_eq!(rules::BLOCK_NAMES.len(), 5);
            assert_eq!(rules::STANDALONE_ITEM_NAMES.len(), 2);
        });
    }

    #[test]
    fn commands_list_uses_valid_horizon_argument_syntax() {
        for usage in COMMANDS
            .iter()
            .chain(INFO_ADMIN_COMMANDS.iter())
            .chain(OP_ADMIN_COMMANDS.iter())
        {
            let cmd = Command::new(*usage);
            assert!(!cmd.usage.is_empty());
            assert!(
                !usage.contains(":int>"),
                "use :integer instead of :int in {usage}"
            );
            assert!(
                !usage.contains("<item>"),
                "use <item:id> instead of bare <item> in {usage}"
            );
        }
    }

    #[test]
    fn cadr_command_dispatch_status_zones_prices_fluids_and_contracts() {
        let mod_impl = Createdeliveryrequired::default();
        let mut host = FakeHost::new();
        let console = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };

        let status = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(&["cadr", "status"], vec![]),
            "minecraft:overworld",
        )
        .expect("status should match");
        assert!(status.contains("Rank 1"));

        let created = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(
                &["cadr", "zones", "create"],
                vec![CommandArgument::new(
                    "radius".into(),
                    CommandArgumentValue::Integer(6),
                )],
            ),
            "minecraft:overworld",
        )
        .expect("zones create should match");
        assert!(created.contains("radius 6"));

        let price = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(
                &["cadr", "admin", "prices", "check"],
                vec![CommandArgument::new(
                    "item".into(),
                    CommandArgumentValue::String("minecraft:diamond".into()),
                )],
            ),
            "minecraft:overworld",
        )
        .expect("prices check should match");
        assert!(price.contains("100sp"));

        let emerald = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(
                &["cadr", "admin", "prices", "check"],
                vec![CommandArgument::new(
                    "item".into(),
                    CommandArgumentValue::String("minecraft:emerald".into()),
                )],
            ),
            "minecraft:overworld",
        )
        .expect("emerald price check should match");
        assert!(emerald.contains("80sp") && emerald.contains("240sp"));

        let fluids = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(&["cadr", "admin", "fluids", "list"], vec![]),
            "minecraft:overworld",
        )
        .expect("fluids list should match");
        assert!(fluids.contains("fluid:minecraft:lava"));

        let potions = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(&["cadr", "admin", "potions", "list"], vec![]),
            "minecraft:overworld",
        )
        .expect("potions list should match");
        assert!(potions.contains("healing"));

        let warn = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(&["cadr", "admin", "prices", "reset"], vec![]),
            "minecraft:overworld",
        )
        .expect("prices reset should warn");
        assert!(warn.contains("confirm"));

        let reset = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(&["cadr", "admin", "prices", "reset", "confirm"], vec![]),
            "minecraft:overworld",
        )
        .expect("prices reset confirm should match");
        assert!(reset.contains("38 contract"));

        let debugxp = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(
                &["cadr", "admin", "rank", "debugxp"],
                vec![
                    CommandArgument::new("rating".into(), CommandArgumentValue::Integer(3)),
                    CommandArgument::new("distance".into(), CommandArgumentValue::Integer(500)),
                    CommandArgument::new("remaining".into(), CommandArgumentValue::Integer(600)),
                    CommandArgument::new("items".into(), CommandArgumentValue::Integer(32)),
                ],
            ),
            "minecraft:overworld",
        )
        .expect("debugxp should match");
        // 3*20 + 5*10 + 10*2 + 32*1 = 60 + 50 + 20 + 32 = 162
        assert!(debugxp.contains("162 XP"), "got: {debugxp}");

        let cleared = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(&["cadr", "admin", "clear"], vec![]),
            "minecraft:overworld",
        )
        .expect("admin clear should match");
        assert!(cleared.contains("1 plain zones"));
    }

    #[test]
    fn non_admin_blocked_from_admin_clear_and_config_set() {
        let mod_impl = Createdeliveryrequired::default();
        let mut host = FakeHost::new();
        let non_op = CommandSource::Console {
            permission: PermissionLevel::All,
        };
        let out = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &non_op,
            &make_cmd(&["cadr", "admin", "clear"], vec![]),
            "minecraft:overworld",
        )
        .unwrap();
        assert!(out.contains("Operator permission required"));

        let out2 = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &non_op,
            &make_cmd(
                &["cadr", "admin", "config", "set"],
                vec![
                    CommandArgument::new("key".into(), CommandArgumentValue::String("p2pRequestZoneRadius".into())),
                    CommandArgument::new("value".into(), CommandArgumentValue::String("8".into())),
                ],
            ),
            "minecraft:overworld",
        )
        .unwrap();
        assert!(out2.contains("Operator permission required"));
    }

    #[test]
    fn advance_tick_advances_world_clock() {
        let mod_impl = Createdeliveryrequired::default();
        mod_impl.advance_tick();
        mod_impl.advance_tick();
        assert_eq!(lock(&mod_impl.state.world).now_tick, 2);
    }

    #[test]
    fn contract_offer_accept_and_cancel_via_commands() {
        let mod_impl = Createdeliveryrequired::default();
        let mut host = FakeHost::new();
        let console = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let first_id = lock(&mod_impl.state.world).contract_offers[0].id as i32;
        let accepted = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(
                &["cadr", "contracts", "accept"],
                vec![CommandArgument::new(
                    "id".into(),
                    CommandArgumentValue::Integer(first_id),
                )],
            ),
            "minecraft:overworld",
        )
        .unwrap();
        assert!(accepted.contains("Accepted contract"));

        let cancelled = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(&["cadr", "contracts", "cancel"], vec![]),
            "minecraft:overworld",
        )
        .unwrap();
        assert!(cancelled.contains("Cancelled contract"));
    }

    #[test]
    fn p2p_link_binding_and_request_flow() {
        let mod_impl = Createdeliveryrequired::default();
        let mut host = FakeHost::new();
        let console = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let err = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(
                &["cadr", "p2p", "request"],
                vec![
                    CommandArgument::new("item".into(), CommandArgumentValue::String("minecraft:iron_ingot".into())),
                    CommandArgument::new("count".into(), CommandArgumentValue::Integer(16)),
                    CommandArgument::new("price".into(), CommandArgumentValue::Integer(10)),
                ],
            ),
            "minecraft:overworld",
        )
        .unwrap();
        assert!(err.contains("must own a P2P Link"));

        lock(&mod_impl.state.world).register_p2p_link(
            0,
            "minecraft:overworld",
            [10, 64, -20],
            "Console's Link",
        );
        let ok = run_cadr_command_in_dim(
            &mod_impl.state,
            &mut host,
            &console,
            &make_cmd(
                &["cadr", "p2p", "request"],
                vec![
                    CommandArgument::new("item".into(), CommandArgumentValue::String("minecraft:iron_ingot".into())),
                    CommandArgument::new("count".into(), CommandArgumentValue::Integer(16)),
                    CommandArgument::new("price".into(), CommandArgumentValue::Integer(10)),
                ],
            ),
            "minecraft:overworld",
        )
        .unwrap();
        assert!(ok.contains("160sp total"));
    }

    #[test]
    fn p2p_link_and_terminal_ownership_and_cascade_remove() {
        let mod_impl = Createdeliveryrequired::default();
        let owner = 0xAAAu128;
        let other = 0xBBBu128;
        let pos_link = [4, 64, 8];
        let pos_term = [6, 64, 8];

        {
            let mut w = lock(&mod_impl.state.world);
            w.register_p2p_link(owner, "minecraft:overworld", pos_link, "Owner's Link");
            w.create_p2p_request(owner, "minecraft:overworld", "minecraft:diamond", 2, 100)
                .unwrap();
            w.create_p2p_listing(owner, "minecraft:overworld", "minecraft:emerald", 3, 80)
                .unwrap();
            w.register_p2p_terminal(owner, "minecraft:overworld", pos_term);

            assert_eq!(w.p2p_link_at("minecraft:overworld", pos_link).unwrap().owner, owner);
            assert_eq!(w.p2p_terminal_owner("minecraft:overworld", pos_term), Some(owner));
            assert_ne!(w.p2p_terminal_owner("minecraft:overworld", pos_term), Some(other));

            let (removed, reqs, lists) = w.remove_p2p_link_at("minecraft:overworld", pos_link);
            assert!(removed);
            assert_eq!(reqs, 1);
            assert_eq!(lists, 1);
            assert!(w.p2p_requests.is_empty());
            assert!(w.p2p_listings.is_empty());
            assert!(w.remove_p2p_terminal_at("minecraft:overworld", pos_term));
            assert_eq!(w.p2p_terminal_owner("minecraft:overworld", pos_term), None);
        }
    }
}
