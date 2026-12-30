//! Pure domain rules for Create: Numismatics (`numismatics`).
//!
//! Zero Horizon types live here so every rule, math invariant, serialization roundtrip,
//! and state machine is unit-tested standalone in `tests/logic/`.
//!
//! Constants and formulas match upstream Create: Numismatics 1.1.0+neoforge-mc1.21.1:
//! - Coin values: Spur=1, Bevel=8, Sprocket=16, Cog=64, Crown=512, Sun=4096
//! - `BankAccount::MAX_STANDARD_BALANCE = 1_073_741_823` (i32::MAX / 2)
//! - Overflow stored in `additional_balance: u64`
//! - Sub-accounts with `Limit` and `AuthorizationType`
//! - Depositors (Andesite exact coin / Brass spur price), Vendors (Sell/Buy + Creative),
//!   Salepoints (price + target + analog output), Blaze Bankers, and dyed Cards.

use std::collections::{BTreeMap, BTreeSet};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "numismatics";

/// Maximum standard 31-bit bank balance before overflowing into `additional_balance`.
/// Matches upstream `BankAccount.MAX_STANDARD_BALANCE` (`1073741823`).
pub const MAX_STANDARD_BALANCE: u64 = 1_073_741_823;

/// Default reference coin (matches upstream `CCommon.referenceCoin = Coin.COG`).
pub const DEFAULT_REFERENCE_COIN: Coin = Coin::Cog;

/// Data component identifiers matching upstream `NumismaticsDataComponents`.
pub const COMPONENT_CARD_ACCOUNT_ID: &str = "numismatics:card_account_id";
pub const COMPONENT_ID_CARD_UUID: &str = "numismatics:id_card_uuid";
pub const COMPONENT_AUTHORIZATION_PAIR: &str = "numismatics:authorization_pair";

/// Block identifiers registered by this port (7 total).
pub const BLOCK_ANDESITE_DEPOSITOR: &str = "numismatics:andesite_depositor";
pub const BLOCK_BRASS_DEPOSITOR: &str = "numismatics:brass_depositor";
pub const BLOCK_BANK_TERMINAL: &str = "numismatics:bank_terminal";
pub const BLOCK_BLAZE_BANKER: &str = "numismatics:blaze_banker";
pub const BLOCK_VENDOR: &str = "numismatics:vendor";
pub const BLOCK_CREATIVE_VENDOR: &str = "numismatics:creative_vendor";
pub const BLOCK_SALEPOINT: &str = "numismatics:salepoint";

/// All 7 blocks in registration order.
pub const BLOCK_IDS: [&str; 7] = [
    BLOCK_ANDESITE_DEPOSITOR,
    BLOCK_BRASS_DEPOSITOR,
    BLOCK_BANK_TERMINAL,
    BLOCK_BLAZE_BANKER,
    BLOCK_VENDOR,
    BLOCK_CREATIVE_VENDOR,
    BLOCK_SALEPOINT,
];

/// Banking Guide item used to convert a `create:blaze_burner` into a `numismatics:blaze_banker`.
pub const ITEM_BANKING_GUIDE: &str = "numismatics:banking_guide";

/// All 16 Minecraft dye colors in canonical upstream order.
pub const DYE_COLORS: [&str; 16] = [
    "white", "orange", "magenta", "light_blue",
    "yellow", "lime", "pink", "gray",
    "light_gray", "cyan", "purple", "blue",
    "brown", "green", "red", "black",
];

/// Validate a Horizon identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

// ============================================================================
// Coins
// ============================================================================

/// Item rarity matching upstream `net.minecraft.world.item.Rarity` assigned to each coin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

impl Rarity {
    /// Hex ARGB tooltip color matching vanilla Minecraft rarity colors.
    pub const fn argb(self) -> u32 {
        match self {
            Rarity::Common => 0xFFFFFFFF,
            Rarity::Uncommon => 0xFFFFFF55,
            Rarity::Rare => 0xFF55FFFF,
            Rarity::Epic => 0xFFFF55FF,
        }
    }
}

/// Currency denominations matching upstream `dev.ithundxr.createnumismatics.content.backend.Coin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Coin {
    Spur = 0,
    Bevel = 1,
    Sprocket = 2,
    Cog = 3,
    Crown = 4,
    Sun = 5,
}

impl Coin {
    /// All coins ordered smallest to largest value.
    pub const ALL: [Coin; 6] = [
        Coin::Spur,
        Coin::Bevel,
        Coin::Sprocket,
        Coin::Cog,
        Coin::Crown,
        Coin::Sun,
    ];

    /// All coins ordered largest to smallest value (used for change breakdown).
    pub const DESCENDING: [Coin; 6] = [
        Coin::Sun,
        Coin::Crown,
        Coin::Cog,
        Coin::Sprocket,
        Coin::Bevel,
        Coin::Spur,
    ];

    /// Value of a single coin in Spurs.
    pub const fn value(self) -> u64 {
        match self {
            Coin::Spur => 1,
            Coin::Bevel => 8,
            Coin::Sprocket => 16,
            Coin::Cog => 64,
            Coin::Crown => 512,
            Coin::Sun => 4096,
        }
    }

    /// Registry path without namespace (`"spur"`, `"bevel"`, etc.).
    pub const fn name(self) -> &'static str {
        match self {
            Coin::Spur => "spur",
            Coin::Bevel => "bevel",
            Coin::Sprocket => "sprocket",
            Coin::Cog => "cog",
            Coin::Crown => "crown",
            Coin::Sun => "sun",
        }
    }

    /// Full namespaced item id (`"numismatics:spur"`, etc.).
    pub const fn item_id(self) -> &'static str {
        match self {
            Coin::Spur => "numismatics:spur",
            Coin::Bevel => "numismatics:bevel",
            Coin::Sprocket => "numismatics:sprocket",
            Coin::Cog => "numismatics:cog",
            Coin::Crown => "numismatics:crown",
            Coin::Sun => "numismatics:sun",
        }
    }

    /// Display name matching upstream `en_us.json`.
    pub const fn display_name(self) -> &'static str {
        match self {
            Coin::Spur => "Spur",
            Coin::Bevel => "Bevel",
            Coin::Sprocket => "Sprocket",
            Coin::Cog => "Cog",
            Coin::Crown => "Crown",
            Coin::Sun => "Sun",
        }
    }

    /// Plural display name matching upstream `en_us.json`.
    pub const fn plural_name(self) -> &'static str {
        match self {
            Coin::Spur => "Spurs",
            Coin::Bevel => "Bevels",
            Coin::Sprocket => "Sprockets",
            Coin::Cog => "Cogs",
            Coin::Crown => "Crowns",
            Coin::Sun => "Suns",
        }
    }

    /// Rarity matching upstream `Coin.java`.
    pub const fn rarity(self) -> Rarity {
        match self {
            Coin::Spur | Coin::Bevel | Coin::Sprocket => Rarity::Common,
            Coin::Cog => Rarity::Uncommon,
            Coin::Crown => Rarity::Rare,
            Coin::Sun => Rarity::Epic,
        }
    }

    /// Private-use bitmap font character matching upstream `assets/minecraft/font/default.json`.
    pub const fn glyph(self) -> char {
        match self {
            Coin::Spur => '\u{f011}',
            Coin::Bevel => '\u{f012}',
            Coin::Sprocket => '\u{f013}',
            Coin::Cog => '\u{f014}',
            Coin::Crown => '\u{f015}',
            Coin::Sun => '\u{f016}',
        }
    }

    /// Look up coin by full item id (`"numismatics:cog"`).
    pub fn from_item_id(id: &str) -> Option<Self> {
        let short = id.strip_prefix("numismatics:").unwrap_or(id);
        Self::from_name(short)
    }

    /// Look up coin by case-insensitive name (`"cog"`, `"COG"`, `"cogs"`).
    pub fn from_name(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "spur" | "spurs" => Some(Coin::Spur),
            "bevel" | "bevels" => Some(Coin::Bevel),
            "sprocket" | "sprockets" => Some(Coin::Sprocket),
            "cog" | "cogs" => Some(Coin::Cog),
            "crown" | "crowns" => Some(Coin::Crown),
            "sun" | "suns" => Some(Coin::Sun),
            _ => None,
        }
    }

    /// Convert `count` coins of this denomination into Spurs (saturating on overflow).
    pub const fn to_spurs(self, count: u64) -> u64 {
        count.saturating_mul(self.value())
    }

    /// Convert a Spur amount into `(whole_coins, remainder_spurs)` for this denomination.
    /// Mirrors upstream `Coin.convert(int)`.
    pub const fn convert(self, spurs: u64) -> (u64, u64) {
        let v = self.value();
        (spurs / v, spurs % v)
    }

    /// Return the coin denomination whose value is closest to `spurs`.
    /// On ties, prefers the higher denomination (matching upstream `<=` comparison in `Coin.closest`).
    pub fn closest(spurs: u64) -> Self {
        let mut best = Coin::Spur;
        let mut best_diff = best.value().abs_diff(spurs);
        for coin in Coin::ALL {
            let diff = coin.value().abs_diff(spurs);
            if diff <= best_diff {
                best = coin;
                best_diff = diff;
            }
        }
        best
    }

    /// Decompose a Spur balance into greedy largest-to-smallest coin counts.
    /// Mirrors upstream `Coin.getCoinsFromSpurAmount(int)`.
    pub fn breakdown(mut spurs: u64) -> [(Coin, u64); 6] {
        let mut out = [(Coin::Spur, 0u64); 6];
        for (idx, coin) in Coin::DESCENDING.iter().copied().enumerate() {
            let (count, rem) = coin.convert(spurs);
            out[idx] = (coin, count);
            spurs = rem;
        }
        out
    }

    /// Format `count` with singular/plural name (e.g., `"1 Cog"`, `"5 Cogs"`).
    pub fn format_count(self, count: u64) -> String {
        if count == 1 {
            format!("1 {}", self.display_name())
        } else {
            format!("{count} {}", self.plural_name())
        }
    }
}

/// Format a Spur balance as a concise human-readable breakdown (e.g., `"1 Crown, 2 Cogs, 5 Spurs"`).
pub fn format_spurs(spurs: u64) -> String {
    if spurs == 0 {
        return "0 Spurs".to_string();
    }
    let parts: Vec<String> = Coin::breakdown(spurs)
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(coin, count)| coin.format_count(count))
        .collect();
    parts.join(", ")
}

/// Format a Spur balance in terms of a chosen coin plus remainder Spurs.
pub fn format_spurs_in_coin(spurs: u64, coin: Coin) -> String {
    let (whole, rem) = coin.convert(spurs);
    if rem == 0 || coin == Coin::Spur {
        format!("{} ({spurs}¤)", coin.format_count(whole))
    } else {
        format!(
            "{} + {} ({spurs}¤)",
            coin.format_count(whole),
            Coin::Spur.format_count(rem)
        )
    }
}

/// Format a number with comma separators (e.g., `1048576` -> `"1,048,576"`).
pub fn format_number(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

// ============================================================================
// Cards
// ============================================================================

/// The 3 dyed card families in Create: Numismatics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardKind {
    /// Bound to a bank account (`numismatics:<color>_card`).
    BankCard,
    /// Bound to a player UUID for trust lists (`numismatics:<color>_id_card`).
    IdCard,
    /// Bound to a `(account_id, sub_account_id)` pair (`numismatics:<color>_authorized_card`).
    AuthorizedCard,
}

impl CardKind {
    pub const fn suffix(self) -> &'static str {
        match self {
            CardKind::BankCard => "_card",
            CardKind::IdCard => "_id_card",
            CardKind::AuthorizedCard => "_authorized_card",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            CardKind::BankCard => "Bank Card",
            CardKind::IdCard => "ID Card",
            CardKind::AuthorizedCard => "Authorized Card",
        }
    }
}

/// Parse an item id into `(CardKind, dye_color)` if it is one of the 48 dyed Numismatics cards.
pub fn parse_card_item(item_id: &str) -> Option<(CardKind, &'static str)> {
    let short = item_id.strip_prefix("numismatics:").unwrap_or(item_id);
    // Check longer suffixes first so `_authorized_card` and `_id_card` do not match `_card`.
    for kind in [CardKind::AuthorizedCard, CardKind::IdCard, CardKind::BankCard] {
        if let Some(color) = short.strip_suffix(kind.suffix())
            && let Some(&canonical) = DYE_COLORS.iter().find(|&&c| c == color)
        {
            return Some((kind, canonical));
        }
    }
    None
}

// ============================================================================
// Accounts, Sub-Accounts & Ledger
// ============================================================================

/// Type of a bank account matching upstream `BankAccount.Type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccountType {
    /// Personal player bank account (no custom label or trust list on the main account).
    Player,
    /// Automated Blaze Banker account (supports custom label, trust list, and sub-accounts).
    BlazeBanker,
}

impl AccountType {
    pub const fn has_label(self) -> bool {
        matches!(self, AccountType::BlazeBanker)
    }

    pub const fn has_trust_list(self) -> bool {
        matches!(self, AccountType::BlazeBanker)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            AccountType::Player => "player",
            AccountType::BlazeBanker => "blaze_banker",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "player" => Some(AccountType::Player),
            "blaze_banker" => Some(AccountType::BlazeBanker),
            _ => None,
        }
    }
}

/// Who may spend from a sub-account (matches upstream `AuthorizationType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AuthorizationType {
    TrustedPlayers,
    TrustedAutomation,
    Anybody,
}

impl AuthorizationType {
    pub const fn as_str(self) -> &'static str {
        match self {
            AuthorizationType::TrustedPlayers => "trusted_players",
            AuthorizationType::TrustedAutomation => "trusted_automation",
            AuthorizationType::Anybody => "anybody",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "trusted_players" => Some(AuthorizationType::TrustedPlayers),
            "trusted_automation" => Some(AuthorizationType::TrustedAutomation),
            "anybody" => Some(AuthorizationType::Anybody),
            _ => None,
        }
    }
}

/// Spending limit on a sub-account (matches upstream `Limit.java`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limit {
    pub max_spend: Option<u64>,
    pub spent: u64,
}

impl Default for Limit {
    fn default() -> Self {
        Self {
            max_spend: None,
            spent: 0,
        }
    }
}

impl Limit {
    pub fn new(max_spend: Option<u64>) -> Self {
        Self {
            max_spend,
            spent: 0,
        }
    }

    pub fn has_limit(&self) -> bool {
        self.max_spend.is_some()
    }

    pub fn remaining(&self) -> Option<u64> {
        self.max_spend.map(|m| m.saturating_sub(self.spent))
    }

    /// Attempt to record `amount` spent against this limit.
    /// If `force` is true, records the spend even if it would exceed `max_spend`.
    pub fn spend(&mut self, amount: u64, force: bool) -> bool {
        if let Some(max) = self.max_spend {
            let next = self.spent.saturating_add(amount);
            if next > max && !force {
                return false;
            }
            self.spent = next;
            true
        } else {
            self.spent = self.spent.saturating_add(amount);
            true
        }
    }

    pub fn set_limit(&mut self, max_spend: Option<u64>, reset_spent: bool) {
        self.max_spend = max_spend;
        if reset_spent {
            self.spent = 0;
        }
    }

    pub fn reset_spent(&mut self) {
        self.spent = 0;
    }
}

/// A delegated sub-account under a `BankAccount` (matches upstream `SubAccount.java`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubAccount {
    pub id: u128,
    pub label: String,
    pub total_limit: Limit,
    pub trust_list: BTreeSet<u128>,
    pub auth_type: AuthorizationType,
    pub removed: bool,
}

impl SubAccount {
    pub fn new(id: u128, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            total_limit: Limit::default(),
            trust_list: BTreeSet::new(),
            auth_type: AuthorizationType::TrustedPlayers,
            removed: false,
        }
    }

    pub fn is_authorized(&self, actor: u128, is_automation: bool) -> bool {
        if self.removed {
            return false;
        }
        match self.auth_type {
            AuthorizationType::Anybody => true,
            AuthorizationType::TrustedAutomation => is_automation || self.trust_list.contains(&actor),
            AuthorizationType::TrustedPlayers => !is_automation && self.trust_list.contains(&actor),
        }
    }
}

/// A persistent bank account matching upstream `BankAccount.java`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BankAccount {
    pub id: u128,
    pub account_type: AccountType,
    /// Displayed standard balance, capped at `MAX_STANDARD_BALANCE`.
    pub balance: u32,
    /// Overflow balance above `MAX_STANDARD_BALANCE`.
    pub additional_balance: u64,
    pub label: Option<String>,
    pub trust_list: BTreeSet<u128>,
    pub sub_accounts: BTreeMap<u128, SubAccount>,
}

impl BankAccount {
    pub fn new(id: u128, account_type: AccountType) -> Self {
        Self {
            id,
            account_type,
            balance: 0,
            additional_balance: 0,
            label: None,
            trust_list: BTreeSet::new(),
            sub_accounts: BTreeMap::new(),
        }
    }

    /// Total Spurs held including overflow `additional_balance`.
    pub fn total_balance(&self) -> u64 {
        u64::from(self.balance).saturating_add(self.additional_balance)
    }

    /// Maximum Spurs withdrawable at once (matches `BankAccount.getMaxWithdrawal`).
    pub fn max_withdrawal(&self) -> u32 {
        self.balance
    }

    /// Set the total balance, splitting overflow above `MAX_STANDARD_BALANCE`.
    pub fn set_balance(&mut self, total: u64) {
        if total > MAX_STANDARD_BALANCE {
            self.balance = MAX_STANDARD_BALANCE as u32;
            self.additional_balance = total - MAX_STANDARD_BALANCE;
        } else {
            self.balance = total as u32;
            self.additional_balance = 0;
        }
    }

    /// Deposit Spurs into the account, storing excess over `MAX_STANDARD_BALANCE` in `additional_balance`.
    pub fn deposit(&mut self, amount: u64) {
        let total = self.total_balance().saturating_add(amount);
        self.set_balance(total);
    }

    /// Deposit a quantity of a specific coin.
    pub fn deposit_coin(&mut self, coin: Coin, count: u64) {
        self.deposit(coin.to_spurs(count));
    }

    /// Deduct Spurs from the account.
    /// If `force` is true and balance is insufficient, drains balance to 0 and still returns true
    /// (matching upstream `BankAccount.deduct(int, boolean)`).
    pub fn deduct(&mut self, amount: u64, force: bool) -> bool {
        let total = self.total_balance();
        if total < amount {
            if force {
                self.balance = 0;
                self.additional_balance = 0;
                return true;
            }
            return false;
        }
        self.set_balance(total - amount);
        true
    }

    /// Deduct a quantity of a specific coin.
    pub fn deduct_coin(&mut self, coin: Coin, count: u64, force: bool) -> bool {
        self.deduct(coin.to_spurs(count), force)
    }

    /// Check whether `player` is directly authorized for this account.
    pub fn is_authorized(&self, player: u128) -> bool {
        self.id == player || self.trust_list.contains(&player)
    }

    /// Add a new sub-account with a deterministic id derived from `(self.id, next_seq)` or explicit id.
    pub fn add_sub_account(&mut self, sub_id: u128, label: impl Into<String>) -> u128 {
        self.sub_accounts.insert(sub_id, SubAccount::new(sub_id, label));
        sub_id
    }

    /// Remove a sub-account and mark it removed.
    pub fn remove_sub_account(&mut self, sub_id: u128) -> Option<SubAccount> {
        let mut sub = self.sub_accounts.remove(&sub_id)?;
        sub.removed = true;
        Some(sub)
    }

    /// Find a sub-account by case-insensitive label.
    pub fn find_sub_by_label(&self, label: &str) -> Option<&SubAccount> {
        let needle = label.trim().to_ascii_lowercase();
        self.sub_accounts
            .values()
            .find(|s| !s.removed && s.label.to_ascii_lowercase() == needle)
    }

    /// Mutable lookup of a sub-account by case-insensitive label.
    pub fn find_sub_by_label_mut(&mut self, label: &str) -> Option<&mut SubAccount> {
        let needle = label.trim().to_ascii_lowercase();
        self.sub_accounts
            .values_mut()
            .find(|s| !s.removed && s.label.to_ascii_lowercase() == needle)
    }

    /// Spend through a sub-account after verifying authorization and spending limit.
    pub fn spend_sub_account(
        &mut self,
        sub_id: u128,
        actor: u128,
        is_automation: bool,
        amount: u64,
        force: bool,
    ) -> Result<(), &'static str> {
        let Some(sub) = self.sub_accounts.get(&sub_id) else {
            return Err("Sub-account not found");
        };
        if !sub.is_authorized(actor, is_automation) {
            return Err("Not authorized for this sub-account");
        }
        if let Some(max) = sub.total_limit.max_spend
            && sub.total_limit.spent.saturating_add(amount) > max
            && !force
        {
            return Err("Sub-account spending limit exceeded");
        }
        if !self.deduct(amount, force) {
            return Err("Insufficient funds");
        }
        if let Some(sub) = self.sub_accounts.get_mut(&sub_id) {
            sub.total_limit.spend(amount, force);
        }
        Ok(())
    }
}

/// Persistent world bank ledger storing all accounts, admin mode toggles, and placed machine states.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BankLedger {
    pub accounts: BTreeMap<u128, BankAccount>,
    pub admins: BTreeSet<u128>,
    pub next_sub_seq: u64,
    pub depositors: BTreeMap<(String, [i32; 3]), DepositorState>,
    pub vendors: BTreeMap<(String, [i32; 3]), VendorState>,
    pub salepoints: BTreeMap<(String, [i32; 3]), SalepointState>,
    pub bankers: BTreeMap<(String, [i32; 3]), u128>,
}

impl BankLedger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Deterministic sub-account id generator (no RNG needed).
    pub fn alloc_sub_id(&mut self, parent_id: u128) -> u128 {
        self.next_sub_seq = self.next_sub_seq.saturating_add(1);
        let hi = (parent_id >> 64) as u64 ^ 0x4E55_4D49_534D_4154;
        (u128::from(hi) << 64) | u128::from(self.next_sub_seq)
    }

    /// Deterministic blaze banker account id derived from `(dimension, pos)`.
    pub fn banker_id_for_pos(dim: &str, pos: [i32; 3]) -> u128 {
        let mut h: u128 = 0xcbf2_9ce4_8422_2325_9e37_79b9_7f4a_7c15;
        for b in dim.bytes() {
            h ^= u128::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3_0000_0000_0100_0001);
        }
        for c in pos {
            h ^= u128::from(c as u32);
            h = h.wrapping_mul(0x0000_0100_0000_01b3_0000_0000_0100_0001);
        }
        // Tag high nibble so synthetic banker IDs stay distinct from standard player UUIDs.
        (h & !(0xF << 124)) | (0xB << 124)
    }

    pub fn get_or_create_player(&mut self, player_id: u128) -> &mut BankAccount {
        self.accounts
            .entry(player_id)
            .or_insert_with(|| BankAccount::new(player_id, AccountType::Player))
    }

    pub fn get_or_create_banker(&mut self, dim: &str, pos: [i32; 3], owner: Option<u128>) -> u128 {
        let key = (dim.to_string(), pos);
        let id = *self
            .bankers
            .entry(key)
            .or_insert_with(|| Self::banker_id_for_pos(dim, pos));
        let acc = self
            .accounts
            .entry(id)
            .or_insert_with(|| BankAccount::new(id, AccountType::BlazeBanker));
        if let Some(o) = owner {
            acc.trust_list.insert(o);
        }
        id
    }

    pub fn balance_of(&self, account_id: u128) -> u64 {
        self.accounts.get(&account_id).map_or(0, BankAccount::total_balance)
    }

    pub fn pay(&mut self, account_id: u128, amount: u64) -> u64 {
        let acc = self.get_or_create_player(account_id);
        acc.deposit(amount);
        acc.total_balance()
    }

    pub fn deduct(&mut self, account_id: u128, amount: u64, force: bool) -> bool {
        self.get_or_create_player(account_id).deduct(amount, force)
    }

    /// Transfer Spurs atomically from `from` to `to`. Returns `Err` if `from` lacks funds.
    pub fn transfer(&mut self, from: u128, to: u128, amount: u64) -> Result<(u64, u64), &'static str> {
        if from == to {
            let bal = self.balance_of(from);
            return Ok((bal, bal));
        }
        if self.balance_of(from) < amount {
            return Err("Insufficient funds");
        }
        self.get_or_create_player(from).deduct(amount, false);
        let new_from = self.balance_of(from);
        let new_to = self.pay(to, amount);
        Ok((new_from, new_to))
    }

    /// Pay `amount` Spurs to every player in `targets`. Returns the count paid.
    pub fn pay_all(&mut self, targets: &[u128], amount: u64) -> usize {
        for &id in targets {
            self.pay(id, amount);
        }
        targets.len()
    }

    pub fn toggle_admin_mode(&mut self, player_id: u128) -> bool {
        if self.admins.remove(&player_id) {
            false
        } else {
            self.admins.insert(player_id);
            true
        }
    }

    pub fn is_admin(&self, player_id: u128) -> bool {
        self.admins.contains(&player_id)
    }

    /// Serialize the entire ledger into a deterministic, human-readable line format (zero extra crates).
    pub fn serialize(&self) -> String {
        let mut out = String::new();
        out.push_str("v1\n");
        out.push_str(&format!("seq {}\n", self.next_sub_seq));
        for &admin in &self.admins {
            out.push_str(&format!("admin {admin:032x}\n"));
        }
        for acc in self.accounts.values() {
            let label = escape_field(acc.label.as_deref().unwrap_or(""));
            let trust: Vec<String> = acc.trust_list.iter().map(|u| format!("{u:032x}")).collect();
            out.push_str(&format!(
                "acc {:032x} {} {} {} {} {}\n",
                acc.id,
                acc.account_type.as_str(),
                acc.balance,
                acc.additional_balance,
                label,
                if trust.is_empty() { "-".to_string() } else { trust.join(",") }
            ));
            for sub in acc.sub_accounts.values() {
                if sub.removed {
                    continue;
                }
                let max = sub
                    .total_limit
                    .max_spend
                    .map_or_else(|| "-".to_string(), |m| m.to_string());
                let strust: Vec<String> = sub.trust_list.iter().map(|u| format!("{u:032x}")).collect();
                out.push_str(&format!(
                    "sub {:032x} {:032x} {} {} {} {} {}\n",
                    acc.id,
                    sub.id,
                    escape_field(&sub.label),
                    max,
                    sub.total_limit.spent,
                    sub.auth_type.as_str(),
                    if strust.is_empty() { "-".to_string() } else { strust.join(",") }
                ));
            }
        }
        for ((dim, pos), id) in &self.bankers {
            out.push_str(&format!(
                "banker {} {} {} {} {:032x}\n",
                escape_field(dim),
                pos[0],
                pos[1],
                pos[2],
                id
            ));
        }
        for ((dim, pos), d) in &self.depositors {
            let owner = d.owner.map_or_else(|| "-".to_string(), |u| format!("{u:032x}"));
            let acct = d.bound_account.map_or_else(|| "-".to_string(), |u| format!("{u:032x}"));
            let sub = d.bound_sub_account.map_or_else(|| "-".to_string(), |u| format!("{u:032x}"));
            out.push_str(&format!(
                "dep {} {} {} {} {} {} {} {} {} {} {}\n",
                escape_field(dim),
                pos[0],
                pos[1],
                pos[2],
                u8::from(d.is_brass),
                u8::from(d.locked),
                d.price_spurs,
                d.coin_filter.name(),
                owner,
                acct,
                format!("{sub} {}", format_uuid_list(&d.trust_list))
            ));
        }
        for ((dim, pos), v) in &self.vendors {
            let owner = v.owner.map_or_else(|| "-".to_string(), |u| format!("{u:032x}"));
            let acct = v.bound_account.map_or_else(|| "-".to_string(), |u| format!("{u:032x}"));
            let item = escape_field(v.selling_item.as_deref().unwrap_or(""));
            out.push_str(&format!(
                "ven {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
                escape_field(dim),
                pos[0],
                pos[1],
                pos[2],
                u8::from(v.creative),
                v.mode.as_str(),
                v.price_spurs,
                v.selling_count,
                v.stock,
                item,
                owner,
                acct,
                format_uuid_list(&v.trust_list)
            ));
        }
        for ((dim, pos), s) in &self.salepoints {
            let owner = s.owner.map_or_else(|| "-".to_string(), |u| format!("{u:032x}"));
            let acct = s.bound_account.map_or_else(|| "-".to_string(), |u| format!("{u:032x}"));
            let target = s
                .target_pos
                .map_or_else(|| "-".to_string(), |t| format!("{},{},{}", t[0], t[1], t[2]));
            out.push_str(&format!(
                "sale {} {} {} {} {} {} {} {} {} {}\n",
                escape_field(dim),
                pos[0],
                pos[1],
                pos[2],
                s.price_spurs,
                s.pending_count,
                target,
                owner,
                acct,
                format_uuid_list(&s.trust_list)
            ));
        }
        out
    }

    /// Deserialize a ledger produced by [`BankLedger::serialize`].
    pub fn deserialize(data: &str) -> Result<Self, &'static str> {
        let mut ledger = BankLedger::new();
        for line in data.lines() {
            let line = line.trim();
            if line.is_empty() || line == "v1" {
                continue;
            }
            let parts: Vec<&str> = line.split(' ').collect();
            match parts[0] {
                "seq" if parts.len() == 2 => {
                    ledger.next_sub_seq = parts[1].parse().map_err(|_| "bad seq")?;
                }
                "admin" if parts.len() == 2 => {
                    ledger.admins.insert(parse_hex_u128(parts[1])?);
                }
                "acc" if parts.len() == 7 => {
                    let id = parse_hex_u128(parts[1])?;
                    let account_type = AccountType::parse(parts[2]).ok_or("bad account type")?;
                    let balance = parts[3].parse().map_err(|_| "bad balance")?;
                    let additional_balance = parts[4].parse().map_err(|_| "bad additional balance")?;
                    let label = unescape_field(parts[5]);
                    let mut acc = BankAccount::new(id, account_type);
                    acc.balance = balance;
                    acc.additional_balance = additional_balance;
                    acc.label = if label.is_empty() { None } else { Some(label) };
                    acc.trust_list = parse_uuid_list(parts[6])?;
                    ledger.accounts.insert(id, acc);
                }
                "sub" if parts.len() == 8 => {
                    let acc_id = parse_hex_u128(parts[1])?;
                    let sub_id = parse_hex_u128(parts[2])?;
                    let label = unescape_field(parts[3]);
                    let max_spend = if parts[4] == "-" {
                        None
                    } else {
                        Some(parts[4].parse().map_err(|_| "bad limit")?)
                    };
                    let spent = parts[5].parse().map_err(|_| "bad spent")?;
                    let auth_type = AuthorizationType::parse(parts[6]).ok_or("bad auth type")?;
                    let trust_list = parse_uuid_list(parts[7])?;
                    if let Some(acc) = ledger.accounts.get_mut(&acc_id) {
                        acc.sub_accounts.insert(
                            sub_id,
                            SubAccount {
                                id: sub_id,
                                label,
                                total_limit: Limit { max_spend, spent },
                                trust_list,
                                auth_type,
                                removed: false,
                            },
                        );
                    }
                }
                "banker" if parts.len() == 6 => {
                    let dim = unescape_field(parts[1]);
                    let pos = parse_pos(&parts[2..5])?;
                    let id = parse_hex_u128(parts[5])?;
                    ledger.bankers.insert((dim, pos), id);
                }
                "dep" if parts.len() == 13 => {
                    let dim = unescape_field(parts[1]);
                    let pos = parse_pos(&parts[2..5])?;
                    let dep = DepositorState {
                        is_brass: parts[5] == "1",
                        locked: parts[6] == "1",
                        price_spurs: parts[7].parse().map_err(|_| "bad price")?,
                        coin_filter: Coin::from_name(parts[8]).ok_or("bad coin")?,
                        owner: parse_opt_hex_u128(parts[9])?,
                        bound_account: parse_opt_hex_u128(parts[10])?,
                        bound_sub_account: parse_opt_hex_u128(parts[11])?,
                        trust_list: parse_uuid_list(parts[12])?,
                    };
                    ledger.depositors.insert((dim, pos), dep);
                }
                "ven" if parts.len() == 14 => {
                    let dim = unescape_field(parts[1]);
                    let pos = parse_pos(&parts[2..5])?;
                    let item = unescape_field(parts[10]);
                    let ven = VendorState {
                        creative: parts[5] == "1",
                        mode: VendorMode::parse(parts[6]).ok_or("bad vendor mode")?,
                        price_spurs: parts[7].parse().map_err(|_| "bad price")?,
                        selling_count: parts[8].parse().map_err(|_| "bad selling count")?,
                        stock: parts[9].parse().map_err(|_| "bad stock")?,
                        selling_item: if item.is_empty() { None } else { Some(item) },
                        owner: parse_opt_hex_u128(parts[11])?,
                        bound_account: parse_opt_hex_u128(parts[12])?,
                        trust_list: parse_uuid_list(parts[13])?,
                    };
                    ledger.vendors.insert((dim, pos), ven);
                }
                "sale" if parts.len() == 11 => {
                    let dim = unescape_field(parts[1]);
                    let pos = parse_pos(&parts[2..5])?;
                    let target_pos = if parts[7] == "-" {
                        None
                    } else {
                        let coords: Vec<&str> = parts[7].split(',').collect();
                        if coords.len() != 3 {
                            return Err("bad salepoint target");
                        }
                        Some([
                            coords[0].parse().map_err(|_| "bad target x")?,
                            coords[1].parse().map_err(|_| "bad target y")?,
                            coords[2].parse().map_err(|_| "bad target z")?,
                        ])
                    };
                    let sale = SalepointState {
                        price_spurs: parts[5].parse().map_err(|_| "bad price")?,
                        pending_count: parts[6].parse().map_err(|_| "bad pending")?,
                        target_pos,
                        owner: parse_opt_hex_u128(parts[8])?,
                        bound_account: parse_opt_hex_u128(parts[9])?,
                        trust_list: parse_uuid_list(parts[10])?,
                    };
                    ledger.salepoints.insert((dim, pos), sale);
                }
                _ => return Err("malformed ledger line"),
            }
        }
        Ok(ledger)
    }
}

fn escape_field(s: &str) -> String {
    if s.is_empty() {
        return "-".to_string();
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '%' => out.push_str("%25"),
            ' ' => out.push_str("%20"),
            '\n' => out.push_str("%0A"),
            '\r' => out.push_str("%0D"),
            '-' if s == "-" => out.push_str("%2D"),
            other => out.push(other),
        }
    }
    out
}

fn unescape_field(s: &str) -> String {
    if s == "-" {
        return String::new();
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = &s[i + 1..i + 3];
            if let Ok(b) = u8::from_str_radix(hex, 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_hex_u128(s: &str) -> Result<u128, &'static str> {
    u128::from_str_radix(s, 16).map_err(|_| "bad uuid hex")
}

fn parse_opt_hex_u128(s: &str) -> Result<Option<u128>, &'static str> {
    if s == "-" {
        Ok(None)
    } else {
        parse_hex_u128(s).map(Some)
    }
}

fn parse_pos(parts: &[&str]) -> Result<[i32; 3], &'static str> {
    Ok([
        parts[0].parse().map_err(|_| "bad x")?,
        parts[1].parse().map_err(|_| "bad y")?,
        parts[2].parse().map_err(|_| "bad z")?,
    ])
}

fn format_uuid_list(set: &BTreeSet<u128>) -> String {
    if set.is_empty() {
        "-".to_string()
    } else {
        set.iter().map(|u| format!("{u:032x}")).collect::<Vec<_>>().join(",")
    }
}

fn parse_uuid_list(s: &str) -> Result<BTreeSet<u128>, &'static str> {
    let mut out = BTreeSet::new();
    if s == "-" {
        return Ok(out);
    }
    for part in s.split(',') {
        out.insert(parse_hex_u128(part)?);
    }
    Ok(out)
}

// ============================================================================
// Block Machines: Depositor, Vendor, Salepoint
// ============================================================================

/// State for `andesite_depositor` (exact coin) and `brass_depositor` (arbitrary Spur price).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepositorState {
    pub is_brass: bool,
    pub owner: Option<u128>,
    pub trust_list: BTreeSet<u128>,
    pub bound_account: Option<u128>,
    pub bound_sub_account: Option<u128>,
    pub price_spurs: u32,
    pub coin_filter: Coin,
    pub locked: bool,
}

impl DepositorState {
    pub fn new(is_brass: bool, owner: Option<u128>) -> Self {
        Self {
            is_brass,
            owner,
            trust_list: BTreeSet::new(),
            bound_account: owner,
            bound_sub_account: None,
            price_spurs: if is_brass { 64 } else { 1 },
            coin_filter: Coin::Spur,
            locked: false,
        }
    }

    pub fn is_trusted(&self, player: u128, is_admin: bool) -> bool {
        is_admin || self.owner == Some(player) || self.trust_list.contains(&player)
    }

    pub fn required_spurs(&self) -> u64 {
        if self.is_brass {
            u64::from(self.price_spurs)
        } else {
            self.coin_filter.value()
        }
    }

    /// Validate a payment of `paid_spurs` (returning excess change in Spurs on success).
    pub fn accept_payment(&self, paid_spurs: u64) -> Result<u64, &'static str> {
        if self.locked {
            return Err("Depositor is locked");
        }
        let required = self.required_spurs();
        if paid_spurs < required {
            return Err("Insufficient payment");
        }
        Ok(paid_spurs - required)
    }
}

/// Trade mode matching upstream `VendorBlockEntity.Mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VendorMode {
    Sell,
    Buy,
}

impl VendorMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            VendorMode::Sell => "sell",
            VendorMode::Buy => "buy",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "sell" => Some(VendorMode::Sell),
            "buy" => Some(VendorMode::Buy),
            _ => None,
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            VendorMode::Sell => VendorMode::Buy,
            VendorMode::Buy => VendorMode::Sell,
        }
    }
}

/// Outcome of a validated vendor trade.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VendorTradeResult {
    pub buyer_delta_spurs: i64,
    pub seller_delta_spurs: i64,
    pub item_id: String,
    pub item_count: u32,
}

/// State for `vendor` and `creative_vendor`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VendorState {
    pub creative: bool,
    pub owner: Option<u128>,
    pub trust_list: BTreeSet<u128>,
    pub bound_account: Option<u128>,
    pub price_spurs: u32,
    pub mode: VendorMode,
    pub selling_item: Option<String>,
    pub selling_count: u32,
    pub stock: u32,
}

impl VendorState {
    pub fn new(creative: bool, owner: Option<u128>) -> Self {
        Self {
            creative,
            owner,
            trust_list: BTreeSet::new(),
            bound_account: owner,
            price_spurs: 64,
            mode: VendorMode::Sell,
            selling_item: None,
            selling_count: 1,
            stock: 0,
        }
    }

    pub fn is_trusted(&self, player: u128, is_admin: bool) -> bool {
        is_admin || self.owner == Some(player) || self.trust_list.contains(&player)
    }

    /// Execute a trade check and mutate stock for non-creative vendors.
    pub fn execute_trade(
        &mut self,
        buyer_balance: u64,
        seller_balance: u64,
        buyer_item_count: u32,
    ) -> Result<VendorTradeResult, &'static str> {
        let item_id = self.selling_item.clone().ok_or("Vendor has no item configured")?;
        let count = self.selling_count.max(1);
        let price = u64::from(self.price_spurs);

        match self.mode {
            VendorMode::Sell => {
                if !self.creative && self.stock < count {
                    return Err("Out of stock");
                }
                if buyer_balance < price {
                    return Err("Insufficient funds");
                }
                if !self.creative {
                    self.stock -= count;
                }
                Ok(VendorTradeResult {
                    buyer_delta_spurs: -(price as i64),
                    seller_delta_spurs: if self.creative { 0 } else { price as i64 },
                    item_id,
                    item_count: count,
                })
            }
            VendorMode::Buy => {
                if buyer_item_count < count {
                    return Err("Insufficient items to sell");
                }
                if !self.creative && seller_balance < price {
                    return Err("Vendor owner has insufficient funds");
                }
                if !self.creative {
                    self.stock = self.stock.saturating_add(count);
                }
                Ok(VendorTradeResult {
                    buyer_delta_spurs: price as i64,
                    seller_delta_spurs: if self.creative { 0 } else { -(price as i64) },
                    item_id,
                    item_count: count,
                })
            }
        }
    }
}

/// State for `salepoint` block (remote purchase controller with redstone comparator output).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SalepointState {
    pub owner: Option<u128>,
    pub trust_list: BTreeSet<u128>,
    pub bound_account: Option<u128>,
    pub price_spurs: u32,
    pub target_pos: Option<[i32; 3]>,
    pub pending_count: u32,
}

impl SalepointState {
    pub fn new(owner: Option<u128>) -> Self {
        Self {
            owner,
            trust_list: BTreeSet::new(),
            bound_account: owner,
            price_spurs: 64,
            target_pos: None,
            pending_count: 0,
        }
    }

    pub fn is_trusted(&self, player: u128, is_admin: bool) -> bool {
        is_admin || self.owner == Some(player) || self.trust_list.contains(&player)
    }

    /// Comparator redstone signal (0..=15) based on pending queued purchases.
    pub fn analog_output(&self) -> u8 {
        self.pending_count.min(15) as u8
    }
}

// ============================================================================
// Placement & Command Parsing
// ============================================================================

/// Convert a player's yaw in degrees into the opposite horizontal facing
/// (so placed terminals, depositors, vendors, and salepoints face the player).
pub fn horizontal_facing_from_yaw(yaw_deg: f32) -> &'static str {
    let normalized = yaw_deg.rem_euclid(360.0);
    if !(45.0..315.0).contains(&normalized) {
        // Looking south (+Z) -> block faces north (-Z)
        "north"
    } else if normalized < 135.0 {
        // Looking west (-X) -> block faces east (+X)
        "east"
    } else if normalized < 225.0 {
        // Looking north (-Z) -> block faces south (+Z)
        "south"
    } else {
        // Looking east (+X) -> block faces west (-X)
        "west"
    }
}

/// Parsed `/numismatics` command action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandAction {
    Help,
    ViewSelf,
    ViewPlayer,
    ViewBanker,
    Pay { amount: u64, coin: Coin },
    Deduct { amount: u64, coin: Coin },
    PayAll { amount: u64, coin: Coin },
    ToggleAdminMode,
    Deposit { amount: u64, coin: Coin },
    Withdraw { amount: u64, coin: Coin },
    SubAccountAdd { label: String },
    SubAccountList,
    SubAccountReset { label: String },
    SubAccountLimit { label: String, limit: u64 },
    DepositorPrice { amount: u64, coin: Coin },
    DepositorCoin { coin: Coin },
    VendorPrice { amount: u64, coin: Coin },
    VendorModeToggle,
    SalepointPrice { amount: u64, coin: Coin },
    SalepointTarget,
}

/// Parse `/numismatics` literal words + optional coin string into a structured action.
pub fn parse_command_action(literals: &[&str], amount: Option<i64>, coin_name: Option<&str>, label: Option<&str>) -> Option<CommandAction> {
    if literals.first() != Some(&"numismatics") {
        return None;
    }
    let coin = match coin_name {
        Some(raw) => Coin::from_name(raw)?,
        None => Coin::Spur,
    };
    let pos_amount = || amount.filter(|&a| a > 0).map(|a| a as u64);

    match &literals[1..] {
        [] | ["help"] => Some(CommandAction::Help),
        ["view"] => Some(CommandAction::ViewSelf),
        ["view", "player"] => Some(CommandAction::ViewPlayer),
        ["view", "banker"] => Some(CommandAction::ViewBanker),
        ["pay"] => Some(CommandAction::Pay {
            amount: pos_amount()?,
            coin,
        }),
        ["deduct"] => Some(CommandAction::Deduct {
            amount: pos_amount()?,
            coin,
        }),
        ["pay_all"] => Some(CommandAction::PayAll {
            amount: pos_amount()?,
            coin,
        }),
        ["toggle_admin_mode"] | ["admin"] => Some(CommandAction::ToggleAdminMode),
        ["bank", "deposit"] => Some(CommandAction::Deposit {
            amount: pos_amount()?,
            coin,
        }),
        ["bank", "withdraw"] => Some(CommandAction::Withdraw {
            amount: pos_amount()?,
            coin,
        }),
        ["bank", "subaccount", "add"] => {
            let trimmed = label?.trim();
            if trimmed.is_empty() {
                return None;
            }
            Some(CommandAction::SubAccountAdd {
                label: trimmed.to_string(),
            })
        }
        ["bank", "subaccount", "list"] => Some(CommandAction::SubAccountList),
        ["bank", "subaccount", "reset"] => {
            let trimmed = label?.trim();
            if trimmed.is_empty() {
                return None;
            }
            Some(CommandAction::SubAccountReset {
                label: trimmed.to_string(),
            })
        }
        ["bank", "subaccount", "limit"] => {
            let trimmed = label?.trim();
            if trimmed.is_empty() {
                return None;
            }
            Some(CommandAction::SubAccountLimit {
                label: trimmed.to_string(),
                limit: amount.filter(|&a| a >= 0)? as u64,
            })
        }
        ["depositor", "price"] => Some(CommandAction::DepositorPrice {
            amount: amount.filter(|&a| a >= 0)? as u64,
            coin,
        }),
        ["depositor", "coin"] => Some(CommandAction::DepositorCoin {
            coin: Coin::from_name(coin_name?)?,
        }),
        ["vendor", "price"] => Some(CommandAction::VendorPrice {
            amount: amount.filter(|&a| a >= 0)? as u64,
            coin,
        }),
        ["vendor", "mode"] => Some(CommandAction::VendorModeToggle),
        ["salepoint", "price"] => Some(CommandAction::SalepointPrice {
            amount: amount.filter(|&a| a >= 0)? as u64,
            coin,
        }),
        ["salepoint", "target"] => Some(CommandAction::SalepointTarget),
        _ => None,
    }
}
