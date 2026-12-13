//! Player permissions in a colony (`Permissions`, `Rank`, `Action`, `ColonyPlayer`).
//!
//! Players are keyed by their UUID string. The platform resolves game profiles: loading takes a
//! lookup from UUID to the current player name, and adding a player by name takes the UUID it
//! resolved.

use std::collections::BTreeMap;

use minecolonies_data::rand::Rand;
use serde_json::{Map, Value, json};

pub const OWNER_RANK_ID: i32 = 0;
pub const OFFICER_RANK_ID: i32 = 1;
pub const FRIEND_RANK_ID: i32 = 2;
pub const NEUTRAL_RANK_ID: i32 = 3;
pub const HOSTILE_RANK_ID: i32 = 4;
/// `permissionsVersion`.
pub const PERMISSIONS_VERSION: i32 = 5;
/// The owner name of an abandoned colony.
pub const ABANDONED: &str = "[abandoned]";
/// `fullyAbandonedPermissionsFlag`: the code that filled it is commented out in Java, so a fully
/// abandoned colony grants nothing extra.
const FULLY_ABANDONED_FLAGS: u64 = 0;

/// Something a player may do in a colony, with its flag bit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Action {
    AccessHuts,
    PlaceHuts,
    BreakHuts,
    EditPermissions,
    ManageHuts,
    ReceiveMessages,
    UseScanTool,
    PlaceBlocks,
    BreakBlocks,
    TossItem,
    PickupItem,
    FillBucket,
    OpenContainer,
    RightclickBlock,
    RightclickEntity,
    ThrowPotion,
    ShootArrow,
    AttackCitizen,
    AttackEntity,
    TeleportToColony,
    Explode,
    RallyGuards,
    HurtCitizen,
    HurtVisitor,
    MapBorder,
    MapDeaths,
    AccessToggleables,
}

impl Action {
    /// Java's declaration order (the order flags are saved in).
    pub const ALL: [Action; 27] = [
        Self::AccessHuts,
        Self::PlaceHuts,
        Self::BreakHuts,
        Self::EditPermissions,
        Self::ManageHuts,
        Self::ReceiveMessages,
        Self::UseScanTool,
        Self::PlaceBlocks,
        Self::BreakBlocks,
        Self::TossItem,
        Self::PickupItem,
        Self::FillBucket,
        Self::OpenContainer,
        Self::RightclickBlock,
        Self::RightclickEntity,
        Self::ThrowPotion,
        Self::ShootArrow,
        Self::AttackCitizen,
        Self::AttackEntity,
        Self::TeleportToColony,
        Self::Explode,
        Self::RallyGuards,
        Self::HurtCitizen,
        Self::HurtVisitor,
        Self::MapBorder,
        Self::MapDeaths,
        Self::AccessToggleables,
    ];

    pub fn bit(self) -> u32 {
        use Action::*;
        match self {
            AccessHuts => 0,
            PlaceHuts => 2,
            BreakHuts => 3,
            EditPermissions => 4,
            ManageHuts => 5,
            ReceiveMessages => 6,
            UseScanTool => 7,
            PlaceBlocks => 8,
            BreakBlocks => 9,
            TossItem => 10,
            PickupItem => 11,
            FillBucket => 12,
            OpenContainer => 13,
            RightclickBlock => 14,
            RightclickEntity => 15,
            ThrowPotion => 16,
            ShootArrow => 17,
            AttackCitizen => 18,
            AttackEntity => 19,
            TeleportToColony => 21,
            Explode => 22,
            RallyGuards => 25,
            HurtCitizen => 26,
            HurtVisitor => 27,
            MapBorder => 28,
            MapDeaths => 29,
            AccessToggleables => 30,
        }
    }

    pub fn flag(self) -> u64 {
        1u64 << self.bit()
    }

    /// The Java constant name, as saved.
    pub fn name(self) -> &'static str {
        use Action::*;
        match self {
            AccessHuts => "ACCESS_HUTS",
            PlaceHuts => "PLACE_HUTS",
            BreakHuts => "BREAK_HUTS",
            EditPermissions => "EDIT_PERMISSIONS",
            ManageHuts => "MANAGE_HUTS",
            ReceiveMessages => "RECEIVE_MESSAGES",
            UseScanTool => "USE_SCAN_TOOL",
            PlaceBlocks => "PLACE_BLOCKS",
            BreakBlocks => "BREAK_BLOCKS",
            TossItem => "TOSS_ITEM",
            PickupItem => "PICKUP_ITEM",
            FillBucket => "FILL_BUCKET",
            OpenContainer => "OPEN_CONTAINER",
            RightclickBlock => "RIGHTCLICK_BLOCK",
            RightclickEntity => "RIGHTCLICK_ENTITY",
            ThrowPotion => "THROW_POTION",
            ShootArrow => "SHOOT_ARROW",
            AttackCitizen => "ATTACK_CITIZEN",
            AttackEntity => "ATTACK_ENTITY",
            TeleportToColony => "TELEPORT_TO_COLONY",
            Explode => "EXPLODE",
            RallyGuards => "RALLY_GUARDS",
            HurtCitizen => "HURT_CITIZEN",
            HurtVisitor => "HURT_VISITOR",
            MapBorder => "MAP_BORDER",
            MapDeaths => "MAP_DEATHS",
            AccessToggleables => "ACCESS_TOGGLEABLES",
        }
    }

    pub fn from_name(n: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.name() == n)
    }
}

/// What every non-hostile rank of the old fixed ranks starting at `FRIEND` may do.
const FRIEND_ACTIONS: &[Action] = &[
    Action::AccessHuts,
    Action::UseScanTool,
    Action::TossItem,
    Action::PickupItem,
    Action::RightclickBlock,
    Action::RightclickEntity,
    Action::ThrowPotion,
    Action::ShootArrow,
    Action::AttackCitizen,
    Action::AttackEntity,
    Action::TeleportToColony,
    Action::AccessToggleables,
    Action::MapBorder,
];

const OFFICER_ACTIONS: &[Action] = &[
    Action::PlaceHuts,
    Action::BreakHuts,
    Action::ManageHuts,
    Action::ReceiveMessages,
    Action::PlaceBlocks,
    Action::BreakBlocks,
    Action::FillBucket,
    Action::OpenContainer,
    Action::RallyGuards,
    Action::MapBorder,
    Action::MapDeaths,
];

/// `OP_RANK`: what a creative operator may do when the permission check is bypassed.
const OP_ACTIONS: &[Action] = &[
    Action::AccessHuts,
    Action::UseScanTool,
    Action::TossItem,
    Action::PickupItem,
    Action::RightclickBlock,
    Action::RightclickEntity,
    Action::ThrowPotion,
    Action::ShootArrow,
    Action::AttackCitizen,
    Action::AttackEntity,
    Action::TeleportToColony,
    Action::AccessToggleables,
    Action::PlaceHuts,
    Action::BreakHuts,
    Action::ManageHuts,
    Action::PlaceBlocks,
    Action::BreakBlocks,
    Action::FillBucket,
    Action::OpenContainer,
    Action::RallyGuards,
    Action::MapBorder,
];

fn flags_of(actions: &[Action]) -> u64 {
    actions.iter().fold(0, |f, a| f | a.flag())
}

/// A rank and what it may do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rank {
    pub id: i32,
    pub name: String,
    pub permissions: u64,
    /// One of the five ranks every colony starts with; those can't be removed.
    pub initial: bool,
    pub colony_manager: bool,
    pub hostile: bool,
}

impl Rank {
    pub fn new(id: i32, name: &str, initial: bool) -> Self {
        Self {
            id,
            name: name.to_owned(),
            permissions: 0,
            initial,
            colony_manager: false,
            hostile: false,
        }
    }

    pub fn has(&self, a: Action) -> bool {
        self.permissions & a.flag() != 0
    }

    /// `addPermission`: whether it changed.
    pub fn add(&mut self, a: Action) -> bool {
        let had = self.has(a);
        self.permissions |= a.flag();
        !had
    }

    /// `removePermission`: whether it changed.
    pub fn remove(&mut self, a: Action) -> bool {
        let had = self.has(a);
        self.permissions &= !a.flag();
        had
    }
}

/// A player known to the colony.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColonyPlayer {
    pub id: String,
    pub name: String,
    pub rank: i32,
}

/// Things the platform reacts to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PermissionEvent {
    /// `ColonyPlayerRankChangedModEvent`.
    RankChanged {
        player: String,
        rank: i32,
        old_rank: i32,
    },
}

/// The colony's ranks and players.
#[derive(Debug, Clone, PartialEq)]
pub struct Permissions {
    /// In insertion order (`LinkedHashMap`).
    pub ranks: Vec<Rank>,
    /// Java keeps a `HashMap`; ordered by UUID here.
    pub players: BTreeMap<String, ColonyPlayer>,
    pub owner_name: String,
    pub owner_uuid: Option<String>,
    pub fully_abandoned: bool,
    pub dirty: bool,
    pub events: Vec<PermissionEvent>,
}

impl Default for Permissions {
    fn default() -> Self {
        Self::new()
    }
}

/// A random version 4 UUID (`UUID.randomUUID`).
pub fn random_uuid(rand: &mut dyn Rand) -> String {
    let mut b = [0u8; 16];
    for pair in b.chunks_mut(2) {
        let v = rand.next_int(1 << 16);
        pair[0] = (v >> 8) as u8;
        pair[1] = v as u8;
    }
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

impl Permissions {
    pub fn new() -> Self {
        Self {
            ranks: Self::initial_ranks(),
            players: BTreeMap::new(),
            owner_name: String::new(),
            owner_uuid: None,
            fully_abandoned: false,
            dirty: false,
            events: Vec::new(),
        }
    }

    /// `loadRanks`: the five starting ranks (Java's switch falls through from owner to neutral).
    fn initial_ranks() -> Vec<Rank> {
        let names = ["Owner", "Officer", "Friend", "Neutral", "Hostile"];
        names
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let id = i as i32;
                let mut r = Rank::new(id, n, true);
                if id == OWNER_RANK_ID {
                    r.permissions |= flags_of(&[
                        Action::EditPermissions,
                        Action::MapBorder,
                        Action::MapDeaths,
                    ]);
                }
                if id <= OFFICER_RANK_ID {
                    r.permissions |= flags_of(OFFICER_ACTIONS);
                    r.colony_manager = true;
                }
                if id <= FRIEND_RANK_ID {
                    r.permissions |= flags_of(FRIEND_ACTIONS);
                }
                if id <= NEUTRAL_RANK_ID {
                    r.permissions |= flags_of(&[Action::AccessToggleables, Action::MapBorder]);
                }
                if id == HOSTILE_RANK_ID {
                    r.permissions |=
                        flags_of(&[Action::HurtCitizen, Action::HurtVisitor, Action::MapBorder]);
                    r.hostile = true;
                }
                r
            })
            .collect()
    }

    pub fn rank(&self, id: i32) -> Option<&Rank> {
        self.ranks.iter().find(|r| r.id == id)
    }

    pub fn rank_mut(&mut self, id: i32) -> Option<&mut Rank> {
        self.ranks.iter_mut().find(|r| r.id == id)
    }

    /// `setPermission`: whether it changed.
    pub fn set_permission(&mut self, rank: i32, action: Action, enable: bool) -> bool {
        let Some(r) = self.rank_mut(rank) else {
            return false;
        };
        let changed = if enable {
            r.add(action)
        } else {
            r.remove(action)
        };
        if changed {
            self.dirty = true;
        }
        changed
    }

    /// `canAlterPermission`: only the owner may change the owner rank, one needs
    /// `EDIT_PERMISSIONS`, and nobody may take hut access or permission editing from their own rank.
    pub fn can_alter_permission(&self, actor: i32, rank: i32, action: Action) -> bool {
        if rank == OWNER_RANK_ID && actor != OWNER_RANK_ID {
            return false;
        }
        self.has_permission(actor, Action::EditPermissions)
            && (actor != rank
                || action != Action::EditPermissions
                    && action != Action::ManageHuts
                    && action != Action::AccessHuts)
    }

    /// `alterPermission`.
    pub fn alter_permission(
        &mut self,
        actor: i32,
        rank: i32,
        action: Action,
        enable: bool,
    ) -> bool {
        self.can_alter_permission(actor, rank, action) && self.set_permission(rank, action, enable)
    }

    // `FULLY_ABANDONED_FLAGS` is zero, as in Java; the check stays for faithfulness.
    #[allow(clippy::bad_bit_mask)]
    /// `hasPermission(Rank, Action)`. The neutral rank can never edit permissions or teleport.
    pub fn has_permission(&self, rank: i32, action: Action) -> bool {
        if rank == NEUTRAL_RANK_ID
            && (action == Action::EditPermissions || action == Action::TeleportToColony)
        {
            return false;
        }
        self.rank(rank).is_some_and(|r| r.has(action))
            || (self.fully_abandoned && FULLY_ABANDONED_FLAGS & action.flag() != 0)
    }

    /// `hasPermission(Player, Action)`. `op_bypass`: the player is in creative mode with the
    /// configured operator level, so the operator rank's permissions apply too.
    pub fn player_has_permission(&self, player: &str, action: Action, op_bypass: bool) -> bool {
        if self.has_permission(self.rank_of(player), action) {
            return true;
        }
        op_bypass && flags_of(OP_ACTIONS) & action.flag() != 0
    }

    /// `getRank(UUID)`: neutral for strangers.
    pub fn rank_of(&self, player: &str) -> i32 {
        self.players.get(player).map_or(NEUTRAL_RANK_ID, |p| p.rank)
    }

    pub fn players_by_rank(&self, rank: i32) -> Vec<&ColonyPlayer> {
        self.players.values().filter(|p| p.rank == rank).collect()
    }

    /// `getFilteredPlayers`.
    pub fn players_where(&self, pred: impl Fn(&Rank) -> bool) -> Vec<&ColonyPlayer> {
        self.players
            .values()
            .filter(|p| self.rank(p.rank).is_some_and(&pred))
            .collect()
    }

    pub fn is_member(&self, player: &str) -> bool {
        self.players.contains_key(player)
    }

    /// `setPlayerRank`. `profile_name` is the player's name from the profile cache, used to add
    /// a player the colony doesn't know yet.
    pub fn set_player_rank(&mut self, id: &str, rank: i32, profile_name: Option<&str>) -> bool {
        let manager = self.rank(rank).is_some_and(|r| r.colony_manager);
        if let Some(p) = self.players.get_mut(id) {
            let old_rank = p.rank;
            p.rank = rank;
            if manager {
                self.fully_abandoned = false;
            } else {
                self.check_fully_abandoned();
            }
            self.dirty = true;
            self.events.push(PermissionEvent::RankChanged {
                player: id.to_owned(),
                rank,
                old_rank,
            });
            true
        } else {
            profile_name.is_some_and(|n| self.add_player(id, n, rank))
        }
    }

    /// `addPlayer(GameProfile, Rank)`: adds or replaces.
    pub fn add_player(&mut self, id: &str, name: &str, rank: i32) -> bool {
        self.players.insert(
            id.to_owned(),
            ColonyPlayer {
                id: id.to_owned(),
                name: name.to_owned(),
                rank,
            },
        );
        if rank == OWNER_RANK_ID || rank == OFFICER_RANK_ID {
            self.fully_abandoned = false;
        }
        self.dirty = true;
        true
    }

    /// `addPlayer(String, Rank, Level)` once the platform resolved the name to a profile
    /// (`None` when it didn't): the owner can't be added again. Subscribing an online player to
    /// the colony's updates stays with the platform.
    pub fn add_player_by_name(&mut self, profile: Option<(&str, &str)>, rank: i32) -> bool {
        let Some((id, name)) = profile else {
            return false;
        };
        if self.owner_uuid.as_deref() == Some(id) {
            return false;
        }
        self.add_player(id, name, rank)
    }

    /// `removePlayer`: never the owner.
    pub fn remove_player(&mut self, id: &str) -> bool {
        if self
            .players
            .get(id)
            .is_some_and(|p| p.rank != OWNER_RANK_ID)
        {
            self.players.remove(id);
            self.check_fully_abandoned();
            self.dirty = true;
            return true;
        }
        false
    }

    /// `getOwnerEntry`: the first player with the owner rank.
    pub fn owner_entry(&self) -> Option<&ColonyPlayer> {
        self.players.values().find(|p| p.rank == OWNER_RANK_ID)
    }

    /// `setOwner`.
    pub fn set_owner(&mut self, id: &str, name: &str) -> bool {
        if let Some(o) = self.owner_uuid.clone() {
            self.players.remove(&o);
        }
        self.owner_name = name.to_owned();
        self.owner_uuid = Some(id.to_owned());
        self.players.insert(
            id.to_owned(),
            ColonyPlayer {
                id: id.to_owned(),
                name: name.to_owned(),
                rank: OWNER_RANK_ID,
            },
        );
        self.fully_abandoned = false;
        self.dirty = true;
        true
    }

    /// `setOwnerAbandoned`: a made-up owner named `[abandoned]` takes over.
    pub fn set_owner_abandoned(&mut self, rand: &mut dyn Rand) {
        if let Some(o) = self.owner_uuid.clone() {
            self.players.remove(&o);
        }
        self.owner_name = ABANDONED.to_owned();
        let id = random_uuid(rand);
        self.players.insert(
            id.clone(),
            ColonyPlayer {
                id: id.clone(),
                name: ABANDONED.to_owned(),
                rank: OWNER_RANK_ID,
            },
        );
        self.owner_uuid = Some(id);
        self.check_fully_abandoned();
        self.dirty = true;
    }

    /// `restoreOwnerIfNull`.
    pub fn restore_owner_if_null(
        &mut self,
        profile_name: &dyn Fn(&str) -> Option<String>,
        rand: &mut dyn Rand,
    ) {
        if self.owner_entry().is_some() {
            return;
        }
        match self.owner_uuid.clone() {
            Some(id) => {
                if let Some(name) = profile_name(&id) {
                    self.players.insert(
                        id.clone(),
                        ColonyPlayer {
                            id,
                            name,
                            rank: OWNER_RANK_ID,
                        },
                    );
                }
            }
            None => self.set_owner_abandoned(rand),
        }
    }

    /// `getOwner`.
    pub fn owner(
        &mut self,
        profile_name: &dyn Fn(&str) -> Option<String>,
        rand: &mut dyn Rand,
    ) -> Option<String> {
        if self.owner_uuid.is_none() {
            match self.owner_entry() {
                Some(o) => self.owner_uuid = Some(o.id.clone()),
                None => self.restore_owner_if_null(profile_name, rand),
            }
        }
        self.owner_uuid.clone()
    }

    /// `getOwnerName`.
    pub fn owner_name(&mut self) -> &str {
        if self.owner_name.is_empty()
            && let Some(o) = self.owner_entry()
        {
            self.owner_name = o.name.clone();
        }
        &self.owner_name
    }

    fn check_fully_abandoned(&mut self) {
        if self.owner_name() == ABANDONED && self.players_by_rank(OFFICER_RANK_ID).is_empty() {
            self.fully_abandoned = true;
        }
    }

    /// `addRank`: takes the first free id from the hostile rank's on.
    pub fn add_rank(&mut self, name: &str) {
        let mut id = HOSTILE_RANK_ID + 1;
        for i in HOSTILE_RANK_ID..=self.ranks.len() as i32 + 1 {
            if self.rank(i).is_none() {
                id = i;
                break;
            }
        }
        self.ranks.push(Rank::new(id, name, false));
        self.dirty = true;
    }

    /// `removeRank`: its players become neutral; the starting ranks stay.
    pub fn remove_rank(&mut self, id: i32) {
        if self.rank(id).is_none_or(|r| r.initial) {
            return;
        }
        for p in self.players.values_mut().filter(|p| p.rank == id) {
            p.rank = NEUTRAL_RANK_ID;
        }
        self.ranks.retain(|r| r.id != id);
        self.dirty = true;
    }

    /// `upgradePermissions`: fills in actions added in later save versions.
    fn upgrade(&mut self, version: i32, idx: usize) {
        let r = &mut self.ranks[idx];
        let mut changed = false;
        if version < 4 {
            if r.hostile {
                changed |= r.add(Action::HurtCitizen);
                changed |= r.add(Action::HurtVisitor);
            }
            if r.colony_manager {
                changed |= r.add(Action::MapDeaths);
            }
            changed |= r.add(Action::MapBorder);
        }
        if version < 5 && !r.hostile {
            changed |= r.add(Action::AccessToggleables);
        }
        if r.id == OWNER_RANK_ID {
            r.add(Action::EditPermissions);
            r.add(Action::AccessHuts);
            r.add(Action::ManageHuts);
        }
        if changed {
            self.dirty = true;
        }
    }

    /// `savePermissions`: its keys go straight into the colony's save.
    pub fn write_json(&self, o: &mut Map<String, Value>) {
        o.insert(
            "ranks".into(),
            Value::Array(
                self.ranks
                    .iter()
                    .map(|r| {
                        json!({"id": r.id, "name": r.name, "is_initial": r.initial,
                               "is_colony_manager": r.colony_manager, "is_hostile": r.hostile})
                    })
                    .collect(),
            ),
        );
        o.insert(
            "owners".into(),
            Value::Array(
                self.players
                    .values()
                    .map(|p| json!({"id": p.id, "name": p.name, "rank": p.rank}))
                    .collect(),
            ),
        );
        o.insert(
            "permissionMap".into(),
            Value::Array(
                self.ranks
                    .iter()
                    .map(|r| {
                        let flags: Vec<&str> = Action::ALL
                            .into_iter()
                            .filter(|a| r.has(*a))
                            .map(Action::name)
                            .collect();
                        json!({"rank": r.id, "flags": flags})
                    })
                    .collect(),
            ),
        );
        if !self.owner_name.is_empty() {
            o.insert("owner".into(), json!(self.owner_name));
        }
        if let Some(id) = &self.owner_uuid {
            o.insert("ownerid".into(), json!(id));
        }
        o.insert("fully_abandoned".into(), json!(self.fully_abandoned));
        o.insert("permissionVersion".into(), json!(PERMISSIONS_VERSION));
    }

    /// The colony save keys `write_json` writes.
    pub const KEYS: [&'static str; 7] = [
        "ranks",
        "owners",
        "permissionMap",
        "owner",
        "ownerid",
        "fully_abandoned",
        "permissionVersion",
    ];

    /// `loadPermissions` from the colony's save. `profile_name` looks a UUID up in the server's
    /// profile cache; without an entry the saved name is used, and a player without either is
    /// dropped.
    pub fn read_json(
        v: &Value,
        profile_name: &dyn Fn(&str) -> Option<String>,
        rand: &mut dyn Rand,
    ) -> Self {
        let mut p = Self::new();
        let version = v
            .get("permissionVersion")
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32;
        let int = |o: &Value, k: &str| o.get(k).and_then(Value::as_i64).unwrap_or(0) as i32;
        let boolean = |o: &Value, k: &str| o.get(k).and_then(Value::as_bool).unwrap_or(false);
        let string = |o: &Value, k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        if let Some(ranks) = v.get("ranks") {
            p.ranks.clear();
            for r in ranks.as_array().into_iter().flatten() {
                let rank = Rank {
                    id: int(r, "id"),
                    name: string(r, "name"),
                    permissions: 0,
                    initial: boolean(r, "is_initial"),
                    colony_manager: boolean(r, "is_colony_manager"),
                    hostile: boolean(r, "is_hostile"),
                };
                let idx = match p.ranks.iter().position(|x| x.id == rank.id) {
                    Some(i) => {
                        p.ranks[i] = rank;
                        i
                    }
                    None => {
                        p.ranks.push(rank);
                        p.ranks.len() - 1
                    }
                };
                p.upgrade(version, idx);
            }
            for pm in v
                .get("permissionMap")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let id = int(pm, "rank");
                let flags: Vec<Action> = pm
                    .get("flags")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .filter_map(Action::from_name)
                    .collect();
                if let Some(r) = p.rank_mut(id) {
                    for a in flags {
                        r.add(a);
                    }
                }
            }
        }
        const OLD_RANKS: [&str; 5] = ["OWNER", "OFFICER", "FRIEND", "NEUTRAL", "HOSTILE"];
        for o in v
            .get("owners")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let id = string(o, "id");
            let saved = string(o, "name");
            let rank = if version >= 3 {
                Some(int(o, "rank"))
            } else {
                let old = o.get("rank").and_then(Value::as_str).unwrap_or("");
                OLD_RANKS.iter().position(|r| *r == old).map(|i| i as i32)
            };
            let Some(rank) = rank.filter(|r| p.rank(*r).is_some()) else {
                continue;
            };
            let name = match profile_name(&id) {
                Some(n) => n,
                None if !saved.is_empty() => saved,
                None => continue,
            };
            p.players
                .insert(id.clone(), ColonyPlayer { id, name, rank });
        }
        if v.get("owner").is_some() {
            p.owner_name = string(v, "owner");
        }
        if let Some(id) = v.get("ownerid").and_then(Value::as_str)
            && is_uuid(id)
        {
            p.owner_uuid = Some(id.to_owned());
        }
        match v.get("fully_abandoned") {
            Some(f) => p.fully_abandoned = f.as_bool().unwrap_or(false),
            None => p.check_fully_abandoned(),
        }
        p.restore_owner_if_null(profile_name, rand);
        p
    }
}

/// Whether `UUID.fromString` would take it: five dash-separated hex groups.
fn is_uuid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    parts.len() == 5
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 16 && p.chars().all(|c| c.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use minecolonies_data::rand::JavaRandom;

    const A: &str = "11111111-1111-4111-8111-111111111111";
    const B: &str = "22222222-2222-4222-8222-222222222222";

    fn none(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn starting_ranks_follow_the_fallthrough() {
        let p = Permissions::new();
        let names: Vec<&str> = p.ranks.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["Owner", "Officer", "Friend", "Neutral", "Hostile"]);
        let owner = p.rank(OWNER_RANK_ID).unwrap();
        assert!(owner.has(Action::EditPermissions) && owner.has(Action::OpenContainer));
        assert!(owner.has(Action::AccessHuts) && owner.colony_manager);
        let officer = p.rank(OFFICER_RANK_ID).unwrap();
        assert!(!officer.has(Action::EditPermissions) && officer.has(Action::ShootArrow));
        let neutral = p.rank(NEUTRAL_RANK_ID).unwrap();
        assert_eq!(
            neutral.permissions,
            Action::AccessToggleables.flag() | Action::MapBorder.flag()
        );
        let hostile = p.rank(HOSTILE_RANK_ID).unwrap();
        assert!(hostile.hostile && hostile.has(Action::HurtCitizen));
        assert!(!p.has_permission(NEUTRAL_RANK_ID, Action::OpenContainer));
        assert!(p.player_has_permission(A, Action::OpenContainer, true));
        assert!(!p.player_has_permission(A, Action::Explode, true));
    }

    #[test]
    fn altering_permissions() {
        let mut p = Permissions::new();
        // Officers can't edit; owners can, but not take hut access from themselves.
        assert!(!p.alter_permission(OFFICER_RANK_ID, FRIEND_RANK_ID, Action::Explode, true));
        assert!(p.alter_permission(OWNER_RANK_ID, FRIEND_RANK_ID, Action::Explode, true));
        assert!(!p.alter_permission(OWNER_RANK_ID, OWNER_RANK_ID, Action::AccessHuts, false));
        assert!(p.alter_permission(OWNER_RANK_ID, OWNER_RANK_ID, Action::Explode, true));
        p.set_permission(OFFICER_RANK_ID, Action::EditPermissions, true);
        assert!(!p.can_alter_permission(OFFICER_RANK_ID, OWNER_RANK_ID, Action::Explode));
        // Neutral never edits or teleports, whatever its flags.
        p.set_permission(NEUTRAL_RANK_ID, Action::TeleportToColony, true);
        assert!(!p.has_permission(NEUTRAL_RANK_ID, Action::TeleportToColony));
        assert!(p.dirty);
    }

    #[test]
    fn players_owner_and_abandonment() {
        let mut rand = JavaRandom::new(3);
        let mut p = Permissions::new();
        p.set_owner(A, "Alice");
        assert!(p.add_player_by_name(Some((B, "Bob")), FRIEND_RANK_ID));
        assert!(!p.add_player_by_name(Some((A, "Alice")), FRIEND_RANK_ID));
        assert!(!p.add_player_by_name(None, FRIEND_RANK_ID));
        assert_eq!(p.rank_of(B), FRIEND_RANK_ID);
        assert_eq!(p.rank_of("x"), NEUTRAL_RANK_ID);
        assert!(p.set_player_rank(B, OFFICER_RANK_ID, None));
        assert_eq!(
            p.events,
            vec![PermissionEvent::RankChanged {
                player: B.into(),
                rank: OFFICER_RANK_ID,
                old_rank: FRIEND_RANK_ID
            }]
        );
        assert!(!p.remove_player(A));
        p.set_owner_abandoned(&mut rand);
        assert_eq!(p.owner_name(), ABANDONED);
        let id = p.owner_uuid.clone().unwrap();
        assert!(is_uuid(&id) && id.as_bytes()[14] == b'4' && !p.players.contains_key(A));
        // An officer is still there.
        assert!(!p.fully_abandoned);
        assert!(p.remove_player(B));
        assert!(p.fully_abandoned);
        p.add_rank("Guest");
        p.add_rank("Guard");
        assert_eq!(p.ranks[5].id, 5);
        assert_eq!(p.ranks[6].id, 6);
        p.add_player(B, "Bob", 5);
        p.remove_rank(5);
        p.remove_rank(OWNER_RANK_ID);
        assert_eq!(p.ranks.len(), 6);
        assert_eq!(p.rank_of(B), NEUTRAL_RANK_ID);
    }

    #[test]
    fn save_and_load() {
        let mut rand = JavaRandom::new(1);
        let mut p = Permissions::new();
        p.set_owner(A, "Alice");
        p.add_player(B, "Bob", FRIEND_RANK_ID);
        p.add_rank("Guest");
        p.set_permission(5, Action::OpenContainer, true);
        let mut o = Map::new();
        p.write_json(&mut o);
        let v = Value::Object(o);
        assert_eq!(v["permissionVersion"], 5);
        assert_eq!(
            v["permissionMap"][5],
            json!({"rank": 5, "flags": ["OPEN_CONTAINER"]})
        );
        assert_eq!(v["owners"][0], json!({"id": A, "name": "Alice", "rank": 0}));
        let mut l = Permissions::read_json(&v, &none, &mut rand);
        assert!(!l.dirty);
        l.events.clear();
        p.dirty = false;
        assert_eq!(l, p);
        // The profile cache's name wins over the saved one.
        let l = Permissions::read_json(&v, &|id| (id == B).then(|| "Robert".to_owned()), &mut rand);
        assert_eq!(l.players[B].name, "Robert");
    }

    #[test]
    fn old_saves_upgrade() {
        let mut rand = JavaRandom::new(1);
        // Version 2: ranks by name, no newer actions, no owner id.
        let v = json!({
            "permissionVersion": 2,
            "ranks": [
                {"id": 0, "name": "Owner", "is_initial": true, "is_colony_manager": true},
                {"id": 4, "name": "Hostile", "is_initial": true, "is_hostile": true},
            ],
            "permissionMap": [{"rank": 0, "flags": ["PLACE_HUTS", "NOT_AN_ACTION"]}],
            "owners": [
                {"id": A, "name": "Alice", "rank": "OWNER"},
                {"id": B, "name": "", "rank": "HOSTILE"},
            ],
            "owner": "Alice",
        });
        let p = Permissions::read_json(&v, &none, &mut rand);
        let owner = p.rank(0).unwrap();
        for a in [
            Action::PlaceHuts,
            Action::MapDeaths,
            Action::MapBorder,
            Action::AccessToggleables,
            Action::EditPermissions,
            Action::AccessHuts,
            Action::ManageHuts,
        ] {
            assert!(owner.has(a), "{a:?}");
        }
        let hostile = p.rank(4).unwrap();
        assert!(hostile.has(Action::HurtVisitor) && !hostile.has(Action::AccessToggleables));
        // Bob has no name anywhere and is dropped; Alice is the owner.
        assert_eq!(p.players.len(), 1);
        assert_eq!(p.owner_entry().unwrap().id, A);
        assert!(p.dirty);
        // Without any owner the colony is abandoned.
        let p = Permissions::read_json(&json!({}), &none, &mut rand);
        assert_eq!(p.owner_name, ABANDONED);
        assert!(p.fully_abandoned);
        assert_eq!(p.ranks.len(), 5);
    }
}
