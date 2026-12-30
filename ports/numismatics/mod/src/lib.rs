//! Horizon port of Create: Numismatics (`numismatics`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic/`).
//! Runtime persistence lives in `state.rs`. Horizon host glue lives here and in `game.rs`.

pub mod rules;
mod game;
mod optional_data;
mod state;

use game::{count_item, get_string_component, give, is_sneaking, remove_component, set_block, set_hand, set_string_component, stack, stack_id, take, tell};
use mod_api::*;
use rules::{
    BankLedger, CardKind, Coin, CommandAction, DepositorState, SalepointState, VendorState,
    BLOCK_ANDESITE_DEPOSITOR, BLOCK_BANK_TERMINAL, BLOCK_BLAZE_BANKER, BLOCK_BRASS_DEPOSITOR,
    BLOCK_CREATIVE_VENDOR, BLOCK_SALEPOINT, BLOCK_VENDOR, COMPONENT_AUTHORIZATION_PAIR,
    COMPONENT_CARD_ACCOUNT_ID, COMPONENT_ID_CARD_UUID, DYE_COLORS, ITEM_BANKING_GUIDE,
};
use state::RuntimeState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Default)]
pub struct Numismatics {
    state: Arc<RuntimeState>,
    has_create: AtomicBool,
}

// ============================================================================
// Block Parts
// ============================================================================

/// Placement + interaction part for `andesite_depositor` and `brass_depositor`.
struct DepositorPart {
    state: Arc<RuntimeState>,
    is_brass: bool,
}

#[mod_api::horizon_part]
impl BlockPart for DepositorPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::horizontal_facing_from_yaw(event.context.yaw);
        let s = level.state_with_property(event.state, "facing", facing)?;
        let s = level.state_with_property(s, "locked", "false").unwrap_or(s);
        Some(Some(s))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack?;
        let item_id = stack_id(&*host, held);
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let player = click.player;

        // Bind a Bank Card or Authorized Card if owner/trusted/admin.
        if let Some((kind @ (CardKind::BankCard | CardKind::AuthorizedCard), _)) =
            rules::parse_card_item(item_id)
        {
            let msg = self.state.write(&*host, |ledger| {
                let is_admin = ledger.is_admin(player);
                let dep = ledger
                    .depositors
                    .entry((dim.clone(), pos))
                    .or_insert_with(|| DepositorState::new(self.is_brass, Some(player)));
                if !dep.is_trusted(player, is_admin) {
                    return "You are not trusted on this depositor.".to_string();
                }
                match kind {
                    CardKind::BankCard => {
                        if let Some(hex) = get_string_component(held, COMPONENT_CARD_ACCOUNT_ID)
                            && let Ok(acct) = u128::from_str_radix(&hex, 16)
                        {
                            dep.bound_account = Some(acct);
                            dep.bound_sub_account = None;
                            "Bound depositor payout to bank card account.".to_string()
                        } else {
                            "Bind this Bank Card first (right-click in air).".to_string()
                        }
                    }
                    CardKind::AuthorizedCard => {
                        if let Some(pair) = get_string_component(held, COMPONENT_AUTHORIZATION_PAIR)
                            && let Some((a, s)) = pair.split_once(':')
                            && let (Ok(acct), Ok(sub)) =
                                (u128::from_str_radix(a, 16), u128::from_str_radix(s, 16))
                        {
                            dep.bound_account = Some(acct);
                            dep.bound_sub_account = Some(sub);
                            "Bound depositor payout to authorized sub-account.".to_string()
                        } else {
                            "This Authorized Card is blank.".to_string()
                        }
                    }
                    CardKind::IdCard => unreachable!(),
                }
            });
            tell(host, player, msg);
            return Some(InteractionResult::SuccessServer);
        }

        // Add player on an ID Card to the trust list.
        if let Some((CardKind::IdCard, _)) = rules::parse_card_item(item_id) {
            let msg = self.state.write(&*host, |ledger| {
                let is_admin = ledger.is_admin(player);
                let dep = ledger
                    .depositors
                    .entry((dim.clone(), pos))
                    .or_insert_with(|| DepositorState::new(self.is_brass, Some(player)));
                if !dep.is_trusted(player, is_admin) {
                    return "You are not trusted on this depositor.".to_string();
                }
                if let Some(hex) = get_string_component(held, COMPONENT_ID_CARD_UUID)
                    && let Ok(trusted) = u128::from_str_radix(&hex, 16)
                {
                    dep.trust_list.insert(trusted);
                    "Added player from ID Card to depositor trust list.".to_string()
                } else {
                    "Bind this ID Card first (right-click in air).".to_string()
                }
            });
            tell(host, player, msg);
            return Some(InteractionResult::SuccessServer);
        }

        // Coin payment into the depositor. Consume coin BEFORE crediting to prevent free-money bugs.
        if let Some(coin) = Coin::from_item_id(item_id) {
            let check = self.state.read(&*host, |ledger| {
                let dep = ledger.depositors.get(&(dim.clone(), pos));
                let paid = coin.value();
                match dep {
                    Some(d) => d.accept_payment(paid).map(|change| (d.required_spurs(), change, d.bound_account)),
                    None => {
                        let tmp = DepositorState::new(self.is_brass, None);
                        tmp.accept_payment(paid).map(|change| (tmp.required_spurs(), change, None))
                    }
                }
            });
            match check {
                Ok((required, change, bound)) => {
                    if !game::consume_hand(host, player, click.hand, 1) {
                        return Some(InteractionResult::Fail);
                    }
                    self.state.write(&*host, |ledger| {
                        let dep = ledger
                            .depositors
                            .entry((dim.clone(), pos))
                            .or_insert_with(|| DepositorState::new(self.is_brass, None));
                        let target = bound.or(dep.bound_account).unwrap_or(player);
                        ledger.pay(target, required);
                        if change > 0 {
                            ledger.pay(player, change);
                        }
                    });
                    tell(
                        host,
                        player,
                        format!(
                            "Deposited {} (change: {} banked).",
                            rules::format_spurs(required),
                            rules::format_spurs(change)
                        ),
                    );
                    return Some(InteractionResult::SuccessServer);
                }
                Err(reason) => {
                    tell(host, player, format!("Depositor rejected payment: {reason}."));
                    return Some(InteractionResult::Fail);
                }
            }
        }

        None
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = click.player;
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;

        if is_sneaking(&*host, player) {
            let toggled = self.state.write(&*host, |ledger| {
                let is_admin = ledger.is_admin(player);
                let dep = ledger
                    .depositors
                    .entry((dim.clone(), pos))
                    .or_insert_with(|| DepositorState::new(self.is_brass, Some(player)));
                if !dep.is_trusted(player, is_admin) {
                    return None;
                }
                dep.locked = !dep.locked;
                Some(dep.locked)
            });
            if let Some(locked) = toggled {
                host.set_block_property(pos, "locked", if locked { "true" } else { "false" });
                tell(
                    host,
                    player,
                    if locked {
                        "Depositor locked."
                    } else {
                        "Depositor unlocked."
                    },
                );
            } else {
                tell(host, player, "You are not trusted on this depositor.");
            }
            return Some(InteractionResult::SuccessServer);
        }

        let summary = self.state.read(&*host, |ledger| {
            let dep = ledger.depositors.get(&(dim.clone(), pos));
            match dep {
                Some(d) => format!(
                    "{} Depositor — Price: {} | Status: {}",
                    if d.is_brass { "Brass" } else { "Andesite" },
                    rules::format_spurs(d.required_spurs()),
                    if d.locked { "Locked" } else { "Open" }
                ),
                None => format!(
                    "{} Depositor — Ready (sneak + click to lock).",
                    if self.is_brass { "Brass" } else { "Andesite" }
                ),
            }
        });
        tell(host, player, summary);
        Some(InteractionResult::SuccessServer)
    }
}

/// Placement + balance view part for `bank_terminal`.
struct BankTerminalPart {
    state: Arc<RuntimeState>,
}

#[mod_api::horizon_part]
impl BlockPart for BankTerminalPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::horizontal_facing_from_yaw(event.context.yaw);
        level.state_with_property(event.state, "facing", facing).map(Some)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack?;
        let item_id = stack_id(&*host, held);
        let player = click.player;
        if let Some((CardKind::BankCard, _)) = rules::parse_card_item(item_id)
            && let Some(hex) = get_string_component(held, COMPONENT_CARD_ACCOUNT_ID)
            && let Ok(acct) = u128::from_str_radix(&hex, 16)
        {
            let bal = self.state.read(&*host, |ledger| ledger.balance_of(acct));
            tell(
                host,
                player,
                format!("Bank Card Balance: {} ({}¤)", rules::format_spurs(bal), rules::format_number(bal)),
            );
            return Some(InteractionResult::SuccessServer);
        }
        if let Some((CardKind::AuthorizedCard, _)) = rules::parse_card_item(item_id) {
            let msg = if let Some(pair) = get_string_component(held, COMPONENT_AUTHORIZATION_PAIR)
                && let Some((a, s)) = pair.split_once(':')
                && let (Ok(acct), Ok(sub_id)) = (u128::from_str_radix(a, 16), u128::from_str_radix(s, 16))
            {
                self.state.read(&*host, |ledger| {
                    match ledger.accounts.get(&acct).and_then(|acc| acc.sub_accounts.get(&sub_id)) {
                        Some(sub) => {
                            let lim = sub.total_limit.max_spend.map_or_else(|| "unlimited".to_string(), rules::format_number);
                            format!(
                                "Authorized Card '{}': spent {}¤ / {}¤",
                                sub.label,
                                rules::format_number(sub.total_limit.spent),
                                lim
                            )
                        }
                        None => "Authorized Card references a removed or unknown sub-account.".to_string(),
                    }
                })
            } else {
                "Authorized Card is blank.".to_string()
            };
            tell(host, player, msg);
            return Some(InteractionResult::SuccessServer);
        }
        if let Some(coin) = Coin::from_item_id(item_id) {
            let amount = if is_sneaking(&*host, player) { held.count() } else { 1 };
            let spurs = coin.to_spurs(u64::from(amount));
            if !game::consume_hand(host, player, click.hand, amount) {
                return Some(InteractionResult::Fail);
            }
            let bal = self.state.write(&*host, |ledger| ledger.pay(player, spurs));
            tell(
                host,
                player,
                format!(
                    "Deposited {} ({}¤). Balance: {}¤",
                    coin.format_count(u64::from(amount)),
                    rules::format_number(spurs),
                    rules::format_number(bal)
                ),
            );
            return Some(InteractionResult::SuccessServer);
        }
        None
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = event.click.player;
        let bal = self.state.write(&*host, |ledger| {
            ledger.get_or_create_player(player).total_balance()
        });
        tell(
            host,
            player,
            format!(
                "Bank Balance: {} ({}¤) — use /numismatics bank deposit|withdraw",
                rules::format_spurs(bal),
                rules::format_number(bal)
            ),
        );
        Some(InteractionResult::SuccessServer)
    }
}

/// Interaction part for `blaze_banker`.
struct BlazeBankerPart {
    state: Arc<RuntimeState>,
}

#[mod_api::horizon_part]
impl BlockPart for BlazeBankerPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack?;
        let item_id = stack_id(&*host, held);
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let player = click.player;

        if let Some((CardKind::BankCard, _)) = rules::parse_card_item(item_id) {
            let banker_id = self.state.write(&*host, |ledger| {
                let id = ledger.get_or_create_banker(&dim, pos, Some(player));
                let is_admin = ledger.is_admin(player);
                let authorized = ledger
                    .accounts
                    .get(&id)
                    .is_some_and(|a| is_admin || a.is_authorized(player));
                if authorized { Some(id) } else { None }
            });
            if let Some(id) = banker_id {
                let mut updated = held.clone();
                set_string_component(&mut updated, COMPONENT_CARD_ACCOUNT_ID, format!("{id:032x}"));
                set_hand(host, player, click.hand, Some(updated));
                tell(host, player, "Bound Bank Card to this Blaze Banker account.");
            } else {
                tell(host, player, "You are not trusted by this Blaze Banker.");
            }
            return Some(InteractionResult::SuccessServer);
        }

        if let Some((CardKind::IdCard, _)) = rules::parse_card_item(item_id) {
            let msg = self.state.write(&*host, |ledger| {
                let id = ledger.get_or_create_banker(&dim, pos, None);
                let is_admin = ledger.is_admin(player);
                let Some(acc) = ledger.accounts.get_mut(&id) else {
                    return "Blaze Banker account missing.".to_string();
                };
                if !is_admin && !acc.is_authorized(player) {
                    return "You are not trusted by this Blaze Banker.".to_string();
                }
                if let Some(hex) = get_string_component(held, COMPONENT_ID_CARD_UUID)
                    && let Ok(trusted) = u128::from_str_radix(&hex, 16)
                {
                    acc.trust_list.insert(trusted);
                    "Added player from ID Card to Blaze Banker trust list.".to_string()
                } else {
                    "Bind this ID Card first (right-click in air).".to_string()
                }
            });
            tell(host, player, msg);
            return Some(InteractionResult::SuccessServer);
        }

        if let Some(coin) = Coin::from_item_id(item_id) {
            // Consume coin BEFORE crediting to prevent free-money bugs on failed hand updates.
            if !game::consume_hand(host, player, click.hand, 1) {
                return Some(InteractionResult::Fail);
            }
            let bal = self.state.write(&*host, |ledger| {
                let id = ledger.get_or_create_banker(&dim, pos, None);
                ledger.pay(id, coin.value())
            });
            tell(
                host,
                player,
                format!("Deposited {} into Blaze Banker (balance: {}¤).", coin.format_count(1), rules::format_number(bal)),
            );
            return Some(InteractionResult::SuccessServer);
        }

        None
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let bal = self.state.write(&*host, |ledger| {
            let id = ledger.get_or_create_banker(&dim, pos, Some(click.player));
            ledger.balance_of(id)
        });
        tell(
            host,
            click.player,
            format!("Blaze Banker Balance: {} ({}¤)", rules::format_spurs(bal), rules::format_number(bal)),
        );
        Some(InteractionResult::SuccessServer)
    }
}

/// Placement + trading part for `vendor` and `creative_vendor`.
struct VendorPart {
    state: Arc<RuntimeState>,
    creative: bool,
}

#[mod_api::horizon_part]
impl BlockPart for VendorPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::horizontal_facing_from_yaw(event.context.yaw);
        level.state_with_property(event.state, "facing", facing).map(Some)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack?;
        let item_id = stack_id(&*host, held).to_string();
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let player = click.player;

        if let Some((CardKind::BankCard, _)) = rules::parse_card_item(&item_id) {
            let msg = self.state.write(&*host, |ledger| {
                let is_admin = ledger.is_admin(player);
                let ven = ledger
                    .vendors
                    .entry((dim.clone(), pos))
                    .or_insert_with(|| VendorState::new(self.creative, Some(player)));
                if !ven.is_trusted(player, is_admin) {
                    return "You are not trusted on this vendor.".to_string();
                }
                if let Some(hex) = get_string_component(held, COMPONENT_CARD_ACCOUNT_ID)
                    && let Ok(acct) = u128::from_str_radix(&hex, 16)
                {
                    ven.bound_account = Some(acct);
                    "Bound vendor payout account.".to_string()
                } else {
                    "Bind this Bank Card first (right-click in air).".to_string()
                }
            });
            tell(host, player, msg);
            return Some(InteractionResult::SuccessServer);
        }

        if let Some((CardKind::IdCard, _)) = rules::parse_card_item(&item_id) {
            let msg = self.state.write(&*host, |ledger| {
                let is_admin = ledger.is_admin(player);
                let ven = ledger
                    .vendors
                    .entry((dim.clone(), pos))
                    .or_insert_with(|| VendorState::new(self.creative, Some(player)));
                if !ven.is_trusted(player, is_admin) {
                    return "You are not trusted on this vendor.".to_string();
                }
                if let Some(hex) = get_string_component(held, COMPONENT_ID_CARD_UUID)
                    && let Ok(trusted) = u128::from_str_radix(&hex, 16)
                {
                    ven.trust_list.insert(trusted);
                    "Added player from ID Card to vendor trust list.".to_string()
                } else {
                    "Bind this ID Card first (right-click in air).".to_string()
                }
            });
            tell(host, player, msg);
            return Some(InteractionResult::SuccessServer);
        }

        // Sneak-clicking with a non-card item configures or restocks for trusted owners.
        if is_sneaking(&*host, player) {
            let held_count = held.count().max(1);
            let precheck = self.state.read(&*host, |ledger| {
                let is_admin = ledger.is_admin(player);
                let Some(ven) = ledger.vendors.get(&(dim.clone(), pos)) else {
                    return Ok(true); // new vendor configured on click
                };
                if !ven.is_trusted(player, is_admin) {
                    return Err("You are not trusted on this vendor.");
                }
                if ven.selling_item.as_deref() != Some(item_id.as_str()) {
                    if !self.creative && ven.stock > 0 {
                        return Err("Empty vendor stock (break or sell out) before changing the item.");
                    }
                    Ok(true)
                } else {
                    Ok(false)
                }
            });
            let is_switch = match precheck {
                Ok(v) => v,
                Err(e) => {
                    tell(host, player, e);
                    return Some(InteractionResult::Fail);
                }
            };
            // Consume items BEFORE adding stock for non-creative vendors (prevents item duplication!).
            if !self.creative && !game::consume_hand(host, player, click.hand, held_count) {
                return Some(InteractionResult::Fail);
            }
            let msg = self.state.write(&*host, |ledger| {
                let ven = ledger
                    .vendors
                    .entry((dim.clone(), pos))
                    .or_insert_with(|| VendorState::new(self.creative, Some(player)));
                if is_switch {
                    ven.selling_item = Some(item_id.clone());
                    ven.selling_count = held_count;
                    if !self.creative {
                        ven.stock = held_count;
                    }
                    format!("Configured vendor: {}x {} for {}¤.", ven.selling_count, item_id, ven.price_spurs)
                } else if !self.creative {
                    ven.stock = ven.stock.saturating_add(held_count);
                    format!("Restocked vendor (stock: {}).", ven.stock)
                } else {
                    format!("Creative vendor sells {}x {} (infinite stock).", ven.selling_count, item_id)
                }
            });
            tell(host, player, msg);
            return Some(InteractionResult::SuccessServer);
        }

        None
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let player = click.player;

        if is_sneaking(&*host, player) {
            let summary = self.state.read(&*host, |ledger| match ledger.vendors.get(&(dim.clone(), pos)) {
                Some(v) => format!(
                    "{} Vendor ({:?}) — {}x {} for {}¤ | Stock: {}",
                    if v.creative { "Creative" } else { "Standard" },
                    v.mode,
                    v.selling_count,
                    v.selling_item.as_deref().unwrap_or("<none>"),
                    v.price_spurs,
                    if v.creative { "∞".to_string() } else { v.stock.to_string() }
                ),
                None => "Vendor is unconfigured (sneak + right-click with an item to set it).".to_string(),
            });
            tell(host, player, summary);
            return Some(InteractionResult::SuccessServer);
        }

        let item_hint = self.state.read(&*host, |ledger| {
            ledger
                .vendors
                .get(&(dim.clone(), pos))
                .and_then(|v| v.selling_item.clone())
        });
        let buyer_item_count = item_hint
            .as_deref()
            .map_or(0, |id| count_item(&*host, player, id));

        // Pre-validate trade before mutating inventory or ledger.
        let trade_plan = self.state.read(&*host, |ledger| {
            let Some(ven) = ledger.vendors.get(&(dim.clone(), pos)).cloned() else {
                return Err("Vendor is unconfigured (sneak + right-click with an item to set it).");
            };
            let buyer_bal = ledger.balance_of(player);
            let seller_id = ven.bound_account.unwrap_or(0);
            let seller_bal = if seller_id != 0 { ledger.balance_of(seller_id) } else { 0 };
            let mut sim = ven;
            let result = sim.execute_trade(buyer_bal, seller_bal, buyer_item_count)?;
            Ok((result, seller_id, sim))
        });

        let (r, seller_id, next_ven) = match trade_plan {
            Ok(plan) => plan,
            Err(reason) => {
                tell(host, player, reason);
                return Some(InteractionResult::Fail);
            }
        };

        if r.buyer_delta_spurs <= 0 {
            // Sell mode: player pays Spurs and receives items. Refund/abort if inventory cannot fit them.
            let Some(s) = stack(&*host, &r.item_id, r.item_count) else {
                tell(host, player, format!("Vendor item '{}' is not currently registered.", r.item_id));
                return Some(InteractionResult::Fail);
            };
            let leftover = give(host, player, s).map_or(0, |rem| rem.count());
            if leftover > 0 {
                // Return already-inserted items if partial fit failed so trade remains atomic.
                let inserted = r.item_count.saturating_sub(leftover);
                if inserted > 0 {
                    let _ = take(host, player, &r.item_id, inserted);
                }
                tell(host, player, "Not enough inventory space to complete purchase.");
                return Some(InteractionResult::Fail);
            }
            self.state.write(&*host, |ledger| {
                let cost = (-r.buyer_delta_spurs) as u64;
                ledger.deduct(player, cost, false);
                if seller_id != 0 && r.seller_delta_spurs > 0 {
                    ledger.pay(seller_id, r.seller_delta_spurs as u64);
                }
                ledger.vendors.insert((dim.clone(), pos), next_ven);
            });
            tell(
                host,
                player,
                format!("Bought {}x {} for {}¤.", r.item_count, r.item_id, -r.buyer_delta_spurs),
            );
            Some(InteractionResult::SuccessServer)
        } else {
            // Buy mode: player gives items and receives Spurs. Verify full extraction first!
            let taken = take(host, player, &r.item_id, r.item_count);
            if taken < r.item_count {
                if taken > 0
                    && let Some(back) = stack(&*host, &r.item_id, taken)
                {
                    let _ = give(host, player, back);
                }
                tell(host, player, "Insufficient items in inventory to sell.");
                return Some(InteractionResult::Fail);
            }
            self.state.write(&*host, |ledger| {
                ledger.pay(player, r.buyer_delta_spurs as u64);
                if seller_id != 0 && r.seller_delta_spurs < 0 {
                    ledger.deduct(seller_id, (-r.seller_delta_spurs) as u64, false);
                }
                ledger.vendors.insert((dim.clone(), pos), next_ven);
            });
            tell(
                host,
                player,
                format!("Sold {}x {} for {}¤.", r.item_count, r.item_id, r.buyer_delta_spurs),
            );
            Some(InteractionResult::SuccessServer)
        }
    }
}

/// Placement + status + Bank Card purchase part for `salepoint`.
struct SalepointPart {
    state: Arc<RuntimeState>,
}

#[mod_api::horizon_part]
impl BlockPart for SalepointPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::horizontal_facing_from_yaw(event.context.yaw);
        level.state_with_property(event.state, "facing", facing).map(Some)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let held = click.stack?;
        let item_id = stack_id(&*host, held);
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let player = click.player;

        if let Some((CardKind::BankCard, _)) = rules::parse_card_item(item_id) {
            let Some(acct) = get_string_component(held, COMPONENT_CARD_ACCOUNT_ID)
                .and_then(|hex| u128::from_str_radix(&hex, 16).ok())
            else {
                tell(host, player, "Bind this Bank Card first (right-click in air).");
                return Some(InteractionResult::SuccessServer);
            };
            // Sneaking with a Bank Card binds the salepoint payout account (if trusted/new).
            // Standing click with a Bank Card pays for a queued purchase if already configured.
            let msg = self.state.write(&*host, |ledger| {
                let is_admin = ledger.is_admin(player);
                let exists = ledger.salepoints.contains_key(&(dim.clone(), pos));
                if !exists || is_sneaking(&*host, player) {
                    let sale = ledger
                        .salepoints
                        .entry((dim.clone(), pos))
                        .or_insert_with(|| SalepointState::new(Some(player)));
                    if !sale.is_trusted(player, is_admin) {
                        return "You are not trusted on this salepoint.".to_string();
                    }
                    sale.bound_account = Some(acct);
                    "Bound salepoint payout account.".to_string()
                } else {
                    let sale_snapshot = ledger.salepoints.get(&(dim.clone(), pos)).cloned();
                    let Some(sale) = sale_snapshot else {
                        return "Salepoint unavailable.".to_string();
                    };
                    let price = u64::from(sale.price_spurs);
                    if ledger.balance_of(acct) < price {
                        return format!("Insufficient funds on card (need {}¤).", rules::format_number(price));
                    }
                    ledger.deduct(acct, price, false);
                    if let Some(target) = sale.bound_account
                        && target != acct
                    {
                        ledger.pay(target, price);
                    }
                    let pending = if let Some(s) = ledger.salepoints.get_mut(&(dim.clone(), pos)) {
                        s.pending_count = s.pending_count.saturating_add(1);
                        s.pending_count
                    } else {
                        0
                    };
                    format!("Queued salepoint purchase for {}¤ (pending: {pending}).", rules::format_number(price))
                }
            });
            tell(host, player, msg);
            return Some(InteractionResult::SuccessServer);
        }
        None
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let dim = click.dimension.key().id().to_string();
        let pos = click.pos;
        let player = click.player;
        if is_sneaking(&*host, player) {
            let msg = self.state.write(&*host, |ledger| {
                let is_admin = ledger.is_admin(player);
                let Some(s) = ledger.salepoints.get_mut(&(dim.clone(), pos)) else {
                    return "Salepoint — Ready (sneak-click with a bound Bank Card to bind).".to_string();
                };
                if !s.is_trusted(player, is_admin) {
                    return "You are not trusted on this salepoint.".to_string();
                }
                s.pending_count = 0;
                "Cleared pending salepoint queue (signal: 0).".to_string()
            });
            tell(host, player, msg);
            return Some(InteractionResult::SuccessServer);
        }
        let msg = self.state.read(&*host, |ledger| match ledger.salepoints.get(&(dim, pos)) {
            Some(s) => format!(
                "Salepoint — Price: {} | Pending: {} | Signal: {}",
                rules::format_spurs(u64::from(s.price_spurs)),
                s.pending_count,
                s.analog_output()
            ),
            None => "Salepoint — Ready (bind a Bank Card to receive payments).".to_string(),
        });
        tell(host, player, msg);
        Some(InteractionResult::SuccessServer)
    }
}

// ============================================================================
// Item Parts
// ============================================================================

/// Right-click a coin to deposit 1 (or sneak-right-click to deposit the full stack).
struct CoinPart {
    state: Arc<RuntimeState>,
    coin: Coin,
}

#[mod_api::horizon_part]
impl ItemPart for CoinPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = event.player;
        let amount = if is_sneaking(&*host, player) {
            event.stack.count()
        } else {
            1
        };
        let spurs = self.coin.to_spurs(u64::from(amount));
        if game::consume_hand(host, player, event.hand, amount) {
            let new_bal = self.state.write(&*host, |ledger| ledger.pay(player, spurs));
            tell(
                host,
                player,
                format!(
                    "Deposited {} ({}¤). New balance: {}¤",
                    self.coin.format_count(u64::from(amount)),
                    rules::format_number(spurs),
                    rules::format_number(new_bal)
                ),
            );
            Some(InteractionResult::SuccessServer)
        } else {
            Some(InteractionResult::Fail)
        }
    }
}

/// Bind/clear behavior for all 48 dyed cards (`_card`, `_id_card`, `_authorized_card`).
struct CardPart {
    state: Arc<RuntimeState>,
    kind: CardKind,
}

#[mod_api::horizon_part]
impl ItemPart for CardPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = event.player;
        let mut updated = event.stack.clone();
        let sneaking = is_sneaking(&*host, player);

        match self.kind {
            CardKind::BankCard => {
                if sneaking {
                    remove_component(&mut updated, COMPONENT_CARD_ACCOUNT_ID);
                    set_hand(host, player, event.hand, Some(updated));
                    tell(host, player, "Bank Card cleared.");
                } else {
                    let _ = self.state.write(&*host, |ledger| {
                        ledger.get_or_create_player(player);
                    });
                    set_string_component(&mut updated, COMPONENT_CARD_ACCOUNT_ID, format!("{player:032x}"));
                    set_hand(host, player, event.hand, Some(updated));
                    tell(host, player, "Bank Card bound to your account.");
                }
            }
            CardKind::IdCard => {
                if sneaking {
                    remove_component(&mut updated, COMPONENT_ID_CARD_UUID);
                    set_hand(host, player, event.hand, Some(updated));
                    tell(host, player, "ID Card cleared.");
                } else {
                    set_string_component(&mut updated, COMPONENT_ID_CARD_UUID, format!("{player:032x}"));
                    set_hand(host, player, event.hand, Some(updated));
                    tell(host, player, "ID Card bound to your identity.");
                }
            }
            CardKind::AuthorizedCard => {
                if sneaking {
                    remove_component(&mut updated, COMPONENT_AUTHORIZATION_PAIR);
                    set_hand(host, player, event.hand, Some(updated));
                    tell(host, player, "Authorized Card cleared.");
                } else if get_string_component(&updated, COMPONENT_AUTHORIZATION_PAIR).is_some() {
                    tell(host, player, "Authorized Card is bound (sneak + use to clear).");
                } else {
                    tell(host, player, "Authorized Card is blank (bind in a Bank Terminal sub-account).");
                }
            }
        }
        Some(InteractionResult::SuccessServer)
    }
}

/// Banking Guide converts a `create:blaze_burner` into a `numismatics:blaze_banker`.
struct BankingGuidePart {
    state: Arc<RuntimeState>,
}

#[mod_api::horizon_part]
impl ItemPart for BankingGuidePart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let dim = host.dimension().to_string();
        let level = host.level(&dim)?;
        let target = game::block_name(&*host, level.block(&*host, event.pos));
        if target != "create:blaze_burner" {
            return None;
        }
        if !set_block(host, level, event.pos, BLOCK_BLAZE_BANKER) {
            return Some(InteractionResult::Fail);
        }
        let _ = game::consume_hand(host, event.player, event.hand, 1);
        self.state.write(&*host, |ledger| {
            ledger.get_or_create_banker(&dim, event.pos, Some(event.player));
        });
        tell(host, event.player, "Converted Blaze Burner into a Blaze Banker.");
        Some(InteractionResult::SuccessServer)
    }
}

// ============================================================================
// Hooks Implementation
// ============================================================================

#[mod_api::horizon_mod]
impl Hooks for Numismatics {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        self.has_create.store(ctx.mods().get("create").is_some(), Ordering::Relaxed);
        let s = &self.state;

        // Block Parts (7)
        let andesite_dep = r.block_key(BLOCK_ANDESITE_DEPOSITOR);
        r.block_part(andesite_dep, DepositorPart { state: s.clone(), is_brass: false });
        let brass_dep = r.block_key(BLOCK_BRASS_DEPOSITOR);
        r.block_part(brass_dep, DepositorPart { state: s.clone(), is_brass: true });
        let terminal = r.block_key(BLOCK_BANK_TERMINAL);
        r.block_part(terminal, BankTerminalPart { state: s.clone() });
        let banker = r.block_key(BLOCK_BLAZE_BANKER);
        r.block_part(banker, BlazeBankerPart { state: s.clone() });
        let vendor = r.block_key(BLOCK_VENDOR);
        r.block_part(vendor, VendorPart { state: s.clone(), creative: false });
        let creative_vendor = r.block_key(BLOCK_CREATIVE_VENDOR);
        r.block_part(creative_vendor, VendorPart { state: s.clone(), creative: true });
        let salepoint = r.block_key(BLOCK_SALEPOINT);
        r.block_part(salepoint, SalepointPart { state: s.clone() });

        // Coin Item Parts (6)
        for coin in Coin::ALL {
            let key = r.item_key(coin.item_id());
            r.item_part(key, CoinPart { state: s.clone(), coin });
        }

        // Dyed Card Item Parts (16 x 3 = 48)
        for color in DYE_COLORS {
            for kind in [CardKind::BankCard, CardKind::IdCard, CardKind::AuthorizedCard] {
                let id = format!("numismatics:{color}{}", kind.suffix());
                let key = r.item_key(&id);
                r.item_part(key, CardPart { state: s.clone(), kind });
            }
        }

        // Banking Guide Item Part (1)
        let guide = r.item_key(ITEM_BANKING_GUIDE);
        r.item_part(guide, BankingGuidePart { state: s.clone() });
    }

    fn component_types(&self, _ctx: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        for id in [
            COMPONENT_CARD_ACCOUNT_ID,
            COMPONENT_ID_CARD_UUID,
            COMPONENT_AUTHORIZATION_PAIR,
        ] {
            event.types.push(id.to_string());
        }
    }

    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        let Some(placer) = event.placer else {
            return Flow::Continue;
        };
        let Some(uuid) = host
            .players()
            .server_players()
            .into_iter()
            .find(|p| p.entity() == placer)
            .map(PlayerRef::uuid)
        else {
            return Flow::Continue;
        };
        let block = game::block_name(&*host, Some(event.state.block()));
        let dim = host.dimension().to_string();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        match block {
            BLOCK_ANDESITE_DEPOSITOR => {
                self.state.write(&*host, |ledger| {
                    ledger.depositors.insert((dim, pos), DepositorState::new(false, Some(uuid)));
                });
            }
            BLOCK_BRASS_DEPOSITOR => {
                self.state.write(&*host, |ledger| {
                    ledger.depositors.insert((dim, pos), DepositorState::new(true, Some(uuid)));
                });
            }
            BLOCK_BLAZE_BANKER => {
                self.state.write(&*host, |ledger| {
                    ledger.get_or_create_banker(&dim, pos, Some(uuid));
                });
            }
            BLOCK_VENDOR => {
                self.state.write(&*host, |ledger| {
                    ledger.vendors.insert((dim, pos), VendorState::new(false, Some(uuid)));
                });
            }
            BLOCK_CREATIVE_VENDOR => {
                self.state.write(&*host, |ledger| {
                    ledger.vendors.insert((dim, pos), VendorState::new(true, Some(uuid)));
                });
            }
            BLOCK_SALEPOINT => {
                self.state.write(&*host, |ledger| {
                    ledger.salepoints.insert((dim, pos), SalepointState::new(Some(uuid)));
                });
            }
            _ => {}
        }
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };
        let block = game::block_name(&*host, Some(event.state.block()));
        let dim = host.dimension().to_string();
        let pos = event.pos;
        let uuid = player.uuid();
        let op = player.permission_level(&*host).unwrap_or(0) >= 2;

        let allowed = self.state.read(&*host, |ledger| {
            let is_admin = op || ledger.is_admin(uuid);
            match block {
                BLOCK_ANDESITE_DEPOSITOR | BLOCK_BRASS_DEPOSITOR => ledger
                    .depositors
                    .get(&(dim.clone(), pos))
                    .is_none_or(|d| d.is_trusted(uuid, is_admin)),
                BLOCK_VENDOR | BLOCK_CREATIVE_VENDOR => ledger
                    .vendors
                    .get(&(dim.clone(), pos))
                    .is_none_or(|v| v.is_trusted(uuid, is_admin)),
                BLOCK_SALEPOINT => ledger
                    .salepoints
                    .get(&(dim.clone(), pos))
                    .is_none_or(|s| s.is_trusted(uuid, is_admin)),
                BLOCK_BLAZE_BANKER => ledger
                    .bankers
                    .get(&(dim.clone(), pos))
                    .and_then(|id| ledger.accounts.get(id))
                    .is_none_or(|a| is_admin || a.is_authorized(uuid)),
                _ => true,
            }
        });

        if !allowed {
            tell(host, uuid, "You are not trusted to break this Numismatics block.");
            return Flow::Cancel;
        }

        match block {
            BLOCK_ANDESITE_DEPOSITOR | BLOCK_BRASS_DEPOSITOR => {
                self.state.write(&*host, |ledger| {
                    ledger.depositors.remove(&(dim, pos));
                });
            }
            BLOCK_VENDOR | BLOCK_CREATIVE_VENDOR => {
                let refund = self.state.write(&*host, |ledger| {
                    ledger.vendors.remove(&(dim, pos)).and_then(|v| {
                        if !v.creative && v.stock > 0 {
                            v.selling_item.map(|id| (id, v.stock))
                        } else {
                            None
                        }
                    })
                });
                if let Some((item_id, count)) = refund
                    && let Some(s) = stack(&*host, &item_id, count)
                {
                    let _ = give(host, uuid, s);
                    tell(host, uuid, format!("Returned {}x {item_id} from broken vendor.", count));
                }
            }
            BLOCK_BLAZE_BANKER => {
                // Remove position mapping while preserving the bank account itself for bound cards.
                self.state.write(&*host, |ledger| {
                    ledger.bankers.remove(&(dim, pos));
                });
            }
            BLOCK_SALEPOINT => {
                self.state.write(&*host, |ledger| {
                    ledger.salepoints.remove(&(dim, pos));
                });
            }
            _ => {}
        }
        Flow::Continue
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let id = stack_id(host, event.stack);
        if let Some(coin) = Coin::from_item_id(id) {
            let count = u64::from(event.stack.count());
            let total = coin.to_spurs(count);
            let line = if count > 1 {
                format!("Value: {} ({}¤)", coin.format_count(count), rules::format_number(total))
            } else {
                format!("Value: {}¤", rules::format_number(coin.value()))
            };
            event.lines.push((Text::literal(line), coin.rarity().argb()));
            return;
        }
        if let Some((kind, _)) = rules::parse_card_item(id) {
            let bound = match kind {
                CardKind::BankCard => get_string_component(event.stack, COMPONENT_CARD_ACCOUNT_ID).is_some(),
                CardKind::IdCard => get_string_component(event.stack, COMPONENT_ID_CARD_UUID).is_some(),
                CardKind::AuthorizedCard => get_string_component(event.stack, COMPONENT_AUTHORIZATION_PAIR).is_some(),
            };
            let status = if bound { "Bound" } else { "Blank" };
            let color = if bound { 0xFF55FF55 } else { 0xFFAAAAAA };
            event.lines.push((Text::literal(format!("{}: {status}", kind.label())), color));
        }
    }

    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        if self.has_create.load(Ordering::Relaxed) {
            for &(path, contents) in optional_data::CREATE_DATA {
                event.files.push((path.to_string(), contents.as_bytes().to_vec()));
            }
        }
    }

    fn world_saved(&self, host: &mut dyn ServerHost, _event: &mut WorldSavedEvent) {
        self.state.save(&*host);
    }

    fn world_lifecycle(&self, host: &mut dyn ServerHost, event: &mut WorldLifecycleEvent<'_>) {
        match event.phase {
            WorldPhase::WorldCloseFinal => self.state.close(&*host, true),
            WorldPhase::WorldCloseFailed => self.state.close(&*host, false),
            _ => {}
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

// ============================================================================
// Commands
// ============================================================================

const COMMANDS: [&str; 30] = [
    "numismatics",
    "numismatics help",
    "numismatics view",
    "numismatics view player <player:player>",
    "numismatics view banker <pos:block_pos>",
    "numismatics pay <player:player> <amount:integer>",
    "numismatics pay <player:player> <amount:integer> <coin:word>",
    "numismatics deduct <player:player> <amount:integer>",
    "numismatics deduct <player:player> <amount:integer> <coin:word>",
    "numismatics pay_all <amount:integer>",
    "numismatics pay_all <amount:integer> <coin:word>",
    "numismatics toggle_admin_mode",
    "numismatics admin",
    "numismatics bank deposit <amount:integer>",
    "numismatics bank deposit <amount:integer> <coin:word>",
    "numismatics bank withdraw <amount:integer>",
    "numismatics bank withdraw <amount:integer> <coin:word>",
    "numismatics bank subaccount add <label:word>",
    "numismatics bank subaccount list",
    "numismatics bank subaccount reset <label:word>",
    "numismatics bank subaccount limit <label:word> <amount:integer>",
    "numismatics depositor price <pos:block_pos> <amount:integer>",
    "numismatics depositor price <pos:block_pos> <amount:integer> <coin:word>",
    "numismatics depositor coin <pos:block_pos> <coin:word>",
    "numismatics vendor price <pos:block_pos> <amount:integer>",
    "numismatics vendor price <pos:block_pos> <amount:integer> <coin:word>",
    "numismatics vendor mode <pos:block_pos>",
    "numismatics salepoint price <pos:block_pos> <amount:integer>",
    "numismatics salepoint price <pos:block_pos> <amount:integer> <coin:word>",
    "numismatics salepoint target <pos:block_pos> <target:block_pos>",
];

fn str_or_id_arg<'a>(command: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    command.argument(name).and_then(|v| match v {
        CommandArgumentValue::String(s) => Some(s.as_str()),
        CommandArgumentValue::Id(id) => Some(id.path()),
        _ => None,
    })
}

fn command_dim(host: &dyn ServerHost, dim: DimensionKey) -> String {
    match dim {
        DimensionKey::OVERWORLD => "minecraft:overworld".to_string(),
        DimensionKey::NETHER => "minecraft:the_nether".to_string(),
        DimensionKey::END => "minecraft:the_end".to_string(),
        other => other
            .id(host)
            .unwrap_or_else(|| "minecraft:overworld".to_string()),
    }
}

fn is_op_source(source: &CommandSource) -> bool {
    match source {
        CommandSource::Player { permission, .. } => *permission >= PermissionLevel::Gamemasters,
        _ => true,
    }
}

fn run_command(
    state: &RuntimeState,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<String> {
    let literals: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if literals.first() != Some(&"numismatics") {
        return None;
    }

    let amount = command.argument("amount").and_then(|v| match v {
        CommandArgumentValue::Integer(n) => Some(i64::from(*n)),
        CommandArgumentValue::Long(n) => Some(*n),
        _ => None,
    });
    let coin_name = str_or_id_arg(command, "coin");
    let label = str_or_id_arg(command, "label");

    let Some(action) = rules::parse_command_action(&literals, amount, coin_name, label) else {
        return Some("Invalid /numismatics syntax. Use /numismatics help.".to_string());
    };

    let caller = match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    };
    let is_op = is_op_source(source);

    let msg = match action {
        CommandAction::Help => {
            "Numismatics: view [player|banker] | pay|deduct|pay_all | toggle_admin_mode | bank deposit|withdraw|subaccount <add|list|reset|limit> | depositor price|coin | vendor price|mode | salepoint price|target".to_string()
        }
        CommandAction::ViewSelf => {
            let Some(uuid) = caller else {
                return Some("Console has no personal bank account; use /numismatics view player <player>.".to_string());
            };
            let bal = state.write(&*host, |l| l.get_or_create_player(uuid).total_balance());
            format!("Balance: {} ({}¤)", rules::format_spurs(bal), rules::format_number(bal))
        }
        CommandAction::ViewPlayer => {
            let Some(CommandArgumentValue::Player(target)) = command.argument("player") else {
                return Some("Missing player argument.".to_string());
            };
            let name = target.name(&*host).unwrap_or_else(|| "player".to_string());
            let bal = state.read(&*host, |l| l.balance_of(target.uuid()));
            format!("{name}'s balance: {} ({}¤)", rules::format_spurs(bal), rules::format_number(bal))
        }
        CommandAction::ViewBanker => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some("Missing block position.".to_string());
            };
            let dim = command_dim(&*host, command.dimension);
            let bal = state.read(&*host, |l| {
                l.bankers
                    .get(&(dim, *pos))
                    .map_or(0, |id| l.balance_of(*id))
            });
            format!(
                "Blaze Banker at ({}, {}, {}) balance: {} ({}¤)",
                pos[0], pos[1], pos[2],
                rules::format_spurs(bal),
                rules::format_number(bal)
            )
        }
        CommandAction::Pay { amount, coin } => {
            if !is_op {
                return Some("You need operator permission to run /numismatics pay.".to_string());
            }
            let Some(CommandArgumentValue::Player(target)) = command.argument("player") else {
                return Some("Missing player argument.".to_string());
            };
            let target_name = target.name(&*host).unwrap_or_else(|| "player".to_string());
            let spurs = coin.to_spurs(amount);
            let bal = state.write(&*host, |l| l.pay(target.uuid(), spurs));
            format!(
                "Paid {} ({}¤) to {target_name}. New balance: {}¤",
                coin.format_count(amount),
                rules::format_number(spurs),
                rules::format_number(bal)
            )
        }
        CommandAction::Deduct { amount, coin } => {
            if !is_op {
                return Some("You need operator permission to run /numismatics deduct.".to_string());
            }
            let Some(CommandArgumentValue::Player(target)) = command.argument("player") else {
                return Some("Missing player argument.".to_string());
            };
            let target_name = target.name(&*host).unwrap_or_else(|| "player".to_string());
            let spurs = coin.to_spurs(amount);
            let (ok, bal) = state.write(&*host, |l| {
                let ok = l.deduct(target.uuid(), spurs, false);
                (ok, l.balance_of(target.uuid()))
            });
            if ok {
                format!(
                    "Deducted {} ({}¤) from {target_name}. Remaining: {}¤",
                    coin.format_count(amount),
                    rules::format_number(spurs),
                    rules::format_number(bal)
                )
            } else {
                format!(
                    "Insufficient funds: {target_name} has {}¤ (need {}¤).",
                    rules::format_number(bal),
                    rules::format_number(spurs)
                )
            }
        }
        CommandAction::PayAll { amount, coin } => {
            if !is_op {
                return Some("You need operator permission to run /numismatics pay_all.".to_string());
            }
            let targets: Vec<u128> = host
                .players()
                .server_players()
                .into_iter()
                .map(PlayerRef::uuid)
                .collect();
            let spurs = coin.to_spurs(amount);
            let count = state.write(&*host, |l| l.pay_all(&targets, spurs));
            format!(
                "Paid {} ({}¤) to {count} player(s).",
                coin.format_count(amount),
                rules::format_number(spurs)
            )
        }
        CommandAction::ToggleAdminMode => {
            let Some(uuid) = caller else {
                return Some("Admin mode is per-player.".to_string());
            };
            if !is_op {
                return Some("You need operator permission to toggle admin mode.".to_string());
            }
            let enabled = state.write(&*host, |l| l.toggle_admin_mode(uuid));
            format!(
                "Numismatics admin mode {}.",
                if enabled { "enabled" } else { "disabled" }
            )
        }
        CommandAction::Deposit { amount, coin } => {
            let Some(uuid) = caller else {
                return Some("Only players can deposit coins.".to_string());
            };
            let want = amount.min(u64::from(u32::MAX)) as u32;
            let removed = take(host, uuid, coin.item_id(), want);
            if removed == 0 {
                format!("No {} found in inventory.", coin.plural_name())
            } else {
                let spurs = coin.to_spurs(u64::from(removed));
                let bal = state.write(&*host, |l| l.pay(uuid, spurs));
                format!(
                    "Deposited {} ({}¤). New balance: {}¤",
                    coin.format_count(u64::from(removed)),
                    rules::format_number(spurs),
                    rules::format_number(bal)
                )
            }
        }
        CommandAction::Withdraw { amount, coin } => {
            let Some(uuid) = caller else {
                return Some("Only players can withdraw coins.".to_string());
            };
            let spurs = coin.to_spurs(amount);
            let ok = state.write(&*host, |l| l.deduct(uuid, spurs, false));
            if !ok {
                let bal = state.read(&*host, |l| l.balance_of(uuid));
                format!(
                    "Insufficient funds: have {}¤, need {}¤.",
                    rules::format_number(bal),
                    rules::format_number(spurs)
                )
            } else {
                let give_count = amount.min(u64::from(u32::MAX)) as u32;
                let mut leftover = 0u32;
                if let Some(s) = stack(&*host, coin.item_id(), give_count)
                    && let Some(rem) = give(host, uuid, s)
                {
                    leftover = rem.count();
                }
                if leftover > 0 {
                    state.write(&*host, |l| {
                        l.pay(uuid, coin.to_spurs(u64::from(leftover)));
                    });
                }
                let got = give_count - leftover;
                let bal = state.read(&*host, |l| l.balance_of(uuid));
                format!(
                    "Withdrew {} ({}¤). Remaining balance: {}¤",
                    coin.format_count(u64::from(got)),
                    rules::format_number(coin.to_spurs(u64::from(got))),
                    rules::format_number(bal)
                )
            }
        }
        CommandAction::SubAccountAdd { label } => {
            let Some(uuid) = caller else {
                return Some("Only players have personal sub-accounts.".to_string());
            };
            state.write(&*host, |l| {
                let sub_id = l.alloc_sub_id(uuid);
                l.get_or_create_player(uuid).add_sub_account(sub_id, label.clone());
            });
            format!("Created sub-account '{label}'.")
        }
        CommandAction::SubAccountList => {
            let Some(uuid) = caller else {
                return Some("Only players have personal sub-accounts.".to_string());
            };
            state.read(&*host, |l: &BankLedger| {
                let labels: Vec<String> = l
                    .accounts
                    .get(&uuid)
                    .map(|a| {
                        a.sub_accounts
                            .values()
                            .filter(|s| !s.removed)
                            .map(|s| s.label.clone())
                            .collect()
                    })
                    .unwrap_or_default();
                if labels.is_empty() {
                    "No sub-accounts.".to_string()
                } else {
                    format!("Sub-accounts: {}", labels.join(", "))
                }
            })
        }
        CommandAction::SubAccountReset { label } => {
            let Some(uuid) = caller else {
                return Some("Only players have personal sub-accounts.".to_string());
            };
            let ok = state.write(&*host, |l| {
                l.get_or_create_player(uuid)
                    .find_sub_by_label_mut(&label)
                    .map(|s| s.total_limit.reset_spent())
                    .is_some()
            });
            if ok {
                format!("Reset spending for sub-account '{label}'.")
            } else {
                format!("Sub-account '{label}' not found.")
            }
        }
        CommandAction::SubAccountLimit { label, limit } => {
            let Some(uuid) = caller else {
                return Some("Only players have personal sub-accounts.".to_string());
            };
            let ok = state.write(&*host, |l| {
                l.get_or_create_player(uuid)
                    .find_sub_by_label_mut(&label)
                    .map(|s| s.total_limit.set_limit(Some(limit), false))
                    .is_some()
            });
            if ok {
                format!("Set limit for sub-account '{label}' to {limit}¤.")
            } else {
                format!("Sub-account '{label}' not found.")
            }
        }
        CommandAction::DepositorPrice { amount, coin } => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some("Missing block position.".to_string());
            };
            let dim = command_dim(&*host, command.dimension);
            let spurs = coin.to_spurs(amount).min(u64::from(u32::MAX)) as u32;
            state.write(&*host, |l| {
                let is_admin = is_op || caller.is_some_and(|u| l.is_admin(u));
                let dep = l
                    .depositors
                    .entry((dim, *pos))
                    .or_insert_with(|| DepositorState::new(true, caller));
                if let Some(u) = caller
                    && !dep.is_trusted(u, is_admin)
                {
                    return "You are not trusted on this depositor.".to_string();
                }
                dep.price_spurs = spurs;
                format!(
                    "Set depositor price at ({}, {}, {}) to {} ({}¤).",
                    pos[0], pos[1], pos[2],
                    rules::format_spurs(u64::from(spurs)),
                    rules::format_number(u64::from(spurs))
                )
            })
        }
        CommandAction::DepositorCoin { coin } => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some("Missing block position.".to_string());
            };
            let dim = command_dim(&*host, command.dimension);
            state.write(&*host, |l| {
                let is_admin = is_op || caller.is_some_and(|u| l.is_admin(u));
                let dep = l
                    .depositors
                    .entry((dim, *pos))
                    .or_insert_with(|| DepositorState::new(false, caller));
                if let Some(u) = caller
                    && !dep.is_trusted(u, is_admin)
                {
                    return "You are not trusted on this depositor.".to_string();
                }
                dep.coin_filter = coin;
                format!(
                    "Set depositor coin at ({}, {}, {}) to {} ({}¤).",
                    pos[0], pos[1], pos[2],
                    coin.display_name(),
                    rules::format_number(coin.value())
                )
            })
        }
        CommandAction::VendorPrice { amount, coin } => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some("Missing block position.".to_string());
            };
            let dim = command_dim(&*host, command.dimension);
            let spurs = coin.to_spurs(amount).min(u64::from(u32::MAX)) as u32;
            state.write(&*host, |l| {
                let is_admin = is_op || caller.is_some_and(|u| l.is_admin(u));
                let ven = l
                    .vendors
                    .entry((dim, *pos))
                    .or_insert_with(|| VendorState::new(false, caller));
                if let Some(u) = caller
                    && !ven.is_trusted(u, is_admin)
                {
                    return "You are not trusted on this vendor.".to_string();
                }
                ven.price_spurs = spurs;
                format!(
                    "Set vendor price at ({}, {}, {}) to {} ({}¤).",
                    pos[0], pos[1], pos[2],
                    rules::format_spurs(u64::from(spurs)),
                    rules::format_number(u64::from(spurs))
                )
            })
        }
        CommandAction::VendorModeToggle => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some("Missing block position.".to_string());
            };
            let dim = command_dim(&*host, command.dimension);
            state.write(&*host, |l| {
                let is_admin = is_op || caller.is_some_and(|u| l.is_admin(u));
                let ven = l
                    .vendors
                    .entry((dim, *pos))
                    .or_insert_with(|| VendorState::new(false, caller));
                if let Some(u) = caller
                    && !ven.is_trusted(u, is_admin)
                {
                    return "You are not trusted on this vendor.".to_string();
                }
                ven.mode = ven.mode.toggle();
                format!(
                    "Switched vendor at ({}, {}, {}) to {} mode.",
                    pos[0], pos[1], pos[2],
                    ven.mode.as_str()
                )
            })
        }
        CommandAction::SalepointPrice { amount, coin } => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some("Missing block position.".to_string());
            };
            let dim = command_dim(&*host, command.dimension);
            let spurs = coin.to_spurs(amount).min(u64::from(u32::MAX)) as u32;
            state.write(&*host, |l| {
                let is_admin = is_op || caller.is_some_and(|u| l.is_admin(u));
                let sale = l
                    .salepoints
                    .entry((dim, *pos))
                    .or_insert_with(|| SalepointState::new(caller));
                if let Some(u) = caller
                    && !sale.is_trusted(u, is_admin)
                {
                    return "You are not trusted on this salepoint.".to_string();
                }
                sale.price_spurs = spurs;
                format!(
                    "Set salepoint price at ({}, {}, {}) to {} ({}¤).",
                    pos[0], pos[1], pos[2],
                    rules::format_spurs(u64::from(spurs)),
                    rules::format_number(u64::from(spurs))
                )
            })
        }
        CommandAction::SalepointTarget => {
            let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
                return Some("Missing block position.".to_string());
            };
            let Some(CommandArgumentValue::BlockPos(target)) = command.argument("target") else {
                return Some("Missing target position.".to_string());
            };
            let dim = command_dim(&*host, command.dimension);
            state.write(&*host, |l| {
                let is_admin = is_op || caller.is_some_and(|u| l.is_admin(u));
                let sale = l
                    .salepoints
                    .entry((dim, *pos))
                    .or_insert_with(|| SalepointState::new(caller));
                if let Some(u) = caller
                    && !sale.is_trusted(u, is_admin)
                {
                    return "You are not trusted on this salepoint.".to_string();
                }
                sale.target_pos = Some(*target);
                format!(
                    "Bound salepoint at ({}, {}, {}) to target ({}, {}, {}).",
                    pos[0], pos[1], pos[2],
                    target[0], target[1], target[2]
                )
            })
        }
    };

    Some(msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::prelude::PlayersHost;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("numismatics", Box::new(Numismatics::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(rules::BLOCK_IDS.len(), 7);
            assert_eq!(rules::DYE_COLORS.len(), 16);
        });
    }

    #[test]
    fn commands_pay_view_deduct_admin_and_persist() {
        let entries = vec![ModEntry::new("numismatics", Box::new(Numismatics::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let tmp = std::env::temp_dir().join(format!("numismatics_test_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&tmp);
            host.world_dir = Some(tmp.clone());

            let player = host.join(42, 42);
            player.name = "Tester".into();
            let player_ref = host.player(42).expect("joined player");

            let state = RuntimeState::default();
            let src = CommandSource::Player {
                player: player_ref,
                permission: PermissionLevel::Owners,
            };

            // Pay 2 Cogs (= 128 Spurs)
            let pay_cmd = CommandInvocation::new(
                vec!["numismatics".into(), "pay".into()],
                vec![
                    CommandArgument::new("player".into(), CommandArgumentValue::Player(player_ref)),
                    CommandArgument::new("amount".into(), CommandArgumentValue::Integer(2)),
                    CommandArgument::new("coin".into(), CommandArgumentValue::String("cog".into())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let out = run_command(&state, &mut host, &src, &pay_cmd).unwrap();
            assert!(out.contains("128"), "unexpected output: {out}");

            // View self
            let view_cmd = CommandInvocation::new(
                vec!["numismatics".into(), "view".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let out = run_command(&state, &mut host, &src, &view_cmd).unwrap();
            assert!(out.contains("2 Cogs") && out.contains("128"), "unexpected output: {out}");

            // Deduct 1 Crown (= 512) fails
            let bad_deduct = CommandInvocation::new(
                vec!["numismatics".into(), "deduct".into()],
                vec![
                    CommandArgument::new("player".into(), CommandArgumentValue::Player(player_ref)),
                    CommandArgument::new("amount".into(), CommandArgumentValue::Integer(1)),
                    CommandArgument::new("coin".into(), CommandArgumentValue::String("crown".into())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let out = run_command(&state, &mut host, &src, &bad_deduct).unwrap();
            assert!(out.contains("Insufficient"), "unexpected output: {out}");

            // Admin toggle
            let admin_cmd = CommandInvocation::new(
                vec!["numismatics".into(), "toggle_admin_mode".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let out = run_command(&state, &mut host, &src, &admin_cmd).unwrap();
            assert!(out.contains("enabled"), "unexpected output: {out}");

            // Save and reload on a fresh RuntimeState
            state.save(&host);
            let reloaded = RuntimeState::default();
            let bal = reloaded.read(&host, |l| l.balance_of(42));
            let is_admin = reloaded.read(&host, |l| l.is_admin(42));
            assert_eq!(bal, 128);
            assert!(is_admin);

            let _ = std::fs::remove_dir_all(&tmp);
        });
    }

    #[test]
    fn ownership_check_protects_depositor_and_vendor() {
        let entries = vec![ModEntry::new("numismatics", Box::new(Numismatics::default()))];
        testing::with_mods(entries.into(), || {
            let state = RuntimeState::default();
            let host = FakeHost::new();
            state.write(&host, |ledger| {
                ledger.depositors.insert(
                    ("minecraft:overworld".into(), [1, 64, 2]),
                    DepositorState::new(false, Some(100)),
                );
            });
            let owner_ok = state.read(&host, |l| {
                l.depositors
                    .get(&("minecraft:overworld".into(), [1, 64, 2]))
                    .unwrap()
                    .is_trusted(100, false)
            });
            let stranger_ok = state.read(&host, |l| {
                l.depositors
                    .get(&("minecraft:overworld".into(), [1, 64, 2]))
                    .unwrap()
                    .is_trusted(200, false)
            });
            let admin_ok = state.read(&host, |l| {
                l.depositors
                    .get(&("minecraft:overworld".into(), [1, 64, 2]))
                    .unwrap()
                    .is_trusted(200, true)
            });
            assert!(owner_ok);
            assert!(!stranger_ok);
            assert!(admin_ok);
        });
    }

    #[test]
    fn subaccount_machine_config_and_id_arg_commands() {
        let entries = vec![ModEntry::new("numismatics", Box::new(Numismatics::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let owner = host.join(10, 10);
            owner.name = "Owner".into();
            let owner_ref = host.player(10).expect("owner");
            let stranger = host.join(20, 20);
            stranger.name = "Stranger".into();
            let stranger_ref = host.player(20).expect("stranger");

            let state = RuntimeState::default();
            let owner_src = CommandSource::Player {
                player: owner_ref,
                permission: PermissionLevel::Owners,
            };
            let user_src = CommandSource::Player {
                player: stranger_ref,
                permission: PermissionLevel::All,
            };

            // Verify all COMMANDS placeholders use <name:kind>
            for usage in COMMANDS {
                let mut rest = usage;
                while let Some(start) = rest.find('<') {
                    let end = rest[start..].find('>').expect("unclosed placeholder");
                    let inner = &rest[start + 1..start + end];
                    assert!(inner.contains(':'), "placeholder missing kind in `{usage}`");
                    rest = &rest[start + end + 1..];
                }
            }

            // Non-op cannot execute pay / deduct / pay_all / toggle_admin_mode
            let pay_denied = CommandInvocation::new(
                vec!["numismatics".into(), "pay".into()],
                vec![
                    CommandArgument::new("player".into(), CommandArgumentValue::Player(stranger_ref)),
                    CommandArgument::new("amount".into(), CommandArgumentValue::Integer(1)),
                    CommandArgument::new("coin".into(), CommandArgumentValue::Id(Identifier::parse("cog").unwrap())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &user_src, &pay_denied).unwrap().contains("operator permission"));

            // Op can pay_all using CommandArgumentValue::Id for coin
            let pay_all = CommandInvocation::new(
                vec!["numismatics".into(), "pay_all".into()],
                vec![
                    CommandArgument::new("amount".into(), CommandArgumentValue::Integer(1)),
                    CommandArgument::new("coin".into(), CommandArgumentValue::Id(Identifier::parse("cog").unwrap())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &pay_all).unwrap().contains("2 player(s)"));
            assert_eq!(state.read(&host, |l| l.balance_of(10)), 64);
            assert_eq!(state.read(&host, |l| l.balance_of(20)), 64);

            // Sub-account add / list / limit / reset (using Id arg for label)
            let add_sub = CommandInvocation::new(
                vec!["numismatics".into(), "bank".into(), "subaccount".into(), "add".into()],
                vec![CommandArgument::new("label".into(), CommandArgumentValue::Id(Identifier::parse("fuel").unwrap()))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &add_sub).unwrap().contains("fuel"));

            let list_sub = CommandInvocation::new(
                vec!["numismatics".into(), "bank".into(), "subaccount".into(), "list".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &list_sub).unwrap().contains("fuel"));

            let limit_sub = CommandInvocation::new(
                vec!["numismatics".into(), "bank".into(), "subaccount".into(), "limit".into()],
                vec![
                    CommandArgument::new("label".into(), CommandArgumentValue::String("fuel".into())),
                    CommandArgument::new("amount".into(), CommandArgumentValue::Integer(512)),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &limit_sub).unwrap().contains("512"));

            let reset_sub = CommandInvocation::new(
                vec!["numismatics".into(), "bank".into(), "subaccount".into(), "reset".into()],
                vec![CommandArgument::new("label".into(), CommandArgumentValue::String("fuel".into()))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &reset_sub).unwrap().contains("Reset"));

            // Machine config ownership protection: owner configures, stranger rejected
            let dep_price = CommandInvocation::new(
                vec!["numismatics".into(), "depositor".into(), "price".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([2, 100, 2])),
                    CommandArgument::new("amount".into(), CommandArgumentValue::Integer(3)),
                    CommandArgument::new("coin".into(), CommandArgumentValue::String("cog".into())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &dep_price).unwrap().contains("192"));
            assert!(run_command(&state, &mut host, &user_src, &dep_price).unwrap().contains("not trusted"));

            let dep_coin = CommandInvocation::new(
                vec!["numismatics".into(), "depositor".into(), "coin".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([2, 100, 2])),
                    CommandArgument::new("coin".into(), CommandArgumentValue::String("crown".into())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &dep_coin).unwrap().contains("512"));

            let ven_price = CommandInvocation::new(
                vec!["numismatics".into(), "vendor".into(), "price".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([3, 100, 2])),
                    CommandArgument::new("amount".into(), CommandArgumentValue::Integer(2)),
                    CommandArgument::new("coin".into(), CommandArgumentValue::String("bevel".into())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &ven_price).unwrap().contains("16"));

            let ven_mode = CommandInvocation::new(
                vec!["numismatics".into(), "vendor".into(), "mode".into()],
                vec![CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([3, 100, 2]))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &ven_mode).unwrap().contains("buy"));
            assert!(run_command(&state, &mut host, &user_src, &ven_mode).unwrap().contains("not trusted"));

            let sale_price = CommandInvocation::new(
                vec!["numismatics".into(), "salepoint".into(), "price".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([4, 100, 2])),
                    CommandArgument::new("amount".into(), CommandArgumentValue::Integer(1)),
                    CommandArgument::new("coin".into(), CommandArgumentValue::String("crown".into())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &sale_price).unwrap().contains("512"));

            let sale_target = CommandInvocation::new(
                vec!["numismatics".into(), "salepoint".into(), "target".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([4, 100, 2])),
                    CommandArgument::new("target".into(), CommandArgumentValue::BlockPos([10, 100, 10])),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &sale_target).unwrap().contains("10, 100, 10"));

            // View player + view banker
            let view_p = CommandInvocation::new(
                vec!["numismatics".into(), "view".into(), "player".into()],
                vec![CommandArgument::new("player".into(), CommandArgumentValue::Player(owner_ref))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &view_p).unwrap().contains("Owner's balance"));

            state.write(&host, |l| {
                let id = l.get_or_create_banker("minecraft:overworld", [5, 100, 2], Some(10));
                l.pay(id, 4096);
            });
            let view_b = CommandInvocation::new(
                vec!["numismatics".into(), "view".into(), "banker".into()],
                vec![CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([5, 100, 2]))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(&state, &mut host, &owner_src, &view_b).unwrap().contains("1 Sun"));
        });
    }

    #[test]
    fn optional_data_gates_create_recipes_and_advancements() {
        assert_eq!(optional_data::GATED_RECIPES, 38);
        assert_eq!(optional_data::GATED_ADVANCEMENTS, 54);
        assert_eq!(optional_data::CREATE_DATA.len(), 92);
        for &(path, json_text) in optional_data::CREATE_DATA {
            assert!(path.starts_with("data/numismatics/"), "unexpected path: {path}");
            assert!(!json_text.contains("///"), "unfixed triple slash in {path}");
            if path.starts_with("data/numismatics/advancement/") {
                assert!(json_text.contains("\"recipes\""), "advancement missing 26.4.1 recipes key: {path}");
            }
        }
    }
}
