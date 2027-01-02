//! Farsiege's fixed-step rules. No Bevy, networking, random host imports, or wall clock here.
mod arsenal;
mod bots;
#[cfg(test)]
mod contract;
pub mod crafting;
mod game;
mod map;
pub mod movement;
pub mod wire;
pub mod world;

pub use arsenal::{CANNON_GRAVITY, cannon_launch, construction, placement, targeting};
pub use crafting::{Pack, Recipe};
pub use game::Game;
use glam::{IVec3, Vec3, vec3};
use serde::{Deserialize, Serialize};
use world::{Block, Edit};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum BotSkill {
    Off,
    Easy,
    #[default]
    Normal,
    Hard,
}
impl BotSkill {
    pub const ALL: [Self; 4] = [Self::Off, Self::Easy, Self::Normal, Self::Hard];
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Easy => "easy",
            Self::Normal => "normal",
            Self::Hard => "hard",
        }
    }
}

/// A socket may only join a room with this wire format and base terrain.
pub const PROTOCOL_VERSION: u32 = 23;
pub const HZ: u32 = 30;
pub const DT: f32 = 1. / HZ as f32;
pub const MAX_SLOTS: usize = 128;
pub const SLOTS: usize = 8;
/// The ocean is independent of bucket water.
pub const SEA_LEVEL: f32 = 3.5;
pub const ROUND_TICKS: u32 = HZ * 60 * 60;
pub const RESET_TICKS: u32 = HZ * 10;
pub const FLAG_LIMIT: u16 = 3;
pub const HP: i16 = 100;
pub const MAX_BRICKS: u8 = 64;
pub const MAX_TNT: u8 = 6;
pub const BOW_CHARGE: u16 = 23;
pub const BUCKET_REFILL: u16 = 165;
pub const SPAWN_DELAY: u16 = 100;
/// Briefly preserve a falling strike when the player clutches into water.
pub const DIVE_TICKS: u16 = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Arena {
    #[default]
    Sunvault,
    Breakwater,
    Crags,
    Fjord,
    Caldera,
    Spires,
    Highlands,
    Summit,
}

impl Arena {
    pub const CLASSIC: [Self; 2] = [Self::Sunvault, Self::Breakwater];
    pub const ALL: [Self; 8] = [
        Self::Sunvault,
        Self::Breakwater,
        Self::Crags,
        Self::Fjord,
        Self::Caldera,
        Self::Spires,
        Self::Highlands,
        Self::Summit,
    ];
    pub fn path(self) -> &'static str {
        ["sunvault", "breakwater", "crags", "fjord", "caldera", "spires", "highlands", "summit"]
            [self as usize]
    }
    pub fn label(self) -> &'static str {
        ["Sunvault", "Breakwater", "Crags", "Fjord", "Caldera", "Spires", "Highlands", "Summit"]
            [self as usize]
    }
    pub fn other(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }
    pub fn slots(self) -> usize {
        [SLOTS, SLOTS, 16, 24, 32, 48, 64, MAX_SLOTS][self as usize]
    }
    pub fn front(self) -> i32 {
        [0, 0, 20, 26, 32, 40, 19, 35][self as usize]
    }
    pub fn bounds(self) -> IVec3 {
        let (x, y, z) = [
            (48, 36, 24),
            (48, 56, 72),
            (96, 64, 32),
            (112, 72, 40),
            (120, 72, 40),
            (136, 80, 48),
            (152, 80, 64),
            (200, 80, 104),
        ][self as usize];
        IVec3::new(x, y, z)
    }
    pub fn contains(self, p: IVec3) -> bool {
        let b = self.bounds();
        (-b.x..b.x).contains(&p.x) && (-b.z..b.z).contains(&p.z) && (0..b.y).contains(&p.y)
    }
    pub fn offset(self) -> i32 {
        if self.front() == 0 { 0 } else { self.front() - 15 }
    }
    pub fn imported(self) -> bool {
        matches!(self, Self::Highlands | Self::Summit)
    }
    pub fn objective(self, t: Team) -> IVec3 {
        let (x, y) = match self {
            Self::Breakwater => (23, 10),
            Self::Highlands => (69, 32),
            Self::Summit => (82, 10),
            _ => return world::objective(t) + IVec3::X * self.offset() * t.sign(),
        };
        IVec3::new(t.sign() * x, y, 0)
    }
    pub fn home(self, t: Team) -> Vec3 {
        self.objective(t).as_vec3() + vec3(0.5, -1., 0.5)
    }
    pub fn flags_per_team(self) -> usize {
        match self {
            Self::Highlands => 2,
            Self::Summit => 3,
            _ => 1,
        }
    }
    // Interleave teams in A, B, C order so the low bit always identifies the owner.
    pub fn flag_indices(self, team: Team) -> impl Iterator<Item = usize> {
        (0..self.flags_per_team()).map(move |lane| lane * 2 + team as usize)
    }
    pub fn stand(self, index: usize) -> IVec3 {
        let team = Team::of(index);
        let (x, y, z) = match (self, index / 2) {
            (Self::Highlands, 0) => (130, 40, -39),
            (Self::Highlands, 1) => (130, 40, 39),
            (Self::Summit, 0) => (91, 9, -84),
            (Self::Summit, 1) => (175, 18, 0),
            (Self::Summit, 2) => (91, 9, 84),
            _ => return self.objective(team),
        };
        IVec3::new(x * team.sign(), y, z * team.sign())
    }
    fn objective_cells(self) -> impl Iterator<Item = IVec3> {
        (0..self.flags_per_team() * 2).map(move |i| self.stand(i)).chain(
            Team::ALL.into_iter().filter(move |_| self.flags_per_team() > 1).map(move |t| self.objective(t)),
        )
    }
    pub fn defense_floor(self, p: IVec3) -> bool {
        self.objective_cells().any(|at| {
            let d = at - p;
            let radius = if self.imported() { 2 } else { 4 };
            d.y == 2 && d.x.abs() <= radius && d.z.abs() <= radius
        })
    }
    pub fn iron_nodes(self, t: Team) -> [IVec3; 14] {
        if self.imported() {
            // Sample the inward faces of the original deposits for bot and HUD targeting.
            return std::array::from_fn(|i| {
                let j = i as i32 / 2;
                let side = if i % 2 == 0 { 1 } else { -1 };
                match self {
                    Self::Highlands => {
                        IVec3::new((70 + j) * t.sign(), 32, side * (35 + j / 4) - i as i32 % 2)
                    }
                    Self::Summit => {
                        IVec3::new((80 + j) * t.sign(), 8, side * if j == 0 || j == 6 { 6 } else { 5 })
                    }
                    _ => unreachable!(),
                }
            });
        }
        if self == Self::Breakwater {
            return world::iron_nodes(t).map(|p| {
                IVec3::new(if p.x.abs() == 4 { 16 * t.sign() } else { p.x - 8 * t.sign() }, p.y, p.z)
            });
        }
        world::iron_nodes(t).map(|mut p| {
            if self.front() > 0 {
                p.x = t.sign() * (if p.x.abs() == 4 { self.front() + 5 } else { p.x.abs() + self.offset() });
            }
            p
        })
    }
    pub(crate) fn spawn_pad(self) -> (i32, i32, i32) {
        match self {
            Self::Sunvault => (36, 41, 6),
            Self::Breakwater => (28, 33, 6),
            _ => (self.front() + 23, self.front() + 32, 9),
        }
    }
    pub fn spawn(self, id: usize) -> Vec3 {
        if self == Self::Breakwater {
            return world::spawn(id) - Vec3::X * (8 * Team::of(id).sign()) as f32;
        }
        if self.front() == 0 {
            return world::spawn(id);
        }
        let i = id / 2;
        let side = Team::of(id).sign();
        if self.imported() {
            let (x, y, width) = match self {
                Self::Highlands => (73, 31, 8),
                Self::Summit => (85, 9, 8),
                _ => unreachable!(),
            };
            let z = i as i32 % width - width / 2;
            return IVec3::new(side * (x + i as i32 / width), y, side * z).as_vec3() + vec3(0.5, 0., 0.5);
        }
        let x = self.front() + 24 + (i / 8) as i32;
        let z = [-4, 4, -2, 2, -6, 6, -8, 8][i % 8];
        vec3((side * x) as f32 + 0.5, 9., (side * z) as f32 + 0.5)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum Team {
    Tide,
    Flare,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum TeamChoice {
    Tide,
    Flare,
    Random,
}

// Keep inputs and seats Copy while sending ordinary strings on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
#[cfg_attr(test, derive(schemars::JsonSchema), schemars(with = "String", extend("pattern" = "^[a-zA-Z0-9_-]{1,16}$")))]
pub struct PlayerName([u8; 16]);

impl PlayerName {
    pub fn parse(text: &str) -> Option<Self> {
        let mut bytes = [0; 16];
        if text.is_empty() || !text.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-')) {
            return None;
        }
        bytes.get_mut(..text.len())?.copy_from_slice(text.as_bytes());
        Some(Self(bytes))
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap().trim_end_matches('\0')
    }
}

impl TryFrom<String> for PlayerName {
    type Error = &'static str;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value).ok_or("invalid player name")
    }
}

impl Serialize for PlayerName {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Seat {
    pub name: Option<PlayerName>,
    pub name_taken: bool,
    pub name_revision: u32,
    pub player: Option<usize>,
    pub required: bool,
    pub random: bool,
}

impl Team {
    pub const ALL: [Team; 2] = [Team::Tide, Team::Flare];
    pub fn of(id: usize) -> Self {
        Self::ALL[id % 2]
    }
    pub fn sign(self) -> i32 {
        if self == Self::Tide { -1 } else { 1 }
    }
    pub fn other(self) -> Self {
        Self::ALL[1 - self as usize]
    }
    pub fn block(self) -> Block {
        if self == Self::Tide { Block::Tide } else { Block::Flare }
    }
    pub fn name(self) -> &'static str {
        if self == Self::Tide { "Tide" } else { "Flare" }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum Item {
    #[default]
    Blade,
    Axe,
    Bow,
    Brick,
    Bucket,
    Tnt,
    Ladder,
    Stair,
    Button,
}

impl Item {
    pub const ALL: [Self; 9] = [
        Self::Blade,
        Self::Axe,
        Self::Bow,
        Self::Brick,
        Self::Bucket,
        Self::Tnt,
        Self::Ladder,
        Self::Stair,
        Self::Button,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Blade => "Blade",
            Self::Axe => "Axe",
            Self::Bow => "Bow",
            Self::Brick => "Brick",
            Self::Bucket => "Water",
            Self::Tnt => "TNT",
            Self::Ladder => "Ladder",
            Self::Stair => "Stair",
            Self::Button => "Button",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum TeamOrder {
    Defend,
    Escort,
    Bridge,
    Push,
}

impl TeamOrder {
    pub const ALL: [Self; 4] = [Self::Defend, Self::Escort, Self::Bridge, Self::Push];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum DamageSource {
    Blade,
    Axe,
    Arrow,
    Cannon,
    Tnt,
    Fall,
    Void,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Death {
    pub killer: Option<usize>,
    pub weapon: Option<DamageSource>,
    pub cause: DamageSource,
}

pub mod key {
    pub const FORWARD: u16 = 1;
    pub const BACK: u16 = 2;
    pub const LEFT: u16 = 4;
    pub const RIGHT: u16 = 8;
    pub const JUMP: u16 = 16;
    pub const SPRINT: u16 = 32;
    pub const SNEAK: u16 = 64;
    pub const ACTION: u16 = 128;
    pub const ACTIONS: u16 = JUMP | ACTION;
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub seq: u32,
    pub keys: u16,
    pub yaw: f32,
    pub pitch: f32,
    pub item: Item,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub craft: Option<Recipe>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<TeamChoice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<TeamOrder>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<PlayerName>,
}

impl Input {
    pub fn held(self, mask: u16) -> bool {
        self.keys & mask != 0
    }
    pub fn valid(self) -> bool {
        self.keys < 256
            && self.pitch.is_finite()
            && self.yaw.is_finite()
            && self.yaw.abs() < 1e5
            && self.pitch.abs() <= 1.571
    }
    pub fn facing(p: &Player) -> Self {
        Self { yaw: p.yaw, pitch: p.pitch, item: p.item, ..Self::default() }
    }
    pub fn look(&mut self, offset: Vec3) {
        self.yaw = offset.z.atan2(offset.x);
        self.pitch = offset.y.atan2(offset.xz_len()).clamp(-1.56, 1.56);
    }
}

pub trait Horizontal {
    fn flat(self) -> Self;
    fn xz_len(self) -> f32;
}
impl Horizontal for Vec3 {
    fn flat(self) -> Self {
        self.with_y(0.)
    }
    fn xz_len(self) -> f32 {
        self.flat().length()
    }
}

pub fn direction(yaw: f32, pitch: f32) -> Vec3 {
    vec3(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Player {
    pub custom_name: Option<PlayerName>,
    pub id: usize,
    pub bot: bool,
    pub vacant: bool,
    #[cfg_attr(test, schemars(with = "[f32; 3]"))]
    pub pos: Vec3,
    #[cfg_attr(test, schemars(with = "[f32; 3]"))]
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub grounded: bool,
    pub sneaking: bool,
    pub wet: bool,
    pub hp: i16,
    pub respawn: u16,
    pub immunity: u16,
    pub dive: u16,
    pub cooldown: u16,
    pub use_delay: u16,
    pub draw: u16,
    pub item: Item,
    pub pack: Pack,
    pub bricks: u8,
    pub tnt: u8,
    pub refill: u16,
    #[cfg_attr(test, schemars(with = "Option<[i32; 3]>"))]
    pub mining: Option<IVec3>,
    pub progress: u16,
    pub kills: u16,
    pub deaths: u16,
    pub captures: u16,
    pub death: Option<Death>,
    pub assignment: Option<(TeamOrder, usize, u32)>,
    pub ack: u32,
    pub coyote: u8,
    pub knock: u8,
    #[serde(skip)]
    pub(crate) last_hit: Option<(usize, u32, DamageSource)>,
    #[serde(skip)]
    pub(crate) heal_at: u32,
}
impl Player {
    fn new(id: usize, bot: bool, arena: Arena) -> Self {
        let pos = arena.spawn(id);
        let mut aim = Input::default();
        aim.look(-pos.flat() + vec3(0., -3., 0.));
        Self {
            id,
            custom_name: None,
            bot,
            vacant: false,
            pos,
            vel: Vec3::ZERO,
            yaw: aim.yaw,
            pitch: aim.pitch,
            grounded: true,
            sneaking: false,
            wet: false,
            hp: HP,
            respawn: 0,
            immunity: 60,
            dive: 0,
            cooldown: 0,
            use_delay: 0,
            draw: 0,
            item: Item::Blade,
            pack: Pack::default(),
            bricks: MAX_BRICKS,
            tnt: MAX_TNT,
            refill: 0,
            mining: None,
            progress: 0,
            kills: 0,
            deaths: 0,
            captures: 0,
            death: None,
            assignment: None,
            ack: 0,
            coyote: 0,
            knock: 0,
            last_hit: None,
            heal_at: 0,
        }
    }
    pub fn team(&self) -> Team {
        Team::of(self.id)
    }
    pub fn eye(&self) -> Vec3 {
        self.pos + Vec3::Y * if self.sneaking { 1.36 } else { 1.59 }
    }
    pub fn dir(&self) -> Vec3 {
        direction(self.yaw, self.pitch)
    }
    pub fn human(&self) -> bool {
        !self.bot && !self.vacant
    }
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
    pub fn name(&self) -> &str {
        self.custom_name.as_ref().map_or_else(|| Self::slot_name(self.id, self.bot), PlayerName::as_str)
    }

    pub fn slot_name(id: usize, bot: bool) -> &'static str {
        static NAMES: std::sync::LazyLock<[[String; MAX_SLOTS]; 2]> = std::sync::LazyLock::new(|| {
            [
                std::array::from_fn(|i| format!("Pilot {}", i + 1)),
                std::array::from_fn(|i| format!("bot-{}", i + 1)),
            ]
        });
        &NAMES[bot as usize][id]
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum Flag {
    #[default]
    Home,
    Held(usize),
    Dropped(#[cfg_attr(test, schemars(with = "[f32; 3]"))] Vec3, u16),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum ShotKind {
    Arrow,
    Embedded,
    Tnt,
    Shell,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Shot {
    pub id: u32,
    pub owner: usize,
    pub kind: ShotKind,
    #[cfg_attr(test, schemars(with = "[f32; 3]"))]
    pub pos: Vec3,
    #[cfg_attr(test, schemars(with = "[f32; 3]"))]
    pub vel: Vec3,
    pub fuse: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Cannon {
    #[cfg_attr(test, schemars(with = "[i32; 3]"))]
    pub cell: IVec3,
    pub yaw: f32,
    pub pitch: f32,
    pub reload: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum Effect {
    Swing,
    Arrow,
    Impact,
    Damage,
    Frag,
    Fall,
    Respawn,
    Place,
    Mine,
    Iron,
    Craft(Recipe),
    Pour,
    Save,
    /// A critical strike after a water landing. Carries the health actually lost.
    DiveHit(u8),
    Spring,
    Fuse,
    Launch,
    Blast,
    Foam,
    Steal,
    Return,
    Capture,
    Win,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Event {
    pub kind: Effect,
    #[cfg_attr(test, schemars(with = "[f32; 3]"))]
    pub pos: Vec3,
    pub actor: usize,
    pub target: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct State {
    pub skill: BotSkill,
    pub arena: Arena,
    pub round: u32,
    pub tick: u32,
    /// Shared pre-match time in ticks. The match clock stays at zero until it expires.
    pub countdown: u32,
    pub seats: Vec<Option<Seat>>,
    pub players: Vec<Player>,
    pub shots: Vec<Shot>,
    pub cannons: Vec<Cannon>,
    pub scores: [u16; 2],
    pub flags: Vec<Flag>,
    pub winner: Option<Team>,
    pub ended: Option<u32>,
    pub practice: bool,
}

impl State {
    pub fn flag_pos(&self, index: usize) -> Vec3 {
        match self.flags[index] {
            Flag::Home => self.arena.stand(index).as_vec3() + vec3(0.5, -1., 0.5),
            Flag::Held(id) => self.players[id].pos,
            Flag::Dropped(p, _) => p,
        }
    }
    pub fn missing_flag(&self, team: Team) -> Option<usize> {
        self.arena.flag_indices(team).find(|&i| self.flags[i] != Flag::Home)
    }
    pub fn carrying(&self, id: usize) -> bool {
        self.flags.contains(&Flag::Held(id))
    }
    pub fn nearby_cannon(&self, id: usize, terrain: &world::Terrain) -> Option<usize> {
        let eye = self.players[id].eye();
        self.cannons
            .iter()
            .enumerate()
            .filter_map(|(i, c)| {
                let mount = world::center(c.cell) + Vec3::Y * 0.59;
                let d = eye.distance_squared(mount);
                (d <= 3.9 * 3.9 && terrain.visible(eye, mount)).then_some((i, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
}

/// Players and moving shots are absolute. Rooms send embedded arrows only on impact or welcome.
/// The first frame on a socket contains its assigned seat and the complete map patch.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Frame {
    pub seat: Option<usize>,
    pub state: State,
    pub removed_arrows: Vec<u32>,
    pub edits: Vec<Edit>,
    pub events: Vec<Event>,
}
