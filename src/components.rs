use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Title,
    ShipGallery,
    Playing,
    LevelUp,
    Paused,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlayerShipKind {
    #[default]
    ClassicPyramid,
    CrossDart,
    BipyramidLance,
    WingletPyramid,
    DeltaArrowhead,
    TriWingPrism,
    HaloedSpear,
    BarbedHarpoon,
}

impl PlayerShipKind {
    pub const ALL: [PlayerShipKind; 8] = [
        PlayerShipKind::ClassicPyramid,
        PlayerShipKind::CrossDart,
        PlayerShipKind::BipyramidLance,
        PlayerShipKind::WingletPyramid,
        PlayerShipKind::DeltaArrowhead,
        PlayerShipKind::TriWingPrism,
        PlayerShipKind::HaloedSpear,
        PlayerShipKind::BarbedHarpoon,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&k| k == self).unwrap_or(0)
    }

    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn name(self) -> &'static str {
        match self {
            PlayerShipKind::ClassicPyramid => "CLASSIC PYRAMID",
            PlayerShipKind::CrossDart => "SWEPT-FIN CROSS DART",
            PlayerShipKind::BipyramidLance => "FACETED BIPYRAMID LANCE",
            PlayerShipKind::WingletPyramid => "FLOATING-WINGLET PYRAMID",
            PlayerShipKind::DeltaArrowhead => "V-NOTCHED DELTA ARROWHEAD",
            PlayerShipKind::TriWingPrism => "TRI-WING STEALTH PRISM",
            PlayerShipKind::HaloedSpear => "HALOED CRYSTAL SPEAR",
            PlayerShipKind::BarbedHarpoon => "BARBED CRYSTAL HARPOON",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            PlayerShipKind::ClassicPyramid => "CLASSIC",
            PlayerShipKind::CrossDart => "CROSS DART",
            PlayerShipKind::BipyramidLance => "BIPYRAMID",
            PlayerShipKind::WingletPyramid => "WINGLETS",
            PlayerShipKind::DeltaArrowhead => "ARROWHEAD",
            PlayerShipKind::TriWingPrism => "TRI-WING",
            PlayerShipKind::HaloedSpear => "HALO SPEAR",
            PlayerShipKind::BarbedHarpoon => "HARPOON",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PlayerShipKind::ClassicPyramid => "Original elongated 4-sided neon pyramid spearhead.",
            PlayerShipKind::CrossDart => "Central needle core with 4 swept-back cruciform delta fins.",
            PlayerShipKind::BipyramidLance => "Cut-gem double-tapered lance with beveled octagonal waist.",
            PlayerShipKind::WingletPyramid => "Faceted pyramid core flanked by 4 detached hovering winglet shards.",
            PlayerShipKind::DeltaArrowhead => "Wide-swept vector interceptor with deep rear V-notch and floating core.",
            PlayerShipKind::TriWingPrism => "Aggressive 3-fold razor dart with 3 swept notched stealth wings.",
            PlayerShipKind::HaloedSpear => "6-sided crystal spear encircled by a counter-spinning gyro halo.",
            PlayerShipKind::BarbedHarpoon => "6-sided crystal javelin armed with 4 backward-swept geometric barbs.",
        }
    }
}

#[derive(Resource, Default)]
pub struct SelectedShip {
    pub kind: PlayerShipKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TitleMenuFocus {
    #[default]
    StartRun,
    Quit,
}

#[derive(Resource, Default)]
pub struct TitleMenuState {
    pub focus: TitleMenuFocus,
    pub carousel_slide_offset: f32,
    pub carousel_yaw_kick: f32,
    pub scroll_cooldown: f32,
}

/// Marker for all 3D entities belonging to the Main Menu synthwave horizon scene.
#[derive(Component)]
pub struct TitleSceneEntity;

#[derive(Component)]
pub struct TitleHeroShip {
    pub displayed_kind: PlayerShipKind,
    pub base_pos: Vec3,
}

#[derive(Component)]
pub struct TitleHeroEdgeChild;

#[derive(Component)]
pub struct TitleMenuGridScroll {
    pub step: f32,
}

#[derive(Component)]
pub struct PlayerEdgeChild;

#[derive(Component)]
pub struct PlayerHaloRing {
    pub speed: f32,
}

/// Marker component for all entities spawned as part of a gameplay run.
/// Despawned cleanly when restarting or returning to Title.
#[derive(Component)]
pub struct RunEntity;

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct Player {
    pub hp: f32,
    pub max_hp: f32,
    pub move_speed: f32,
    pub pickup_radius: f32,
    pub damage_mult: f32,
    pub cooldown_mult: f32,
    pub invuln_timer: f32,
    pub hit_flash_timer: f32,
    pub dash_timer: f32,
    pub dash_cooldown: f32,
    pub dash_max_cooldown: f32,
    pub dash_dir: Vec2,
    pub facing: Vec2,
    pub yaw: f32,
    pub roll: f32,
    pub target_enemy: Option<Entity>,
    pub weapons: Vec<WeaponSlot>,
    pub passives: Vec<PassiveSlot>,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            hp: 100.0,
            max_hp: 100.0,
            move_speed: 10.5,
            pickup_radius: 4.0,
            damage_mult: 1.0,
            cooldown_mult: 1.0,
            invuln_timer: 0.0,
            hit_flash_timer: 0.0,
            dash_timer: 0.0,
            dash_cooldown: 0.0,
            dash_max_cooldown: 1.85,
            dash_dir: Vec2::new(0.0, -1.0),
            facing: Vec2::new(0.0, -1.0),
            yaw: 0.0,
            roll: 0.0,
            target_enemy: None,
            weapons: vec![WeaponSlot::new(WeaponKind::PulseBolt)],
            passives: Vec::new(),
        }
    }
}

impl Player {
    pub fn weapon_level(&self, kind: WeaponKind) -> u32 {
        self.weapons
            .iter()
            .find(|w| w.kind == kind)
            .map(|w| w.level)
            .unwrap_or(0)
    }

    pub fn passive_level(&self, kind: PassiveKind) -> u32 {
        self.passives
            .iter()
            .find(|p| p.kind == kind)
            .map(|p| p.level)
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponKind {
    PulseBolt,
    OrbitBlades,
    PlasmaNova,
    ArcLightning,
    SeekingShards,
    LaserBeam,
}

impl WeaponKind {
    pub const ALL: [WeaponKind; 6] = [
        WeaponKind::PulseBolt,
        WeaponKind::OrbitBlades,
        WeaponKind::PlasmaNova,
        WeaponKind::ArcLightning,
        WeaponKind::SeekingShards,
        WeaponKind::LaserBeam,
    ];

    pub const MAX_LEVEL: u32 = 9;
    pub const OVERDRIVE_LEVEL: u32 = 5;
    pub const APEX_LEVEL: u32 = 9;

    /// Evolution tier for a weapon level:
    /// 0 = Standard (LV.1-4, Electric Cyan)
    /// 1 = Overdrive (LV.5-8, Hyper Violet)
    /// 2 = Apex (LV.9, Solar Gold)
    pub fn tier_for_level(level: u32) -> u8 {
        if level >= Self::APEX_LEVEL {
            2
        } else if level >= Self::OVERDRIVE_LEVEL {
            1
        } else {
            0
        }
    }

    pub fn tier_color(tier: u8) -> Color {
        match tier {
            0 => Color::srgb(0.16, 0.95, 1.0),
            1 => Color::srgb(0.86, 0.28, 1.0),
            _ => Color::srgb(1.0, 0.84, 0.22),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            WeaponKind::PulseBolt => "PULSE BOLT",
            WeaponKind::OrbitBlades => "ORBIT BLADES",
            WeaponKind::PlasmaNova => "PLASMA NOVA",
            WeaponKind::ArcLightning => "ARC LIGHTNING",
            WeaponKind::SeekingShards => "SEEKING SHARDS",
            WeaponKind::LaserBeam => "PRISM LASER",
        }
    }

    #[allow(dead_code)]
    pub fn shape_tag(self) -> &'static str {
        match self {
            WeaponKind::PulseBolt => "CAPSULE",
            WeaponKind::OrbitBlades => "TETRAHEDRON",
            WeaponKind::PlasmaNova => "TORUS WAVE",
            WeaponKind::ArcLightning => "HEX BOLT",
            WeaponKind::SeekingShards => "CONE MISSILE",
            WeaponKind::LaserBeam => "CYLINDER RAY",
        }
    }

    pub fn color(self) -> Color {
        match self {
            WeaponKind::PulseBolt => Color::srgb(0.16, 0.95, 1.0),
            WeaponKind::OrbitBlades => Color::srgb(0.22, 0.92, 1.0),
            WeaponKind::PlasmaNova => Color::srgb(0.14, 0.88, 1.0),
            WeaponKind::ArcLightning => Color::srgb(0.35, 0.97, 1.0),
            WeaponKind::SeekingShards => Color::srgb(0.18, 0.94, 1.0),
            WeaponKind::LaserBeam => Color::srgb(0.28, 0.95, 1.0),
        }
    }

    pub fn description(self, next_level: u32) -> &'static str {
        match (self, next_level) {
            (WeaponKind::PulseBolt, 1) => "Auto-fires glowing cyan plasma capsules at the nearest foe.",
            (WeaponKind::PulseBolt, 2) => "+1 bolt per volley (2 total), higher damage, faster fire rate.",
            (WeaponKind::PulseBolt, 3) => "3-bolt spread volley and +1 enemy pierce.",
            (WeaponKind::PulseBolt, 4) => "4-bolt volley with faster cadence and higher damage.",
            (WeaponKind::PulseBolt, 5) => "OVERDRIVE [VIOLET]: 5 explosive plasma bolts with 3 pierce & violet blast tips.",
            (WeaponKind::PulseBolt, 6) => "6 violet plasma bolts per volley with wider blast radius.",
            (WeaponKind::PulseBolt, 7) => "+1 pierce (4 total) and faster overdrive fire rate.",
            (WeaponKind::PulseBolt, 8) => "7-bolt hyper-velocity barrage with heavier explosive damage.",
            (WeaponKind::PulseBolt, _) => "APEX [SOLAR GOLD]: 8 homing front + 3 rear golden lances with huge starburst splash.",

            (WeaponKind::OrbitBlades, 1) => "Spawns 2 spinning cyan tetrahedrons orbiting around you.",
            (WeaponKind::OrbitBlades, 2) => "+1 blade (3 total) and faster orbital rotation.",
            (WeaponKind::OrbitBlades, 3) => "+1 blade (4 total), wider orbit radius, higher damage.",
            (WeaponKind::OrbitBlades, 4) => "+1 blade (5 total) and blazing spin velocity.",
            (WeaponKind::OrbitBlades, 5) => "OVERDRIVE [VIOLET]: Morphs into 6 larger violet octa-sawblades that slice 30% faster.",
            (WeaponKind::OrbitBlades, 6) => "Expanded violet orbit ring with higher sawblade velocity & damage.",
            (WeaponKind::OrbitBlades, 7) => "+1 violet sawblade (7 total) and stronger knockback.",
            (WeaponKind::OrbitBlades, 8) => "8 rapid-slicing violet sawblades tearing through packs.",
            (WeaponKind::OrbitBlades, _) => "APEX [SOLAR GOLD]: Dual counter-spinning rings of 12 golden star-poly blades.",

            (WeaponKind::PlasmaNova, 1) => "Emits an expanding cyan torus shockwave knocking enemies back.",
            (WeaponKind::PlasmaNova, 2) => "+17% blast radius and stronger shockwave damage.",
            (WeaponKind::PlasmaNova, 3) => "Faster recharge, wider reach, and heavier radial knockback.",
            (WeaponKind::PlasmaNova, 4) => "Massive arena shockwave with boosted pulse damage.",
            (WeaponKind::PlasmaNova, 5) => "OVERDRIVE [VIOLET]: Fires twin staggered violet shockwaves (double-hit echo pulse).",
            (WeaponKind::PlasmaNova, 6) => "Wider double-echo violet rings and faster cooldown.",
            (WeaponKind::PlasmaNova, 7) => "Expanded 14.8m violet shockwaves with higher wave damage.",
            (WeaponKind::PlasmaNova, 8) => "Rapid twin violet shockwaves crushing surrounding hordes.",
            (WeaponKind::PlasmaNova, _) => "APEX [SOLAR GOLD]: Colossal triple-cascade golden supernova rings across the arena.",

            (WeaponKind::ArcLightning, 1) => "Strikes random nearby foes with chaining cyan lightning.",
            (WeaponKind::ArcLightning, 2) => "+1 strike target (2 total) and +1 chain bounce.",
            (WeaponKind::ArcLightning, 3) => "+1 chain bounce (3 total), faster cooldown, higher damage.",
            (WeaponKind::ArcLightning, 4) => "3 lightning strikes per volley with boosted arc damage.",
            (WeaponKind::ArcLightning, 5) => "OVERDRIVE [VIOLET]: 4 violet thunderbolts detonating AoE shock rings on impact.",
            (WeaponKind::ArcLightning, 6) => "+1 chain bounce (5 total) and larger thunderclap blasts.",
            (WeaponKind::ArcLightning, 7) => "5 violet storm strikes with faster tempest recharge.",
            (WeaponKind::ArcLightning, 8) => "6 strikes, 6 bounces, and devastating storm voltage.",
            (WeaponKind::ArcLightning, _) => "APEX [SOLAR GOLD]: 8 triple-strand golden sky pillars triggering shockwaves on EVERY bounce.",

            (WeaponKind::SeekingShards, 1) => "Launches homing cyan cone missiles with splash detonation.",
            (WeaponKind::SeekingShards, 2) => "+1 missile per salvo (2 total) and wider splash radius.",
            (WeaponKind::SeekingShards, 3) => "3 homing missiles with sharper tracking and higher damage.",
            (WeaponKind::SeekingShards, 4) => "4-missile salvo with faster reload and larger blast.",
            (WeaponKind::SeekingShards, 5) => "OVERDRIVE [VIOLET]: 5 enlarged violet warheads with 2 pierce (detonate twice!).",
            (WeaponKind::SeekingShards, 6) => "6 violet piercing warheads with expanded blast radius.",
            (WeaponKind::SeekingShards, 7) => "Faster salvo cycle and high-yield explosive warheads.",
            (WeaponKind::SeekingShards, 8) => "7 warheads with 3 pierce ripping through heavy formations.",
            (WeaponKind::SeekingShards, _) => "APEX [SOLAR GOLD]: 8 golden cluster warheads that split into homing mini-bomblets.",

            (WeaponKind::LaserBeam, 1) => "Fires a piercing cyan cylinder beam through enemy lines.",
            (WeaponKind::LaserBeam, 2) => "Dual opposing beams and stronger beam damage.",
            (WeaponKind::LaserBeam, 3) => "Thicker beam core, faster recharge, higher damage.",
            (WeaponKind::LaserBeam, 4) => "Tri-beam prism sweep carving through dense packs.",
            (WeaponKind::LaserBeam, 5) => "OVERDRIVE [VIOLET]: 4 thick cored violet cross-prism rays with extended 32m reach.",
            (WeaponKind::LaserBeam, 6) => "Wider violet prism cores with faster charge cycle.",
            (WeaponKind::LaserBeam, 7) => "5-way violet star-prism barrage melting swarms.",
            (WeaponKind::LaserBeam, 8) => "6-way hex-prism sweep with surging beam intensity.",
            (WeaponKind::LaserBeam, _) => "APEX [SOLAR GOLD]: 8 full-arena white-gold hyperbeams + radial solar blast ring.",
        }
    }
}

#[derive(Debug, Clone)]
pub struct WeaponSlot {
    pub kind: WeaponKind,
    pub level: u32,
    pub cooldown: f32,
}

impl WeaponSlot {
    pub fn new(kind: WeaponKind) -> Self {
        Self {
            kind,
            level: 1,
            cooldown: 0.2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PassiveKind {
    Overclock,
    Thrusters,
    MagnetField,
    NanoArmor,
    PowerCore,
}

impl PassiveKind {
    pub const ALL: [PassiveKind; 5] = [
        PassiveKind::Overclock,
        PassiveKind::Thrusters,
        PassiveKind::MagnetField,
        PassiveKind::NanoArmor,
        PassiveKind::PowerCore,
    ];

    pub const MAX_LEVEL: u32 = 5;

    pub fn name(self) -> &'static str {
        match self {
            PassiveKind::Overclock => "OVERCLOCK",
            PassiveKind::Thrusters => "THRUSTERS",
            PassiveKind::MagnetField => "MAGNET FIELD",
            PassiveKind::NanoArmor => "NANO ARMOR",
            PassiveKind::PowerCore => "POWER CORE",
        }
    }

    pub fn color(self) -> Color {
        match self {
            PassiveKind::Overclock => Color::srgb(1.0, 0.82, 0.22),
            PassiveKind::Thrusters => Color::srgb(1.0, 0.56, 0.18),
            PassiveKind::MagnetField => Color::srgb(0.78, 0.50, 1.0),
            PassiveKind::NanoArmor => Color::srgb(0.28, 0.95, 0.56),
            PassiveKind::PowerCore => Color::srgb(1.0, 0.36, 0.48),
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PassiveKind::Overclock => "Reduces all weapon cooldowns by 12%.",
            PassiveKind::Thrusters => "Increases movement speed by +14% and dash recharge.",
            PassiveKind::MagnetField => "Expands XP & pickup magnet radius by +35%.",
            PassiveKind::NanoArmor => "+25 Max HP and immediately restores 35 HP.",
            PassiveKind::PowerCore => "Boosts all weapon damage by +12%.",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PassiveSlot {
    pub kind: PassiveKind,
    pub level: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeKind {
    Weapon(WeaponKind),
    Passive(PassiveKind),
    HealBurst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    SwarmCube,
    DartPyramid,
    SpinnerOcta,
    TankCylinder,
    SplitterCapsule,
    ShooterTorus,
    // 5-tier escalating boss progression
    BossWarden,      // Tier I   (03:00) - Armored Vanguard Monolith
    BossLancer,      // Tier II  (06:00) - High-speed Tri-Fin Hunter
    BossHarbinger,   // Tier III (09:00) - Ringed Prism Summoner
    BossCitadel,     // Tier IV  (12:00) - Dual-Ring Siege Fortress
    BossDreadnought, // Tier V   (15:00) - Triple-Ring Apex Dreadnought
}

impl EnemyKind {
    pub const BOSS_PROGRESSION: [EnemyKind; 5] = [
        EnemyKind::BossWarden,
        EnemyKind::BossLancer,
        EnemyKind::BossHarbinger,
        EnemyKind::BossCitadel,
        EnemyKind::BossDreadnought,
    ];

    pub fn boss_for_spawn_index(index: u32) -> (EnemyKind, u32) {
        let tier_idx = (index as usize) % Self::BOSS_PROGRESSION.len();
        let cycle = (index / Self::BOSS_PROGRESSION.len() as u32) + 1;
        (Self::BOSS_PROGRESSION[tier_idx], cycle)
    }

    pub fn is_boss(self) -> bool {
        matches!(
            self,
            EnemyKind::BossWarden
                | EnemyKind::BossLancer
                | EnemyKind::BossHarbinger
                | EnemyKind::BossCitadel
                | EnemyKind::BossDreadnought
        )
    }

    pub fn boss_tier(self) -> u32 {
        match self {
            EnemyKind::BossWarden => 1,
            EnemyKind::BossLancer => 2,
            EnemyKind::BossHarbinger => 3,
            EnemyKind::BossCitadel => 4,
            EnemyKind::BossDreadnought => 5,
            _ => 0,
        }
    }

    pub fn boss_title(self) -> &'static str {
        match self {
            EnemyKind::BossWarden => "TIER I // WARDEN MONOLITH",
            EnemyKind::BossLancer => "TIER II // APEX LANCER",
            EnemyKind::BossHarbinger => "TIER III // PRISM HARBINGER",
            EnemyKind::BossCitadel => "TIER IV // CRUCIBLE CITADEL",
            EnemyKind::BossDreadnought => "APEX // OMEGA DREADNOUGHT",
            _ => "HOSTILE",
        }
    }

    pub fn boss_short_name(self) -> &'static str {
        match self {
            EnemyKind::BossWarden => "WARDEN",
            EnemyKind::BossLancer => "LANCER",
            EnemyKind::BossHarbinger => "HARBINGER",
            EnemyKind::BossCitadel => "CITADEL",
            EnemyKind::BossDreadnought => "DREADNOUGHT",
            _ => "BOSS",
        }
    }

    pub fn boss_color(self) -> Color {
        match self {
            EnemyKind::BossWarden => Color::srgb(1.0, 0.28, 0.84),
            EnemyKind::BossLancer => Color::srgb(1.0, 0.56, 0.14),
            EnemyKind::BossHarbinger => Color::srgb(0.72, 0.34, 1.0),
            EnemyKind::BossCitadel => Color::srgb(1.0, 0.20, 0.34),
            EnemyKind::BossDreadnought => Color::srgb(1.0, 0.82, 0.22),
            _ => Color::srgb(1.0, 0.20, 0.34),
        }
    }

    pub fn boss_kb_scale(self) -> f32 {
        match self {
            EnemyKind::BossWarden => 0.14,
            EnemyKind::BossLancer => 0.12,
            EnemyKind::BossHarbinger => 0.10,
            EnemyKind::BossCitadel => 0.05,
            EnemyKind::BossDreadnought => 0.04,
            EnemyKind::TankCylinder => 0.45,
            _ => 1.0,
        }
    }
}

#[derive(Component)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub damage: f32,
    pub radius: f32,
    pub xp_value: f32,
    pub knockback: Vec2,
    pub hit_flash: f32,
    pub base_scale: f32,
    pub ai_timer: f32,
    pub shoot_timer: f32,
    pub orbit_phase: f32,
    pub orbit_hit_cooldown: f32,
    pub base_material: Handle<StandardMaterial>,
    pub spin_axis: Vec3,
    pub spin_speed: f32,
    pub hover_y: f32,
    pub boss_cycle: u32,
}

#[derive(Component)]
pub struct BossRing {
    pub speed: f32,
    pub axis: Vec3,
}

#[derive(Component)]
pub struct PlayerProjectile {
    pub velocity: Vec2,
    pub damage: f32,
    pub radius: f32,
    pub lifetime: f32,
    pub pierce: u32,
    pub hit_entities: Vec<Entity>,
    pub homing: bool,
    pub splash_radius: f32,
    pub turn_rate: f32,
    pub tier: u8,
    pub cluster_splits: u8,
    pub is_cone_mesh: bool,
}

#[derive(Component)]
pub struct EnemyProjectile {
    pub velocity: Vec2,
    pub damage: f32,
    pub radius: f32,
    pub lifetime: f32,
}

#[derive(Component)]
pub struct OrbitBlade {
    pub index: u32,
    pub total: u32,
    pub damage: f32,
    pub orbit_radius: f32,
    pub hit_radius: f32,
    pub tier: u8,
    pub spin_dir: f32,
    pub hit_cooldown: f32,
}

#[derive(Component)]
pub struct PlasmaNovaWave {
    pub current_radius: f32,
    pub max_radius: f32,
    pub expand_speed: f32,
    pub damage: f32,
    pub knockback: f32,
    pub hit_entities: Vec<Entity>,
    pub delay: f32,
    pub y_scale: f32,
}

#[derive(Component)]
pub struct LightningBoltVisual {
    pub points: Vec<Vec3>,
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub tier: u8,
}

#[derive(Component)]
pub struct LaserBeamVisual {
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub base_thickness: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickupKind {
    XpSmall,
    XpMedium,
    XpLarge,
    HealthCross,
    MagnetOrb,
    NovaBomb,
}

#[derive(Component)]
pub struct Pickup {
    pub kind: PickupKind,
    pub value: f32,
    pub magnetized: bool,
    pub bob_phase: f32,
    pub age: f32,
}

#[derive(Component)]
pub struct Particle {
    pub velocity: Vec3,
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub initial_scale: f32,
    pub spin: Vec3,
    pub gravity: f32,
}

#[derive(Component)]
pub struct DashGhost {
    pub lifetime: f32,
    pub max_lifetime: f32,
}

#[derive(Component)]
pub struct ShockRingVisual {
    pub start_radius: f32,
    pub end_radius: f32,
    pub lifetime: f32,
    pub max_lifetime: f32,
}

#[derive(Component)]
pub struct ArenaFloor;

pub const BOSS_SPAWN_INTERVAL_SECS: f32 = 180.0;

#[derive(Resource)]
pub struct RunData {
    pub elapsed: f32,
    pub kills: u32,
    pub level: u32,
    pub xp: f32,
    pub xp_to_next: f32,
    pub xp_combo: u32,
    pub xp_combo_timer: f32,
    pub next_boss_time: f32,
    pub bosses_spawned: u32,
    pub bosses_defeated: u32,
    pub wave_index: u32,
    pub surge_timer: f32,
    pub spawn_accumulator: f32,
    pub spawn_front_angle: f32,
    pub spawn_front_timer: f32,
    pub recent_kills: u32,
    pub recent_kills_timer: f32,
    pub spawn_breather_timer: f32,
    pub map_pickup_timer: f32,
    pub screen_shake: f32,
    pub upgrade_choices: Vec<UpgradeKind>,
    pub best_time: f32,
    pub best_kills: u32,
    pub best_level: u32,
    pub best_bosses: u32,
    pub banner: Option<(String, Color, f32)>,
    pub orbit_angle: f32,
}

impl Default for RunData {
    fn default() -> Self {
        Self {
            elapsed: 0.0,
            kills: 0,
            level: 1,
            xp: 0.0,
            xp_to_next: 12.0,
            xp_combo: 0,
            xp_combo_timer: 0.0,
            next_boss_time: BOSS_SPAWN_INTERVAL_SECS,
            bosses_spawned: 0,
            bosses_defeated: 0,
            wave_index: 0,
            surge_timer: 16.0,
            spawn_accumulator: 0.0,
            spawn_front_angle: 0.0,
            spawn_front_timer: 8.5,
            recent_kills: 0,
            recent_kills_timer: 0.0,
            spawn_breather_timer: 0.0,
            map_pickup_timer: 32.0,
            screen_shake: 0.0,
            upgrade_choices: Vec::new(),
            best_time: 0.0,
            best_kills: 0,
            best_level: 0,
            best_bosses: 0,
            banner: None,
            orbit_angle: 0.0,
        }
    }
}

impl RunData {
    pub fn reset_for_new_run(&mut self) {
        let best_time = self.best_time;
        let best_kills = self.best_kills;
        let best_level = self.best_level;
        let best_bosses = self.best_bosses;
        *self = Self::default();
        self.best_time = best_time;
        self.best_kills = best_kills;
        self.best_level = best_level;
        self.best_bosses = best_bosses;
    }

    pub fn trigger_banner(&mut self, text: impl Into<String>, color: Color, duration: f32) {
        self.banner = Some((text.into(), color, duration));
    }
}

#[derive(Event, Debug, Clone, Copy)]
pub enum SfxEvent {
    PulseFire,
    ShardFire,
    Lightning,
    NovaBoom,
    LaserFire,
    EnemyHit,
    EnemyDie,
    XpPickup { combo: u32 },
    LevelUp,
    PlayerHurt,
    Dash,
    BossSpawn,
    PickupSpecial,
    UiFocus,
    UiConfirm,
}

#[derive(Event, Debug, Clone, Copy)]
pub struct StartNewRunEvent;

#[derive(Event, Debug, Clone, Copy)]
pub struct ReturnToTitleEvent;

#[derive(Event, Debug, Clone, Copy)]
pub struct SelectUpgradeEvent(pub usize);

#[derive(Event, Debug, Clone)]
pub struct SpawnExplosionEvent {
    pub pos: Vec3,
    pub color_idx: usize,
    pub count: u32,
    pub speed: f32,
    pub scale: f32,
}
