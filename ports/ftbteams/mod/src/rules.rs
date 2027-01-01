//! Pure domain rules for FTB Teams (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Clean-room Rust implementation matching FTB Teams 2101.1.10 (ATM10 Aeronautics) semantics:
//! - Player, Party, and Server team types
//! - Rank hierarchy (`ENEMY=-100`, `NONE=0`, `ALLY=50`, `INVITED=75`, `MEMBER=100`,
//!   `OFFICER=500`, `OWNER=1000`) with exact `is_at_least` logic
//! - Privacy modes (`allies`, `private`, `public`)
//! - Exact built-in properties (`display_name`, `description`, `color`, `free_to_join`,
//!   `max_msg_history_size`, `team_stages`, `lives_remaining`)
//! - Party creation, invites, join/decline, leave, kick, force-add/remove/disband,
//!   ownership transfer, allies, team chat + redirection, message history cap,
//!   team stages, and `limited_lives` server config behavior
//! - Deterministic zero-dependency JSON serialization/deserialization for world persistence

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "ftbteams";

/// Default maximum number of chat messages kept per team.
pub const DEFAULT_MAX_MSG_HISTORY_SIZE: usize = 1000;

/// Default team color (white, `Color4I.WHITE`).
pub const DEFAULT_COLOR: u32 = 0xFFFFFF;

/// Maximum prefix length used when building a team's short name.
pub const SHORT_NAME_MAX_PREFIX: usize = 50;

/// Minimum length for `ftbteams:display_name` (matches regex `.{3,}`).
pub const MIN_DISPLAY_NAME_LEN: usize = 3;

/// Nil UUID (`00000000-0000-0000-0000-000000000000`), used as sender for system messages.
pub const UUID_NIL: u128 = 0;

/// Built-in property keys.
pub const PROP_DISPLAY_NAME: &str = "ftbteams:display_name";
pub const PROP_DESCRIPTION: &str = "ftbteams:description";
pub const PROP_COLOR: &str = "ftbteams:color";
pub const PROP_FREE_TO_JOIN: &str = "ftbteams:free_to_join";
pub const PROP_MAX_MSG_HISTORY_SIZE: &str = "ftbteams:max_msg_history_size";
pub const PROP_TEAM_STAGES: &str = "ftbteams:team_stages";
pub const PROP_LIVES_REMAINING: &str = "ftbteams:lives_remaining";

/// Format a `u128` UUID as standard hyphenated lowercase string.
pub fn format_uuid(u: u128) -> String {
    let b = u.to_be_bytes();
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    )
}

/// Parse a hyphenated or compact 32-hex-digit UUID string.
pub fn parse_uuid(s: &str) -> Option<u128> {
    let clean: String = s.chars().filter(|&c| c != '-').collect();
    if clean.len() != 32 || !clean.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u128::from_str_radix(&clean, 16).ok()
}

/// Format an RGB color (`0xRRGGBB`) as `#RRGGBB`.
pub fn format_color(rgb: u32) -> String {
    format!("#{:06X}", rgb & 0xFFFFFF)
}

/// Parse a color string (`#RRGGBB`, `RRGGBB`, or `0xRRGGBB`).
pub fn parse_color(s: &str) -> Option<u32> {
    let trimmed = s.trim();
    let hex = trimmed
        .strip_prefix('#')
        .or_else(|| trimmed.strip_prefix("0x"))
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

/// Convert HSB (`h` in `[0, 1)`, `s` and `b` in `[0, 1]`) to packed `0xRRGGBB`.
/// Matches `FTBTUtils.randomColor()` which calls `Color4I.hsb(hue, 0.65f, 1.0f)`.
pub fn hsb_to_rgb(hue: f32, sat: f32, bri: f32) -> u32 {
    let s = sat.clamp(0.0, 1.0);
    let v = bri.clamp(0.0, 1.0);
    if s == 0.0 {
        let c = (v * 255.0).round() as u32;
        return (c << 16) | (c << 8) | c;
    }
    let h = (hue.rem_euclid(1.0)) * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    let ri = (r * 255.0).round() as u32;
    let gi = (g * 255.0).round() as u32;
    let bi = (b * 255.0).round() as u32;
    (ri << 16) | (gi << 8) | bi
}

/// Check if an id string is a valid Horizon identifier/namespace component.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Team categories matching Java `TeamType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TeamType {
    Player,
    Party,
    Server,
}

impl TeamType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Party => "party",
            Self::Server => "server",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "player" => Some(Self::Player),
            "party" => Some(Self::Party),
            "server" => Some(Self::Server),
            _ => None,
        }
    }

    /// Minecraft text color name matching `TeamType.getColor()`.
    pub fn color_name(self) -> &'static str {
        match self {
            Self::Player => "gray",
            Self::Party => "aqua",
            Self::Server => "light_purple",
        }
    }
}

impl fmt::Display for TeamType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Player rank within a team, matching Java `TeamRank` powers and `isAtLeast` logic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TeamRank {
    Enemy,
    None,
    Ally,
    Invited,
    Member,
    Officer,
    Owner,
}

impl TeamRank {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Enemy => "enemy",
            Self::None => "none",
            Self::Ally => "ally",
            Self::Invited => "invited",
            Self::Member => "member",
            Self::Officer => "officer",
            Self::Owner => "owner",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "enemy" => Some(Self::Enemy),
            "none" => Some(Self::None),
            "ally" => Some(Self::Ally),
            "invited" => Some(Self::Invited),
            "member" => Some(Self::Member),
            "officer" => Some(Self::Officer),
            "owner" => Some(Self::Owner),
            _ => None,
        }
    }

    /// Exact power value from `TeamRank.java`.
    pub const fn power(self) -> i32 {
        match self {
            Self::Enemy => -100,
            Self::None => 0,
            Self::Ally => 50,
            Self::Invited => 75,
            Self::Member => 100,
            Self::Officer => 500,
            Self::Owner => 1000,
        }
    }

    /// Exact `TeamRank.isAtLeast(other)` semantics:
    /// negative targets match `self.power <= other.power`, non-negative match `self.power >= other.power`.
    pub const fn is_at_least(self, other: Self) -> bool {
        if other.power() >= 0 {
            self.power() >= other.power()
        } else {
            self.power() <= other.power()
        }
    }

    pub const fn is_enemy_or_worse(self) -> bool {
        self.is_at_least(Self::Enemy)
    }
    pub const fn is_none_or_better(self) -> bool {
        self.is_at_least(Self::None)
    }
    pub const fn is_ally_or_better(self) -> bool {
        self.is_at_least(Self::Ally)
    }
    pub const fn is_invited_or_better(self) -> bool {
        self.is_at_least(Self::Invited)
    }
    pub const fn is_member_or_better(self) -> bool {
        self.is_at_least(Self::Member)
    }
    pub const fn is_officer_or_better(self) -> bool {
        self.is_at_least(Self::Officer)
    }
    pub const fn is_owner(self) -> bool {
        self.is_at_least(Self::Owner)
    }
}

impl fmt::Display for TeamRank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Privacy mode enum matching Java `PrivacyMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum PrivacyMode {
    #[default]
    Allies,
    Private,
    Public,
}

impl PrivacyMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allies => "allies",
            Self::Private => "private",
            Self::Public => "public",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "allies" => Some(Self::Allies),
            "private" => Some(Self::Private),
            "public" => Some(Self::Public),
            _ => None,
        }
    }
}

impl fmt::Display for PrivacyMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Built-in team properties matching `TeamProperties.java`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamProperties {
    pub display_name: String,
    pub description: String,
    pub color: u32,
    pub free_to_join: bool,
    pub max_msg_history_size: usize,
    pub team_stages: BTreeSet<String>,
    pub lives_remaining: u32,
    pub extra_properties: BTreeMap<String, String>,
}

impl Default for TeamProperties {
    fn default() -> Self {
        Self {
            display_name: String::new(),
            description: String::new(),
            color: DEFAULT_COLOR,
            free_to_join: false,
            max_msg_history_size: DEFAULT_MAX_MSG_HISTORY_SIZE,
            team_stages: BTreeSet::new(),
            lives_remaining: 0,
            extra_properties: BTreeMap::new(),
        }
    }
}

impl TeamProperties {
    /// Returns whether a regular team owner may edit this property via `/ftbteams party settings`.
    pub fn is_player_editable(key: &str) -> bool {
        matches!(
            key,
            PROP_DISPLAY_NAME
                | PROP_DESCRIPTION
                | PROP_COLOR
                | PROP_FREE_TO_JOIN
                | PROP_MAX_MSG_HISTORY_SIZE
        )
    }

    /// Returns whether a property is hidden from default player settings listings.
    pub fn is_hidden(key: &str) -> bool {
        matches!(key, PROP_TEAM_STAGES | PROP_LIVES_REMAINING)
    }

    /// Read a property formatted as a string.
    pub fn get_str(&self, key: &str) -> Option<String> {
        match key {
            PROP_DISPLAY_NAME => Some(self.display_name.clone()),
            PROP_DESCRIPTION => Some(self.description.clone()),
            PROP_COLOR => Some(format_color(self.color)),
            PROP_FREE_TO_JOIN => Some(self.free_to_join.to_string()),
            PROP_MAX_MSG_HISTORY_SIZE => Some(self.max_msg_history_size.to_string()),
            PROP_TEAM_STAGES => {
                let list: Vec<&str> = self.team_stages.iter().map(String::as_str).collect();
                Some(format!("[{}]", list.join(", ")))
            }
            PROP_LIVES_REMAINING => Some(self.lives_remaining.to_string()),
            other => self.extra_properties.get(other).cloned(),
        }
    }

    /// Set a property from its string representation, validating constraints.
    pub fn set_from_str(
        &mut self,
        key: &str,
        value: &str,
        is_admin: bool,
    ) -> Result<String, TeamError> {
        if !is_admin && !Self::is_player_editable(key) {
            return if matches!(key, PROP_TEAM_STAGES | PROP_LIVES_REMAINING) {
                Err(TeamError::PropertyNotEditable(key.to_owned()))
            } else {
                Err(TeamError::InvalidProperty(key.to_owned()))
            };
        }
        match key {
            PROP_DISPLAY_NAME => {
                if value.chars().count() < MIN_DISPLAY_NAME_LEN {
                    return Err(TeamError::InvalidPropertyValue(format!(
                        "{key} must be at least {MIN_DISPLAY_NAME_LEN} characters"
                    )));
                }
                self.display_name = value.to_owned();
                Ok(self.display_name.clone())
            }
            PROP_DESCRIPTION => {
                self.description = value.to_owned();
                Ok(self.description.clone())
            }
            PROP_COLOR => {
                let rgb = parse_color(value).ok_or_else(|| {
                    TeamError::InvalidPropertyValue(format!(
                        "{key} expects a hex RGB color like #RRGGBB"
                    ))
                })?;
                self.color = rgb;
                Ok(format_color(rgb))
            }
            PROP_FREE_TO_JOIN => {
                let v = match value.trim().to_ascii_lowercase().as_str() {
                    "true" | "1" | "yes" | "on" => true,
                    "false" | "0" | "no" | "off" => false,
                    _ => {
                        return Err(TeamError::InvalidPropertyValue(format!(
                            "{key} expects true or false"
                        )))
                    }
                };
                self.free_to_join = v;
                Ok(v.to_string())
            }
            PROP_MAX_MSG_HISTORY_SIZE => {
                let n = value.trim().parse::<usize>().map_err(|_| {
                    TeamError::InvalidPropertyValue(format!("{key} expects a non-negative integer"))
                })?;
                self.max_msg_history_size = n;
                Ok(n.to_string())
            }
            PROP_LIVES_REMAINING => {
                let n = value.trim().parse::<u32>().map_err(|_| {
                    TeamError::InvalidPropertyValue(format!("{key} expects a non-negative integer"))
                })?;
                self.lives_remaining = n;
                Ok(n.to_string())
            }
            PROP_TEAM_STAGES => {
                let trimmed = value.trim();
                self.team_stages.clear();
                if !trimmed.is_empty() {
                    for part in trimmed.split(',') {
                        let s = part.trim();
                        if !s.is_empty() {
                            self.team_stages.insert(s.to_owned());
                        }
                    }
                }
                self.get_str(PROP_TEAM_STAGES).ok_or_else(|| TeamError::InvalidProperty(key.to_owned()))
            }
            other if is_admin && is_valid_id(other) => {
                self.extra_properties.insert(other.to_owned(), value.to_owned());
                Ok(value.to_owned())
            }
            other => Err(TeamError::InvalidProperty(other.to_owned())),
        }
    }

    /// All built-in property keys in deterministic order.
    pub fn builtin_keys() -> &'static [&'static str] {
        &[
            PROP_DISPLAY_NAME,
            PROP_DESCRIPTION,
            PROP_COLOR,
            PROP_FREE_TO_JOIN,
            PROP_MAX_MSG_HISTORY_SIZE,
            PROP_TEAM_STAGES,
            PROP_LIVES_REMAINING,
        ]
    }
}

/// Server configuration matching `ServerConfig.java`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ServerConfig {
    /// If > 0, party teams start with this many limited lives.
    pub limited_lives: u32,
}

impl ServerConfig {
    pub fn limited_lives_opt(&self) -> Option<u32> {
        (self.limited_lives > 0).then_some(self.limited_lives)
    }
}

/// A single message in a team's history (`TeamMessageImpl`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamMessage {
    pub sender: u128,
    pub date_ms: u64,
    pub text: String,
}

/// A player/party/server team instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Team {
    pub id: u128,
    pub team_type: TeamType,
    pub owner: u128,
    pub properties: TeamProperties,
    pub ranks: BTreeMap<u128, TeamRank>,
    pub message_history: Vec<TeamMessage>,
    pub extra_data: BTreeMap<String, String>,
    pub valid: bool,
}

impl Team {
    pub fn new(id: u128, team_type: TeamType, owner: u128) -> Self {
        Self {
            id,
            team_type,
            owner,
            properties: TeamProperties::default(),
            ranks: BTreeMap::new(),
            message_history: Vec::new(),
            extra_data: BTreeMap::new(),
            valid: true,
        }
    }

    pub fn display_name(&self) -> &str {
        &self.properties.display_name
    }

    pub fn description(&self) -> &str {
        &self.properties.description
    }

    pub fn color(&self) -> u32 {
        self.properties.color
    }

    pub fn is_free_to_join(&self) -> bool {
        self.properties.free_to_join
    }

    pub fn max_message_history_size(&self) -> usize {
        self.properties.max_msg_history_size
    }

    /// Exact match to `AbstractTeamBase.getShortName()`:
    /// non-word characters replaced with `_`, truncated to 50 chars, then `#` + first 8 hex chars of UUID.
    pub fn short_name(&self) -> String {
        let sanitized: String = self
            .properties
            .display_name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .take(SHORT_NAME_MAX_PREFIX)
            .collect();
        let uuid_prefix = &format_uuid(self.id)[..8];
        format!("{sanitized}#{uuid_prefix}")
    }

    pub fn is_owner(&self, player: u128) -> bool {
        self.owner != UUID_NIL && self.owner == player
    }

    /// Exact `getRankForPlayer` logic: owner overrides map; absent players get `Invited` if `free_to_join`, else `None`.
    pub fn rank_for_player(&self, player: u128) -> TeamRank {
        if self.team_type == TeamType::Party && self.is_owner(player) {
            return TeamRank::Owner;
        }
        if let Some(&rank) = self.ranks.get(&player) {
            return rank;
        }
        if self.is_free_to_join() {
            TeamRank::Invited
        } else {
            TeamRank::None
        }
    }

    pub fn is_member(&self, player: u128) -> bool {
        self.rank_for_player(player).is_member_or_better()
    }

    pub fn is_ally_or_better(&self, player: u128) -> bool {
        self.rank_for_player(player).is_ally_or_better()
    }

    pub fn is_officer_or_better(&self, player: u128) -> bool {
        self.rank_for_player(player).is_officer_or_better()
    }

    pub fn is_invited(&self, player: u128) -> bool {
        self.rank_for_player(player).is_invited_or_better()
    }

    pub fn players_by_rank(&self, min_rank: TeamRank) -> Vec<(u128, TeamRank)> {
        let mut out = Vec::new();
        if self.team_type == TeamType::Party
            && self.owner != UUID_NIL
            && TeamRank::Owner.is_at_least(min_rank)
        {
            out.push((self.owner, TeamRank::Owner));
        }
        for (&uid, &rank) in &self.ranks {
            if self.team_type == TeamType::Party && uid == self.owner {
                continue;
            }
            if rank.is_at_least(min_rank) {
                out.push((uid, rank));
            }
        }
        out
    }

    pub fn members(&self) -> Vec<u128> {
        self.players_by_rank(TeamRank::Member)
            .into_iter()
            .map(|(id, _)| id)
            .collect()
    }

    pub fn allies(&self) -> Vec<u128> {
        self.ranks
            .iter()
            .filter_map(|(&id, &rank)| (rank == TeamRank::Ally).then_some(id))
            .collect()
    }

    /// Add a message and enforce `max_msg_history_size` from the front (matching Java `removeFirst`).
    pub fn add_message(&mut self, msg: TeamMessage) {
        self.message_history.push(msg);
        self.trim_message_history();
    }

    pub fn trim_message_history(&mut self) {
        let cap = self.properties.max_msg_history_size;
        if self.message_history.len() > cap {
            let excess = self.message_history.len() - cap;
            self.message_history.drain(0..excess);
        }
    }
}

/// Cached known player state mapping player UUID -> active team ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownPlayer {
    pub player_name: String,
    pub team_id: u128,
    pub online: bool,
}

/// Structured domain events emitted by mutating `TeamManager` operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TeamEvent {
    TeamCreated {
        team_id: u128,
        team_type: TeamType,
        display_name: String,
    },
    TeamDeleted {
        team_id: u128,
        display_name: String,
    },
    PlayerJoinedParty {
        party_id: u128,
        player_id: u128,
    },
    PlayerLeftParty {
        party_id: u128,
        player_id: u128,
        kicked: bool,
    },
    PlayerChangedTeam {
        player_id: u128,
        prev_team: Option<u128>,
        new_team: u128,
    },
    OwnershipTransferred {
        party_id: u128,
        old_owner: u128,
        new_owner: u128,
    },
    MemberPromoted {
        party_id: u128,
        player_id: u128,
    },
    MemberDemoted {
        party_id: u128,
        player_id: u128,
    },
    PropertyChanged {
        team_id: u128,
        key: String,
        value: String,
    },
    AllyChanged {
        team_id: u128,
        target_id: u128,
        added: bool,
    },
    MessageSent {
        team_id: u128,
        sender: u128,
        text: String,
    },
    StageChanged {
        team_id: u128,
        stage: String,
        added: bool,
    },
    LifeLost {
        party_id: u128,
        remaining: u32,
        max_lives: u32,
    },
    KickedNoLives {
        party_id: u128,
        player_id: u128,
        disbanded: bool,
    },
}

/// Explicit errors for FTB Teams operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TeamError {
    PlayerAlreadyInParty,
    NotInParty,
    NotFound(String),
    InvalidTeamType { expected: TeamType, actual: TeamType },
    InvalidRank { required: TeamRank, actual: TeamRank },
    NotInvited,
    NoLivesRemaining,
    AlreadyMember,
    AlreadyOwner,
    TargetAlreadyInParty,
    CannotKickOwner,
    CannotKickEqualOrHigher,
    OwnerCantLeave,
    NotMember(String),
    NotOfficer(String),
    CannotTransferToNonMember,
    InvalidProperty(String),
    PropertyNotEditable(String),
    InvalidPropertyValue(String),
    NoEligibleOwner,
    EmptyMessage,
}

impl fmt::Display for TeamError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PlayerAlreadyInParty => f.write_str("Leave your current party before creating or joining another."),
            Self::NotInParty => f.write_str("You are not in a party!"),
            Self::NotFound(q) => write!(f, "Team or player not found: {q}"),
            Self::InvalidTeamType { expected, actual } => {
                write!(f, "Expected {expected} team, got {actual} team")
            }
            Self::InvalidRank { required, actual } => {
                write!(f, "Requires rank {required} or better (current: {actual})")
            }
            Self::NotInvited => f.write_str("You have not been invited to join that party!"),
            Self::NoLivesRemaining => {
                f.write_str("This party has no lives remaining and cannot accept new members!")
            }
            Self::AlreadyMember => f.write_str("Already a member of this party!"),
            Self::AlreadyOwner => f.write_str("Already owner!"),
            Self::TargetAlreadyInParty => f.write_str("That player is already in a party!"),
            Self::CannotKickOwner => f.write_str("Cannot kick the party owner!"),
            Self::CannotKickEqualOrHigher => {
                f.write_str("Cannot kick a member of equal or higher rank!")
            }
            Self::OwnerCantLeave => {
                f.write_str("Hand over team leadership first before exiting.")
            }
            Self::NotMember(name) => {
                write!(f, "{name} is not a member of this party (or is already an officer/owner)!")
            }
            Self::NotOfficer(name) => {
                write!(f, "{name} is not an officer of this party!")
            }
            Self::CannotTransferToNonMember => {
                f.write_str("Target player is not a member of this party!")
            }
            Self::InvalidProperty(k) => write!(f, "Unknown team property: {k}"),
            Self::PropertyNotEditable(k) => write!(f, "Property is not player-editable: {k}"),
            Self::InvalidPropertyValue(msg) => write!(f, "Invalid property value: {msg}"),
            Self::NoEligibleOwner => f.write_str("No eligible member to promote to owner!"),
            Self::EmptyMessage => f.write_str("Message cannot be empty!"),
        }
    }
}

/// Deterministic SplitMix64 helper for generating team UUIDs and vibrant party colors
/// without external RNG crates or wall-clock nondeterminism.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Pure-Rust server-side manager matching `TeamManagerImpl`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TeamManager {
    pub server_id: u128,
    pub teams: BTreeMap<u128, Team>,
    pub known_players: BTreeMap<u128, KnownPlayer>,
    pub chat_redirected: BTreeSet<u128>,
    pub extra_data: BTreeMap<String, String>,
    pub config: ServerConfig,
    pub next_seed: u64,
    pub dirty: bool,
    /// The world's file could not be read, so it must not be written over.
    pub unread: bool,
}

impl Default for TeamManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TeamManager {
    pub fn new() -> Self {
        let mut mgr = Self {
            server_id: UUID_NIL,
            teams: BTreeMap::new(),
            known_players: BTreeMap::new(),
            chat_redirected: BTreeSet::new(),
            extra_data: BTreeMap::new(),
            config: ServerConfig::default(),
            next_seed: 0x4654_4254_4541_4D53, // "FTBTEAMS"
            dirty: false,
            unread: false,
        };
        mgr.server_id = mgr.next_uuid();
        mgr
    }

    /// Persistent server UUID (matches `TeamManagerImpl.getId()`).
    pub fn server_id(&mut self) -> u128 {
        if self.server_id == UUID_NIL {
            self.server_id = self.next_uuid();
            self.dirty = true;
        }
        self.server_id
    }

    /// Generate a deterministic RFC-4122-shaped v4 UUID.
    pub fn next_uuid(&mut self) -> u128 {
        let hi = splitmix64(&mut self.next_seed);
        let lo = splitmix64(&mut self.next_seed);
        let mut id = ((hi as u128) << 64) | (lo as u128);
        // Set version 4 and variant 10xx bits.
        id = (id & !(0xF << 76)) | (0x4 << 76);
        id = (id & !(0x3 << 62)) | (0x2 << 62);
        if id == UUID_NIL || self.teams.contains_key(&id) {
            return self.next_uuid();
        }
        id
    }

    /// Generate a deterministic vibrant color matching `FTBTUtils.randomColor()`.
    pub fn next_color(&mut self) -> u32 {
        let r = splitmix64(&mut self.next_seed);
        let hue = ((r >> 11) as f64 / ((1u64 << 53) as f64)) as f32;
        hsb_to_rgb(hue, 0.65, 1.0)
    }

    /// Exact `FTBTUtils.getDefaultPartyName()`.
    pub fn default_party_name(&self, owner_uuid: u128) -> String {
        let name = self
            .known_players
            .get(&owner_uuid)
            .map(|p| p.player_name.clone())
            .unwrap_or_else(|| format_uuid(owner_uuid));
        format!("{name}'s Party")
    }

    /// Human-friendly name for a player UUID (or short UUID if unknown).
    pub fn player_name(&self, uuid: u128) -> String {
        if uuid == UUID_NIL {
            return "System".to_owned();
        }
        self.known_players
            .get(&uuid)
            .map(|p| p.player_name.clone())
            .unwrap_or_else(|| format_uuid(uuid))
    }

    /// Ensure a player has a personal `PlayerTeam` and is registered as known/online.
    pub fn player_logged_in(&mut self, uuid: u128, name: &str) -> Vec<TeamEvent> {
        let mut events = Vec::new();
        let existing_player_team = self.teams.contains_key(&uuid);
        if !existing_player_team {
            let mut team = Team::new(uuid, TeamType::Player, uuid);
            team.properties.display_name = name.to_owned();
            team.properties.color = self.next_color();
            team.ranks.insert(uuid, TeamRank::Owner);
            self.teams.insert(uuid, team);
            events.push(TeamEvent::TeamCreated {
                team_id: uuid,
                team_type: TeamType::Player,
                display_name: name.to_owned(),
            });
            self.dirty = true;
        } else if let Some(t) = self.teams.get_mut(&uuid) {
            if t.team_type == TeamType::Player && t.properties.display_name != name {
                t.properties.display_name = name.to_owned();
                self.dirty = true;
            }
        }

        match self.known_players.get_mut(&uuid) {
            Some(kp) => {
                if kp.player_name != name {
                    kp.player_name = name.to_owned();
                    self.dirty = true;
                }
                if !kp.online {
                    kp.online = true;
                }
                // Repair dangling team reference if a party disappeared externally.
                if !self.teams.contains_key(&kp.team_id) {
                    let prev = kp.team_id;
                    kp.team_id = uuid;
                    events.push(TeamEvent::PlayerChangedTeam {
                        player_id: uuid,
                        prev_team: Some(prev),
                        new_team: uuid,
                    });
                    self.dirty = true;
                }
            }
            None => {
                self.known_players.insert(
                    uuid,
                    KnownPlayer {
                        player_name: name.to_owned(),
                        team_id: uuid,
                        online: true,
                    },
                );
                events.push(TeamEvent::PlayerChangedTeam {
                    player_id: uuid,
                    prev_team: None,
                    new_team: uuid,
                });
                self.dirty = true;
            }
        }
        events
    }

    pub fn player_logged_out(&mut self, uuid: u128) {
        if let Some(kp) = self.known_players.get_mut(&uuid) {
            kp.online = false;
        }
    }

    pub fn get_team(&self, id: u128) -> Option<&Team> {
        self.teams.get(&id).filter(|t| t.valid)
    }

    pub fn get_team_mut(&mut self, id: u128) -> Option<&mut Team> {
        self.teams.get_mut(&id).filter(|t| t.valid)
    }

    pub fn get_player_team_id(&self, player: u128) -> Option<u128> {
        self.known_players
            .get(&player)
            .map(|kp| kp.team_id)
            .filter(|id| self.teams.contains_key(id))
            .or_else(|| self.teams.contains_key(&player).then_some(player))
    }

    pub fn get_team_for_player(&self, player: u128) -> Option<&Team> {
        self.get_player_team_id(player).and_then(|id| self.get_team(id))
    }

    pub fn is_in_party(&self, player: u128) -> bool {
        self.get_team_for_player(player)
            .is_some_and(|t| t.team_type == TeamType::Party)
    }

    pub fn are_players_in_same_team(&self, a: u128, b: u128) -> bool {
        match (self.get_player_team_id(a), self.get_player_team_id(b)) {
            (Some(ta), Some(tb)) => ta == tb,
            _ => false,
        }
    }

    pub fn list_teams(&self, filter: Option<TeamType>) -> Vec<&Team> {
        let mut out: Vec<&Team> = self
            .teams
            .values()
            .filter(|t| t.valid && filter.is_none_or(|f| t.team_type == f))
            .collect();
        out.sort_by(|a, b| a.short_name().cmp(&b.short_name()));
        out
    }

    /// Resolve a player UUID by exact UUID or case-insensitive username.
    pub fn resolve_player(&self, query: &str) -> Option<u128> {
        let q = query.trim();
        if let Some(u) = parse_uuid(q) {
            return self.known_players.contains_key(&u).then_some(u);
        }
        self.known_players
            .iter()
            .find(|(_, kp)| kp.player_name.eq_ignore_ascii_case(q))
            .map(|(&uid, _)| uid)
    }

    /// Resolve a team by UUID, exact/case-insensitive short name, display name,
    /// short-name `#prefix`, or known player name.
    pub fn resolve_team(&self, query: &str) -> Option<u128> {
        let q = query.trim().trim_matches('"');
        if q.is_empty() {
            return None;
        }
        if let Some(u) = parse_uuid(q) {
            if self.get_team(u).is_some() {
                return Some(u);
            }
        }
        let q_low = q.to_ascii_lowercase();
        // 1. Exact short name (case-insensitive)
        if let Some(t) = self
            .teams
            .values()
            .find(|t| t.valid && t.short_name().eq_ignore_ascii_case(q))
        {
            return Some(t.id);
        }
        // 2. Exact display name (case-insensitive)
        if let Some(t) = self
            .teams
            .values()
            .find(|t| t.valid && t.display_name().to_ascii_lowercase() == q_low)
        {
            return Some(t.id);
        }
        // 3. Player name -> their current active team
        if let Some(uid) = self.resolve_player(q) {
            if let Some(tid) = self.get_player_team_id(uid) {
                return Some(tid);
            }
        }
        // 4. Short name prefix before `#` or UUID prefix (8+ hex chars)
        if let Some(t) = self.teams.values().find(|t| {
            t.valid
                && (t.short_name().to_ascii_lowercase().starts_with(&q_low)
                    || (q_low.len() >= 8 && format_uuid(t.id).starts_with(&q_low)))
        }) {
            return Some(t.id);
        }
        None
    }

    /// Ensure a player has a personal team (helper for commands called on players).
    fn ensure_personal_team(&mut self, uuid: u128, fallback_name: &str) -> Vec<TeamEvent> {
        if !self.teams.contains_key(&uuid) || !self.known_players.contains_key(&uuid) {
            self.player_logged_in(uuid, fallback_name)
        } else {
            Vec::new()
        }
    }

    /// Create a new party team for `owner_uuid`.
    pub fn create_party(
        &mut self,
        owner_uuid: u128,
        owner_name: &str,
        name: &str,
        color: Option<u32>,
    ) -> Result<(u128, Vec<TeamEvent>), TeamError> {
        let mut events = self.ensure_personal_team(owner_uuid, owner_name);
        if self.is_in_party(owner_uuid) {
            return Err(TeamError::PlayerAlreadyInParty);
        }

        let trimmed = name.trim();
        let display_name = if trimmed.is_empty() {
            self.default_party_name(owner_uuid)
        } else {
            if trimmed.chars().count() < MIN_DISPLAY_NAME_LEN {
                return Err(TeamError::InvalidPropertyValue(format!(
                    "{PROP_DISPLAY_NAME} must be at least {MIN_DISPLAY_NAME_LEN} characters"
                )));
            }
            trimmed.to_owned()
        };

        let party_id = self.next_uuid();
        let party_color = color.unwrap_or_else(|| self.next_color());
        let mut party = Team::new(party_id, TeamType::Party, owner_uuid);
        party.properties.display_name = display_name.clone();
        party.properties.color = party_color;
        if let Some(lives) = self.config.limited_lives_opt() {
            party.properties.lives_remaining = lives;
        }
        party.ranks.insert(owner_uuid, TeamRank::Owner);
        self.teams.insert(party_id, party);

        let prev_team = self.known_players.get(&owner_uuid).map(|kp| kp.team_id);
        if let Some(kp) = self.known_players.get_mut(&owner_uuid) {
            kp.team_id = party_id;
        }

        events.push(TeamEvent::TeamCreated {
            team_id: party_id,
            team_type: TeamType::Party,
            display_name,
        });
        events.push(TeamEvent::PlayerChangedTeam {
            player_id: owner_uuid,
            prev_team,
            new_team: party_id,
        });
        self.dirty = true;
        Ok((party_id, events))
    }

    /// Create a server team (operator action).
    pub fn create_server_team(&mut self, name: &str) -> Result<(u128, Vec<TeamEvent>), TeamError> {
        let trimmed = name.trim();
        if trimmed.chars().count() < MIN_DISPLAY_NAME_LEN {
            return Err(TeamError::InvalidPropertyValue(format!(
                "{PROP_DISPLAY_NAME} must be at least {MIN_DISPLAY_NAME_LEN} characters"
            )));
        }
        let id = self.next_uuid();
        let mut team = Team::new(id, TeamType::Server, UUID_NIL);
        team.properties.display_name = trimmed.to_owned();
        team.properties.color = self.next_color();
        self.teams.insert(id, team);
        self.dirty = true;
        Ok((
            id,
            vec![TeamEvent::TeamCreated {
                team_id: id,
                team_type: TeamType::Server,
                display_name: trimmed.to_owned(),
            }],
        ))
    }

    /// Delete a server team.
    pub fn delete_server_team(&mut self, team_id: u128) -> Result<Vec<TeamEvent>, TeamError> {
        let team = self
            .get_team(team_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(team_id)))?;
        if team.team_type != TeamType::Server {
            return Err(TeamError::InvalidTeamType {
                expected: TeamType::Server,
                actual: team.team_type,
            });
        }
        let name = team.display_name().to_owned();
        if let Some(t) = self.teams.get_mut(&team_id) {
            t.valid = false;
        }
        self.teams.remove(&team_id);
        self.dirty = true;
        Ok(vec![TeamEvent::TeamDeleted {
            team_id,
            display_name: name,
        }])
    }

    fn require_party_for_actor(
        &self,
        actor: u128,
        min_rank: TeamRank,
    ) -> Result<u128, TeamError> {
        let team = self.get_team_for_player(actor).ok_or(TeamError::NotInParty)?;
        if team.team_type != TeamType::Party {
            return Err(TeamError::NotInParty);
        }
        let rank = team.rank_for_player(actor);
        if !rank.is_at_least(min_rank) {
            return Err(TeamError::InvalidRank {
                required: min_rank,
                actual: rank,
            });
        }
        Ok(team.id)
    }

    /// Invite one or more players to the actor's party.
    pub fn invite_to_party(
        &mut self,
        actor: u128,
        targets: &[u128],
    ) -> Result<Vec<TeamEvent>, TeamError> {
        let party_id = self.require_party_for_actor(actor, TeamRank::Officer)?;
        let limited = self.config.limited_lives_opt();
        let party = self.get_team_mut(party_id).ok_or(TeamError::NotInParty)?;
        if limited.is_some() && party.properties.lives_remaining == 0 {
            return Err(TeamError::NoLivesRemaining);
        }

        let mut events = Vec::new();
        let mut changed = false;
        for &target in targets {
            if party.is_member(target) {
                continue;
            }
            party.ranks.insert(target, TeamRank::Invited);
            events.push(TeamEvent::MessageSent {
                team_id: party_id,
                sender: UUID_NIL,
                text: format!("Invited player {} to party", format_uuid(target)),
            });
            changed = true;
        }
        if changed {
            self.dirty = true;
        }
        Ok(events)
    }

    /// Join a party the player has been invited to (or that is `free_to_join`).
    pub fn join_party(
        &mut self,
        player: u128,
        player_name: &str,
        party_id: u128,
    ) -> Result<Vec<TeamEvent>, TeamError> {
        let mut events = self.ensure_personal_team(player, player_name);
        if self.is_in_party(player) {
            return Err(TeamError::PlayerAlreadyInParty);
        }
        let limited = self.config.limited_lives_opt();
        let party = self
            .get_team(party_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(party_id)))?;
        if party.team_type != TeamType::Party {
            return Err(TeamError::InvalidTeamType {
                expected: TeamType::Party,
                actual: party.team_type,
            });
        }
        if limited.is_some() && party.properties.lives_remaining == 0 {
            return Err(TeamError::NoLivesRemaining);
        }
        if !party.is_invited(player) {
            return Err(TeamError::NotInvited);
        }

        let prev_team = self.known_players.get(&player).map(|kp| kp.team_id);
        if let Some(p) = self.teams.get_mut(&party_id) {
            p.ranks.insert(player, TeamRank::Member);
        }
        if let Some(kp) = self.known_players.get_mut(&player) {
            kp.team_id = party_id;
        }
        events.push(TeamEvent::PlayerJoinedParty {
            party_id,
            player_id: player,
        });
        events.push(TeamEvent::PlayerChangedTeam {
            player_id: player,
            prev_team,
            new_team: party_id,
        });
        self.dirty = true;
        Ok(events)
    }

    /// Decline a pending party invitation.
    pub fn decline_invitation(
        &mut self,
        player: u128,
        party_id: u128,
    ) -> Result<Vec<TeamEvent>, TeamError> {
        let party = self
            .get_team_mut(party_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(party_id)))?;
        if party.team_type != TeamType::Party {
            return Err(TeamError::InvalidTeamType {
                expected: TeamType::Party,
                actual: party.team_type,
            });
        }
        if party.ranks.get(&player) == Some(&TeamRank::Invited) {
            party.ranks.remove(&player);
            self.dirty = true;
            return Ok(vec![TeamEvent::MessageSent {
                team_id: party_id,
                sender: UUID_NIL,
                text: format!("Player {} declined invitation", format_uuid(player)),
            }]);
        }
        Err(TeamError::NotInvited)
    }

    /// Pick the next owner among remaining members, prioritizing Officers (deterministic UUID order).
    fn pick_successor(party: &Team, excluding: u128) -> Option<u128> {
        let mut officers: Vec<u128> = Vec::new();
        let mut members: Vec<u128> = Vec::new();
        for (&uid, &rank) in &party.ranks {
            if uid == excluding || !rank.is_member_or_better() {
                continue;
            }
            if rank == TeamRank::Officer {
                officers.push(uid);
            } else {
                members.push(uid);
            }
        }
        officers.into_iter().next().or_else(|| members.into_iter().next())
    }

    /// Move a player out of `party_id` back to their personal team; disbands the party if empty.
    fn remove_member_internal(
        &mut self,
        party_id: u128,
        player: u128,
        kicked: bool,
    ) -> Vec<TeamEvent> {
        let mut events = Vec::new();
        let (is_owner, successor, party_name) = match self.teams.get(&party_id) {
            Some(p) => (
                p.owner == player,
                Self::pick_successor(p, player),
                p.display_name().to_owned(),
            ),
            None => return events,
        };

        if is_owner {
            if let Some(new_owner) = successor {
                if let Some(p) = self.teams.get_mut(&party_id) {
                    p.ranks.remove(&player);
                    p.owner = new_owner;
                    p.ranks.insert(new_owner, TeamRank::Owner);
                }
                events.push(TeamEvent::OwnershipTransferred {
                    party_id,
                    old_owner: player,
                    new_owner,
                });
            } else {
                // Disband empty party
                if let Some(kp) = self.known_players.get_mut(&player) {
                    kp.team_id = player;
                }
                self.teams.remove(&party_id);
                events.push(TeamEvent::PlayerLeftParty {
                    party_id,
                    player_id: player,
                    kicked,
                });
                events.push(TeamEvent::PlayerChangedTeam {
                    player_id: player,
                    prev_team: Some(party_id),
                    new_team: player,
                });
                events.push(TeamEvent::TeamDeleted {
                    team_id: party_id,
                    display_name: party_name,
                });
                self.dirty = true;
                return events;
            }
        } else if let Some(p) = self.teams.get_mut(&party_id) {
            p.ranks.remove(&player);
        }

        if let Some(kp) = self.known_players.get_mut(&player) {
            kp.team_id = player;
        }
        events.push(TeamEvent::PlayerLeftParty {
            party_id,
            player_id: player,
            kicked,
        });
        events.push(TeamEvent::PlayerChangedTeam {
            player_id: player,
            prev_team: Some(party_id),
            new_team: player,
        });
        self.dirty = true;
        events
    }

    /// Leave the player's current party.
    ///
    /// Matches upstream `PartyTeam.leave(UUID)`: the owner may only leave when they are the
    /// last remaining member (which disbands the party); otherwise returns `OwnerCantLeave`.
    pub fn leave_party(&mut self, player: u128) -> Result<Vec<TeamEvent>, TeamError> {
        let party_id = self.require_party_for_actor(player, TeamRank::Member)?;
        if let Some(party) = self.get_team(party_id) {
            if party.is_owner(player) && party.members().len() > 1 {
                return Err(TeamError::OwnerCantLeave);
            }
        }
        Ok(self.remove_member_internal(party_id, player, false))
    }

    /// Promote one or more `Member` players to `Officer` (Owner only).
    /// Matches upstream `PartyTeam.promote`: rejects targets whose rank is not exactly `Member`.
    pub fn promote_members(
        &mut self,
        actor: u128,
        targets: &[u128],
    ) -> Result<Vec<TeamEvent>, TeamError> {
        let party_id = self.require_party_for_actor(actor, TeamRank::Owner)?;
        let mut events = Vec::new();
        for &target in targets {
            let current = self
                .get_team(party_id)
                .ok_or(TeamError::NotInParty)?
                .rank_for_player(target);
            if current != TeamRank::Member {
                return Err(TeamError::NotMember(self.player_name(target)));
            }
            if let Some(party) = self.teams.get_mut(&party_id) {
                party.ranks.insert(target, TeamRank::Officer);
            }
            events.push(TeamEvent::MemberPromoted {
                party_id,
                player_id: target,
            });
            self.dirty = true;
        }
        Ok(events)
    }

    /// Demote one or more `Officer` players to `Member` (Owner only).
    /// Matches upstream `PartyTeam.demote`: rejects targets whose rank is not exactly `Officer`.
    pub fn demote_members(
        &mut self,
        actor: u128,
        targets: &[u128],
    ) -> Result<Vec<TeamEvent>, TeamError> {
        let party_id = self.require_party_for_actor(actor, TeamRank::Owner)?;
        let mut events = Vec::new();
        for &target in targets {
            let current = self
                .get_team(party_id)
                .ok_or(TeamError::NotInParty)?
                .rank_for_player(target);
            if current != TeamRank::Officer {
                return Err(TeamError::NotOfficer(self.player_name(target)));
            }
            if let Some(party) = self.teams.get_mut(&party_id) {
                party.ranks.insert(target, TeamRank::Member);
            }
            events.push(TeamEvent::MemberDemoted {
                party_id,
                player_id: target,
            });
            self.dirty = true;
        }
        Ok(events)
    }

    /// Kick players from the actor's party (Officer or Owner).
    pub fn kick_from_party(
        &mut self,
        actor: u128,
        targets: &[u128],
    ) -> Result<Vec<TeamEvent>, TeamError> {
        let party_id = self.require_party_for_actor(actor, TeamRank::Officer)?;
        let actor_rank = self
            .get_team(party_id)
            .ok_or(TeamError::NotInParty)?
            .rank_for_player(actor);
        let mut events = Vec::new();
        for &target in targets {
            let Some(party) = self.get_team(party_id) else {
                break;
            };
            if !party.is_member(target) {
                continue;
            }
            if party.is_owner(target) {
                return Err(TeamError::CannotKickOwner);
            }
            let target_rank = party.rank_for_player(target);
            if actor_rank != TeamRank::Owner && target_rank.is_at_least(actor_rank) {
                return Err(TeamError::CannotKickEqualOrHigher);
            }
            events.extend(self.remove_member_internal(party_id, target, true));
        }
        Ok(events)
    }

    /// Operator force-add players to a party (removes them from any previous party first).
    pub fn force_add_to_party(
        &mut self,
        party_id: u128,
        targets: &[(u128, String)],
    ) -> Result<Vec<TeamEvent>, TeamError> {
        let party = self
            .get_team(party_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(party_id)))?;
        if party.team_type != TeamType::Party {
            return Err(TeamError::InvalidTeamType {
                expected: TeamType::Party,
                actual: party.team_type,
            });
        }
        let mut events = Vec::new();
        for (target, name) in targets {
            events.extend(self.ensure_personal_team(*target, name));
            if let Some(prev_id) = self.get_player_team_id(*target) {
                if prev_id == party_id {
                    continue;
                }
                if self
                    .get_team(prev_id)
                    .is_some_and(|t| t.team_type == TeamType::Party)
                {
                    events.extend(self.remove_member_internal(prev_id, *target, true));
                }
            }
            // Re-verify party wasn't disbanded during removal above (impossible if prev_id != party_id)
            let prev_team = self.known_players.get(target).map(|kp| kp.team_id);
            if let Some(p) = self.teams.get_mut(&party_id) {
                p.ranks.insert(*target, TeamRank::Member);
            }
            if let Some(kp) = self.known_players.get_mut(target) {
                kp.team_id = party_id;
            }
            events.push(TeamEvent::PlayerJoinedParty {
                party_id,
                player_id: *target,
            });
            events.push(TeamEvent::PlayerChangedTeam {
                player_id: *target,
                prev_team,
                new_team: party_id,
            });
            self.dirty = true;
        }
        Ok(events)
    }

    /// Operator force-remove players from a party.
    pub fn force_remove_from_party(
        &mut self,
        party_id: u128,
        targets: &[u128],
    ) -> Result<Vec<TeamEvent>, TeamError> {
        let party = self
            .get_team(party_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(party_id)))?;
        if party.team_type != TeamType::Party {
            return Err(TeamError::InvalidTeamType {
                expected: TeamType::Party,
                actual: party.team_type,
            });
        }
        let mut events = Vec::new();
        for &target in targets {
            if self
                .get_team(party_id)
                .is_some_and(|p| p.is_member(target))
            {
                events.extend(self.remove_member_internal(party_id, target, true));
            }
        }
        Ok(events)
    }

    /// Operator force-disband a party, returning all members to their personal teams.
    pub fn force_disband_party(&mut self, party_id: u128) -> Result<Vec<TeamEvent>, TeamError> {
        let party = self
            .get_team(party_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(party_id)))?;
        if party.team_type != TeamType::Party {
            return Err(TeamError::InvalidTeamType {
                expected: TeamType::Party,
                actual: party.team_type,
            });
        }
        let name = party.display_name().to_owned();
        let members = party.members();
        let mut events = Vec::new();
        for m in members {
            if let Some(kp) = self.known_players.get_mut(&m) {
                kp.team_id = m;
            }
            events.push(TeamEvent::PlayerLeftParty {
                party_id,
                player_id: m,
                kicked: true,
            });
            events.push(TeamEvent::PlayerChangedTeam {
                player_id: m,
                prev_team: Some(party_id),
                new_team: m,
            });
        }
        self.teams.remove(&party_id);
        events.push(TeamEvent::TeamDeleted {
            team_id: party_id,
            display_name: name,
        });
        self.dirty = true;
        Ok(events)
    }

    /// Transfer party ownership to another current member. Old owner becomes `Officer`
    /// (matching `PartyTeam.transferOwnership`).
    pub fn transfer_ownership(
        &mut self,
        actor: Option<u128>,
        party_id: u128,
        new_owner: u128,
    ) -> Result<Vec<TeamEvent>, TeamError> {
        let party = self
            .get_team_mut(party_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(party_id)))?;
        if party.team_type != TeamType::Party {
            return Err(TeamError::InvalidTeamType {
                expected: TeamType::Party,
                actual: party.team_type,
            });
        }
        if let Some(a) = actor {
            if !party.is_owner(a) {
                return Err(TeamError::InvalidRank {
                    required: TeamRank::Owner,
                    actual: party.rank_for_player(a),
                });
            }
        }
        if !party.is_member(new_owner) {
            return Err(TeamError::CannotTransferToNonMember);
        }
        if party.is_owner(new_owner) {
            return Err(TeamError::AlreadyOwner);
        }
        let old_owner = party.owner;
        if old_owner != UUID_NIL {
            party.ranks.insert(old_owner, TeamRank::Officer);
        }
        party.owner = new_owner;
        party.ranks.insert(new_owner, TeamRank::Owner);
        self.dirty = true;
        Ok(vec![TeamEvent::OwnershipTransferred {
            party_id,
            old_owner,
            new_owner,
        }])
    }

    /// Set a team property, enforcing editability unless `is_admin` is true.
    pub fn set_property(
        &mut self,
        team_id: u128,
        key: &str,
        value: &str,
        is_admin: bool,
    ) -> Result<(String, Vec<TeamEvent>), TeamError> {
        let team = self
            .get_team_mut(team_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(team_id)))?;
        let formatted = team.properties.set_from_str(key, value, is_admin)?;
        if key == PROP_MAX_MSG_HISTORY_SIZE {
            team.trim_message_history();
        }
        self.dirty = true;
        Ok((
            formatted.clone(),
            vec![TeamEvent::PropertyChanged {
                team_id,
                key: key.to_owned(),
                value: formatted,
            }],
        ))
    }

    /// Add an ally to the actor's party (Officer or Owner).
    pub fn add_ally(&mut self, actor: u128, target: u128) -> Result<Vec<TeamEvent>, TeamError> {
        let party_id = self.require_party_for_actor(actor, TeamRank::Officer)?;
        let party = self.get_team_mut(party_id).ok_or(TeamError::NotInParty)?;
        if party.rank_for_player(target).is_ally_or_better() {
            return Ok(Vec::new());
        }
        party.ranks.insert(target, TeamRank::Ally);
        self.dirty = true;
        Ok(vec![TeamEvent::AllyChanged {
            team_id: party_id,
            target_id: target,
            added: true,
        }])
    }

    /// Remove an ally from the actor's party (Officer or Owner).
    pub fn remove_ally(&mut self, actor: u128, target: u128) -> Result<Vec<TeamEvent>, TeamError> {
        let party_id = self.require_party_for_actor(actor, TeamRank::Officer)?;
        let party = self.get_team_mut(party_id).ok_or(TeamError::NotInParty)?;
        if party.ranks.get(&target) == Some(&TeamRank::Ally) {
            party.ranks.remove(&target);
            self.dirty = true;
            return Ok(vec![TeamEvent::AllyChanged {
                team_id: party_id,
                target_id: target,
                added: false,
            }]);
        }
        Ok(Vec::new())
    }

    /// Send a team chat message and record it in history (capped at `max_msg_history_size`).
    pub fn send_message(
        &mut self,
        sender: u128,
        team_id: u128,
        text: &str,
        now_ms: u64,
    ) -> Result<Vec<TeamEvent>, TeamError> {
        if text.is_empty() {
            return Err(TeamError::EmptyMessage);
        }
        let team = self
            .get_team_mut(team_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(team_id)))?;
        team.add_message(TeamMessage {
            sender,
            date_ms: now_ms,
            text: text.to_owned(),
        });
        self.dirty = true;
        Ok(vec![TeamEvent::MessageSent {
            team_id,
            sender,
            text: text.to_owned(),
        }])
    }

    pub fn is_chat_redirected(&self, player: u128) -> bool {
        self.chat_redirected.contains(&player)
    }

    pub fn set_chat_redirected(&mut self, player: u128, on: bool) -> bool {
        let changed = if on {
            self.chat_redirected.insert(player)
        } else {
            self.chat_redirected.remove(&player)
        };
        if changed {
            self.dirty = true;
        }
        on
    }

    pub fn toggle_chat_redirected(&mut self, player: u128) -> bool {
        let next = !self.is_chat_redirected(player);
        self.set_chat_redirected(player, next)
    }

    /// Team stage helpers matching `TeamStagesHelper.java`.
    pub fn add_team_stage(&mut self, team_id: u128, stage: &str) -> Result<bool, TeamError> {
        let team = self
            .get_team_mut(team_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(team_id)))?;
        let added = team.properties.team_stages.insert(stage.to_owned());
        if added {
            self.dirty = true;
        }
        Ok(added)
    }

    pub fn remove_team_stage(&mut self, team_id: u128, stage: &str) -> Result<bool, TeamError> {
        let team = self
            .get_team_mut(team_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(team_id)))?;
        let removed = team.properties.team_stages.remove(stage);
        if removed {
            self.dirty = true;
        }
        Ok(removed)
    }

    pub fn has_team_stage(&self, team_id: u128, stage: &str) -> bool {
        self.get_team(team_id)
            .is_some_and(|t| t.properties.team_stages.contains(stage))
    }

    pub fn team_stages(&self, team_id: u128) -> Result<Vec<String>, TeamError> {
        let team = self
            .get_team(team_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(team_id)))?;
        Ok(team.properties.team_stages.iter().cloned().collect())
    }

    /// Exact `FTBTeams.java` limited lives handling when a player dies.
    pub fn on_player_death(&mut self, player: u128) -> Vec<TeamEvent> {
        let Some(max_lives) = self.config.limited_lives_opt() else {
            return Vec::new();
        };
        let Some(team) = self.get_team_for_player(player) else {
            return Vec::new();
        };
        if team.team_type != TeamType::Party {
            return Vec::new();
        }
        let party_id = team.id;
        let current = team.properties.lives_remaining;
        if current > 0 {
            let remaining = current - 1;
            if let Some(p) = self.teams.get_mut(&party_id) {
                p.properties.lives_remaining = remaining;
            }
            self.dirty = true;
            vec![TeamEvent::LifeLost {
                party_id,
                remaining,
                max_lives,
            }]
        } else {
            let member_count = team.members().len();
            let disbanded = member_count <= 1;
            let mut events = self.remove_member_internal(party_id, player, true);
            events.push(TeamEvent::KickedNoLives {
                party_id,
                player_id: player,
                disbanded,
            });
            events
        }
    }

    /// Render human-readable info lines for `/ftbteams info`.
    pub fn info_lines(&self, team_id: u128) -> Result<Vec<String>, TeamError> {
        let team = self
            .get_team(team_id)
            .ok_or_else(|| TeamError::NotFound(format_uuid(team_id)))?;
        let mut lines = Vec::new();
        lines.push(format!(
            "== {} ({}) ==",
            team.display_name(),
            team.team_type.as_str()
        ));
        lines.push(format!("Long ID: {}", format_uuid(team.id)));
        lines.push(format!("Short ID: {}", team.short_name()));
        if !team.description().is_empty() {
            lines.push(format!("Description: {}", team.description()));
        }
        lines.push(format!("Color: {}", format_color(team.color())));
        lines.push(format!("Free to join: {}", team.is_free_to_join()));
        if team.team_type == TeamType::Party {
            lines.push(format!("Owner: {}", self.player_name(team.owner)));
            if let Some(max) = self.config.limited_lives_opt() {
                lines.push(format!(
                    "Lives: {}/{}",
                    team.properties.lives_remaining, max
                ));
            }
        }
        let members = team.members();
        if !members.is_empty() {
            let names: Vec<String> = members.iter().map(|&u| self.player_name(u)).collect();
            lines.push(format!("Members ({}): {}", members.len(), names.join(", ")));
        }
        let allies = team.allies();
        if !allies.is_empty() {
            let names: Vec<String> = allies.iter().map(|&u| self.player_name(u)).collect();
            lines.push(format!("Allies ({}): {}", allies.len(), names.join(", ")));
        }
        if !team.properties.team_stages.is_empty() {
            let stages: Vec<&str> = team
                .properties
                .team_stages
                .iter()
                .map(String::as_str)
                .collect();
            lines.push(format!("Stages: {}", stages.join(", ")));
        }
        Ok(lines)
    }

    // =========================================================================
    // Zero-dependency deterministic JSON persistence
    // =========================================================================

    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(512);
        out.push_str("{\n");
        out.push_str("  \"version\": 1,\n");
        out.push_str("  \"server_id\": ");
        push_json_str(&mut out, &format_uuid(self.server_id));
        out.push_str(",\n");
        out.push_str(&format!("  \"next_seed\": {},\n", self.next_seed));
        out.push_str(&format!(
            "  \"config\": {{\"limited_lives\": {}}},\n",
            self.config.limited_lives
        ));

        // chat_redirected
        out.push_str("  \"chat_redirected\": [");
        for (i, uid) in self.chat_redirected.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            push_json_str(&mut out, &format_uuid(*uid));
        }
        out.push_str("],\n");

        // extra_data
        out.push_str("  \"extra_data\": ");
        push_json_str_map(&mut out, &self.extra_data);
        out.push_str(",\n");

        // known_players
        out.push_str("  \"known_players\": {");
        for (i, (uid, kp)) in self.known_players.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("\n    ");
            push_json_str(&mut out, &format_uuid(*uid));
            out.push_str(": {\"name\": ");
            push_json_str(&mut out, &kp.player_name);
            out.push_str(", \"team_id\": ");
            push_json_str(&mut out, &format_uuid(kp.team_id));
            out.push('}');
        }
        if !self.known_players.is_empty() {
            out.push_str("\n  ");
        }
        out.push_str("},\n");

        // teams
        out.push_str("  \"teams\": [");
        for (i, team) in self.teams.values().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("\n    {\n");
            out.push_str("      \"id\": ");
            push_json_str(&mut out, &format_uuid(team.id));
            out.push_str(",\n      \"type\": ");
            push_json_str(&mut out, team.team_type.as_str());
            out.push_str(",\n      \"owner\": ");
            push_json_str(&mut out, &format_uuid(team.owner));
            out.push_str(",\n      \"properties\": {\n");
            out.push_str("        \"display_name\": ");
            push_json_str(&mut out, &team.properties.display_name);
            out.push_str(",\n        \"description\": ");
            push_json_str(&mut out, &team.properties.description);
            out.push_str(",\n        \"color\": ");
            push_json_str(&mut out, &format_color(team.properties.color));
            out.push_str(&format!(
                ",\n        \"free_to_join\": {},\n        \"max_msg_history_size\": {},\n        \"lives_remaining\": {},\n        \"team_stages\": [",
                team.properties.free_to_join,
                team.properties.max_msg_history_size,
                team.properties.lives_remaining
            ));
            for (si, st) in team.properties.team_stages.iter().enumerate() {
                if si > 0 {
                    out.push_str(", ");
                }
                push_json_str(&mut out, st);
            }
            out.push_str("],\n        \"extra_properties\": ");
            push_json_str_map(&mut out, &team.properties.extra_properties);
            out.push_str("\n      },\n      \"ranks\": {");
            for (ri, (uid, rank)) in team.ranks.iter().enumerate() {
                if ri > 0 {
                    out.push_str(", ");
                }
                push_json_str(&mut out, &format_uuid(*uid));
                out.push_str(": ");
                push_json_str(&mut out, rank.as_str());
            }
            out.push_str("},\n      \"message_history\": [");
            for (mi, msg) in team.message_history.iter().enumerate() {
                if mi > 0 {
                    out.push_str(", ");
                }
                out.push_str("{\"sender\": ");
                push_json_str(&mut out, &format_uuid(msg.sender));
                out.push_str(&format!(", \"date_ms\": {}, \"text\": ", msg.date_ms));
                push_json_str(&mut out, &msg.text);
                out.push('}');
            }
            out.push_str("],\n      \"extra_data\": ");
            push_json_str_map(&mut out, &team.extra_data);
            out.push_str("\n    }");
        }
        if !self.teams.is_empty() {
            out.push_str("\n  ");
        }
        out.push_str("]\n}\n");
        out
    }

    pub fn from_json(input: &str) -> Result<Self, String> {
        let val = JsonParser::new(input).parse()?;
        let root = val.as_obj().ok_or("root must be JSON object")?;
        let mut mgr = Self::new();

        if let Some(seed) = root.get("next_seed").and_then(JsonVal::as_u64) {
            mgr.next_seed = seed;
        }
        if let Some(sid) = root
            .get("server_id")
            .and_then(JsonVal::as_str)
            .and_then(parse_uuid)
            .filter(|&u| u != UUID_NIL)
        {
            mgr.server_id = sid;
        }
        if let Some(cfg) = root.get("config").and_then(JsonVal::as_obj) {
            if let Some(ll) = cfg.get("limited_lives").and_then(JsonVal::as_u64) {
                mgr.config.limited_lives = ll as u32;
            }
        }
        if let Some(arr) = root.get("chat_redirected").and_then(JsonVal::as_arr) {
            for v in arr {
                if let Some(uid) = v.as_str().and_then(parse_uuid) {
                    mgr.chat_redirected.insert(uid);
                }
            }
        }
        if let Some(obj) = root.get("extra_data").and_then(JsonVal::as_obj) {
            for (k, v) in obj {
                if let Some(s) = v.as_str() {
                    mgr.extra_data.insert(k.clone(), s.to_owned());
                }
            }
        }
        if let Some(arr) = root.get("teams").and_then(JsonVal::as_arr) {
            for tv in arr {
                let obj = tv.as_obj().ok_or("team entry must be object")?;
                let id = obj
                    .get("id")
                    .and_then(JsonVal::as_str)
                    .and_then(parse_uuid)
                    .ok_or("team missing valid id")?;
                let team_type = obj
                    .get("type")
                    .and_then(JsonVal::as_str)
                    .and_then(TeamType::from_str_opt)
                    .ok_or("team missing valid type")?;
                let owner = obj
                    .get("owner")
                    .and_then(JsonVal::as_str)
                    .and_then(parse_uuid)
                    .unwrap_or(UUID_NIL);
                let mut team = Team::new(id, team_type, owner);
                if let Some(pobj) = obj.get("properties").and_then(JsonVal::as_obj) {
                    if let Some(s) = pobj.get("display_name").and_then(JsonVal::as_str) {
                        team.properties.display_name = s.to_owned();
                    }
                    if let Some(s) = pobj.get("description").and_then(JsonVal::as_str) {
                        team.properties.description = s.to_owned();
                    }
                    if let Some(c) = pobj.get("color").and_then(JsonVal::as_str).and_then(parse_color)
                    {
                        team.properties.color = c;
                    }
                    if let Some(b) = pobj.get("free_to_join").and_then(JsonVal::as_bool) {
                        team.properties.free_to_join = b;
                    }
                    if let Some(n) = pobj.get("max_msg_history_size").and_then(JsonVal::as_u64) {
                        team.properties.max_msg_history_size = n as usize;
                    }
                    if let Some(n) = pobj.get("lives_remaining").and_then(JsonVal::as_u64) {
                        team.properties.lives_remaining = n as u32;
                    }
                    if let Some(sarr) = pobj.get("team_stages").and_then(JsonVal::as_arr) {
                        for sv in sarr {
                            if let Some(s) = sv.as_str() {
                                team.properties.team_stages.insert(s.to_owned());
                            }
                        }
                    }
                    if let Some(eobj) = pobj.get("extra_properties").and_then(JsonVal::as_obj) {
                        for (k, v) in eobj {
                            if let Some(s) = v.as_str() {
                                team.properties.extra_properties.insert(k.clone(), s.to_owned());
                            }
                        }
                    }
                }
                if let Some(robj) = obj.get("ranks").and_then(JsonVal::as_obj) {
                    for (k, v) in robj {
                        if let (Some(uid), Some(rank)) =
                            (parse_uuid(k), v.as_str().and_then(TeamRank::from_str_opt))
                        {
                            team.ranks.insert(uid, rank);
                        }
                    }
                }
                if let Some(marr) = obj.get("message_history").and_then(JsonVal::as_arr) {
                    for mv in marr {
                        if let Some(mo) = mv.as_obj() {
                            let sender = mo
                                .get("sender")
                                .and_then(JsonVal::as_str)
                                .and_then(parse_uuid)
                                .unwrap_or(UUID_NIL);
                            let date_ms = mo.get("date_ms").and_then(JsonVal::as_u64).unwrap_or(0);
                            let text = mo
                                .get("text")
                                .and_then(JsonVal::as_str)
                                .unwrap_or("")
                                .to_owned();
                            team.message_history.push(TeamMessage {
                                sender,
                                date_ms,
                                text,
                            });
                        }
                    }
                    team.trim_message_history();
                }
                if let Some(eobj) = obj.get("extra_data").and_then(JsonVal::as_obj) {
                    for (k, v) in eobj {
                        if let Some(s) = v.as_str() {
                            team.extra_data.insert(k.clone(), s.to_owned());
                        }
                    }
                }
                mgr.teams.insert(id, team);
            }
        }
        if let Some(kpobj) = root.get("known_players").and_then(JsonVal::as_obj) {
            for (k, v) in kpobj {
                if let (Some(uid), Some(ko)) = (parse_uuid(k), v.as_obj()) {
                    let player_name = ko
                        .get("name")
                        .and_then(JsonVal::as_str)
                        .unwrap_or("")
                        .to_owned();
                    let team_id = ko
                        .get("team_id")
                        .and_then(JsonVal::as_str)
                        .and_then(parse_uuid)
                        .unwrap_or(uid);
                    mgr.known_players.insert(
                        uid,
                        KnownPlayer {
                            player_name,
                            team_id,
                            online: false,
                        },
                    );
                }
            }
        }
        mgr.dirty = false;
        Ok(mgr)
    }
}

// --- Minimal strict RFC-8259 JSON encoder/decoder (zero dependencies) ---

fn push_json_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn push_json_str_map(out: &mut String, map: &BTreeMap<String, String>) {
    out.push('{');
    for (i, (k, v)) in map.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        push_json_str(out, k);
        out.push_str(": ");
        push_json_str(out, v);
    }
    out.push('}');
}

enum JsonVal {
    Null,
    Bool(bool),
    Num(u64),
    Str(String),
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

impl JsonVal {
    fn as_obj(&self) -> Option<&BTreeMap<String, JsonVal>> {
        match self {
            Self::Obj(m) => Some(m),
            _ => None,
        }
    }
    fn as_arr(&self) -> Option<&[JsonVal]> {
        match self {
            Self::Arr(v) => Some(v),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }
    fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }
    fn as_u64(&self) -> Option<u64> {
        match self {
            Self::Num(n) => Some(*n),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\n' | b'\r' | b'\t' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse(mut self) -> Result<JsonVal, String> {
        let v = self.parse_value()?;
        self.skip_ws();
        if self.pos != self.bytes.len() {
            return Err(format!("trailing bytes at offset {}", self.pos));
        }
        Ok(v)
    }

    fn parse_value(&mut self) -> Result<JsonVal, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_obj(),
            Some(b'[') => self.parse_arr(),
            Some(b'"') => self.parse_str().map(JsonVal::Str),
            Some(b't') => self.expect_lit(b"true", JsonVal::Bool(true)),
            Some(b'f') => self.expect_lit(b"false", JsonVal::Bool(false)),
            Some(b'n') => self.expect_lit(b"null", JsonVal::Null),
            Some(b'0'..=b'9') => self.parse_u64().map(JsonVal::Num),
            Some(c) => Err(format!("unexpected byte '{}' at {}", c as char, self.pos)),
            None => Err("unexpected EOF".to_owned()),
        }
    }

    fn expect_lit(&mut self, lit: &[u8], val: JsonVal) -> Result<JsonVal, String> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err(format!("invalid literal at {}", self.pos))
        }
    }

    fn parse_u64(&mut self) -> Result<u64, String> {
        let start = self.pos;
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|e| e.to_string())?;
        s.parse::<u64>().map_err(|e| e.to_string())
    }

    fn parse_str(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err(format!("expected '\"' at {}", self.pos));
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    if self.pos >= self.bytes.len() {
                        return Err("unterminated escape".to_owned());
                    }
                    let esc = self.bytes[self.pos];
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'u' => {
                            if self.pos + 4 > self.bytes.len() {
                                return Err("short \\u escape".to_owned());
                            }
                            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                                .map_err(|e| e.to_string())?;
                            self.pos += 4;
                            let code = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
                            if let Some(ch) = char::from_u32(code) {
                                out.push(ch);
                            }
                        }
                        other => return Err(format!("unknown escape \\{}", other as char)),
                    }
                }
                _ => {
                    // The run up to the next quote or escape, both ASCII, at once: checking the
                    // whole rest for each character makes a large save quadratic.
                    let rest = &self.bytes[self.pos - 1..];
                    let len = rest
                        .iter()
                        .position(|b| matches!(b, b'"' | b'\\'))
                        .unwrap_or(rest.len());
                    out.push_str(std::str::from_utf8(&rest[..len]).map_err(|e| e.to_string())?);
                    self.pos += len - 1;
                }
            }
        }
        Err("unterminated string".to_owned())
    }

    fn parse_arr(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonVal::Arr(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonVal::Arr(items));
                }
                _ => return Err(format!("expected ',' or ']' at {}", self.pos)),
            }
        }
    }

    fn parse_obj(&mut self) -> Result<JsonVal, String> {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonVal::Obj(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_str()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("expected ':' at {}", self.pos));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonVal::Obj(map));
                }
                _ => return Err(format!("expected ',' or '}}' at {}", self.pos)),
            }
        }
    }
}
