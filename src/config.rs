pub const TILE_SIZE: i32 = 17;
pub const MAP_COLS: i32 = 51;
pub const MAP_ROWS: i32 = 31;
#[allow(dead_code)]
pub const GAME_AREA_WIDTH: i32 = 833;
pub const GAME_AREA_HEIGHT: i32 = 493;
pub const CANVAS_WIDTH: i32 = 833;
pub const CANVAS_HEIGHT: i32 = 607;
#[allow(dead_code)]
pub const HUD_Y: i32 = GAME_AREA_HEIGHT;
pub const GAME_FPS: f32 = 30.0;

pub const TILE_EMPTY: u8 = 0;
pub const TILE_OBSTACLE: u8 = 1;
pub const TILE_SPAWN: u8 = 2;
pub const TILE_BASE: u8 = 3;
pub const TILE_WALL: u8 = 4;
pub const TILE_TOWER: u8 = 5;

// ---------- Game Stats ----------
pub const BASE_INITIAL_HIT_POINTS: f32 = 10.0;
pub const CREEP_INITIAL_HIT_POINTS: f32 = 100.0;
pub const INIT_HP_WAVE_INCREASE: f32 = 15.0;
pub const HP_WAVE_INCREASE_MULTIPLIER: f32 = 1.045;
pub const INIT_SPAWN_COUNT: f32 = 2.0;
pub const MAX_SPAWN_COUNT: f32 = 6.0;
pub const SPAWN_WAVE_MULTIPLIER: f32 = 1.025;
pub const CREEP_INSERT_INTERVAL: f32 = 1000.0;
pub const TIME_UNTIL_FIRST_WAVE: f32 = 10000.0;
pub const WAVE_WAIT_TIME: f32 = 5000.0;
pub const INITIAL_CASH: f32 = 1000.0;
pub const INIT_CASH_PER_KILL: f32 = 30.0;
#[allow(dead_code)]
pub const CASH_WAVE_INCREASE: f32 = 1.0;
pub const CASH_VALUE_MULTIPLIER: f32 = 0.5;
pub const INIT_KILL_POINTS: f32 = 10.0;
pub const KILL_WAVE_INCREASE: f32 = 1.0;

// ---------- Targeting ----------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetLayer {
    Ground,
    Air,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectileType {
    Projectile,
    Beam,
    Bomb,
}

// ---------- Tower Level ----------
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TowerLevelDef {
    pub name: &'static str,
    pub cost: i32,
    pub range: f32,
    pub reload_time: f32, // ms
    pub damage: f32,
    pub is_direct: bool,
    pub splash_radius: f32,
    pub targeting: TargetLayer,
    pub skin_name: &'static str,
    pub shots_per_salvo: u32,
    pub angle_spread: f32,
    pub critical_chance: f32,
    pub slow_ratio: f32,
    pub slow_duration: f32,
    pub is_beam: bool,
    pub beam_length: f32,
    pub is_flame: bool,
    pub tracking: bool,
    pub explode_on_first_impact: bool,
    pub active_damage_check: bool,
    pub falloff: bool,
    pub velocity: f32,
}

impl Default for TowerLevelDef {
    fn default() -> Self {
        Self {
            name: "",
            cost: 0,
            range: 0.0,
            reload_time: 0.0,
            damage: 0.0,
            is_direct: false,
            splash_radius: 0.0,
            targeting: TargetLayer::Ground,
            skin_name: "",
            shots_per_salvo: 1,
            angle_spread: 0.0,
            critical_chance: 0.0,
            slow_ratio: 0.0,
            slow_duration: 0.0,
            is_beam: false,
            beam_length: 0.0,
            is_flame: false,
            tracking: false,
            explode_on_first_impact: false,
            active_damage_check: false,
            falloff: false,
            velocity: 12.0,
        }
    }
}

// ---------- Tower Def ----------
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct TowerDef {
    pub key: &'static str,
    pub name: &'static str,
    pub hotkey: &'static str,
    pub levels: Vec<TowerLevelDef>,
    pub projectile_type: ProjectileType,
    pub color: [f32; 3],
    pub description: &'static str,
    pub turret_length: f32,
    pub icon_key: &'static str,
}

fn hex_to_rgb(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 0xFF) as f32 / 255.0,
        ((hex >> 8) & 0xFF) as f32 / 255.0,
        (hex & 0xFF) as f32 / 255.0,
    ]
}

pub fn tower_defs() -> Vec<TowerDef> {
    vec![
        // 0: Machine Gun
        TowerDef {
            key: "machinegun", name: "Machine Gun", hotkey: "1",
            color: hex_to_rgb(0x6699cc), description: "Fast firing. Hits air & ground.",
            projectile_type: ProjectileType::Projectile, turret_length: 17.0, icon_key: "icon_machinegun",
            levels: vec![
                TowerLevelDef { name: "machine gun I", cost: 250, range: 165.0, reload_time: 500.0, damage: 24.0, is_direct: true, targeting: TargetLayer::All, tracking: true, velocity: 12.0, skin_name: "MachineGunTower", ..Default::default() },
                TowerLevelDef { name: "machine gun II", cost: 200, range: 170.0, reload_time: 500.0, damage: 48.0, is_direct: true, targeting: TargetLayer::All, tracking: true, velocity: 12.0, skin_name: "MachineGunTower_2", ..Default::default() },
                TowerLevelDef { name: "machine gun III", cost: 400, range: 175.0, reload_time: 500.0, damage: 96.0, is_direct: true, targeting: TargetLayer::All, tracking: true, velocity: 12.0, skin_name: "MachineGunTower_3", ..Default::default() },
                TowerLevelDef { name: "machine gun IV", cost: 800, range: 180.0, reload_time: 500.0, damage: 192.0, is_direct: true, targeting: TargetLayer::All, tracking: true, velocity: 12.0, skin_name: "MachineGunTower_4", ..Default::default() },
                TowerLevelDef { name: "vulcan cannon", cost: 800, range: 210.0, reload_time: 250.0, damage: 288.0, is_direct: true, targeting: TargetLayer::All, tracking: true, velocity: 12.0, critical_chance: 0.1, skin_name: "MachineGunTower_5", ..Default::default() },
            ],
        },
        // 1: Cannon
        TowerDef {
            key: "cannon", name: "Cannon", hotkey: "2",
            color: hex_to_rgb(0x888866), description: "Splash damage. Ground only.",
            projectile_type: ProjectileType::Projectile, turret_length: 17.0, icon_key: "icon_cannon",
            levels: vec![
                TowerLevelDef { name: "cannon I", cost: 400, range: 180.0, reload_time: 2000.0, damage: 180.0, splash_radius: 50.0, targeting: TargetLayer::Ground, tracking: true, falloff: true, velocity: 10.0, skin_name: "CannonTower", ..Default::default() },
                TowerLevelDef { name: "cannon II", cost: 320, range: 185.0, reload_time: 2000.0, damage: 360.0, splash_radius: 50.0, targeting: TargetLayer::Ground, tracking: true, falloff: true, velocity: 10.0, skin_name: "CannonTower_2", ..Default::default() },
                TowerLevelDef { name: "cannon III", cost: 640, range: 190.0, reload_time: 2000.0, damage: 720.0, splash_radius: 50.0, targeting: TargetLayer::Ground, tracking: true, falloff: true, velocity: 10.0, skin_name: "CannonTower_3", ..Default::default() },
                TowerLevelDef { name: "cannon IV", cost: 1280, range: 195.0, reload_time: 2000.0, damage: 1440.0, splash_radius: 50.0, targeting: TargetLayer::Ground, tracking: true, falloff: true, velocity: 10.0, skin_name: "CannonTower_4", ..Default::default() },
                TowerLevelDef { name: "auto cannon", cost: 1280, range: 220.0, reload_time: 1000.0, damage: 1920.0, splash_radius: 50.0, targeting: TargetLayer::Ground, tracking: true, falloff: true, velocity: 10.0, critical_chance: 0.25, skin_name: "CannonTower_5", ..Default::default() },
            ],
        },
        // 2: Missile
        TowerDef {
            key: "missile", name: "Missile Turret", hotkey: "3",
            color: hex_to_rgb(0xff4444), description: "Long range air defense.",
            projectile_type: ProjectileType::Projectile, turret_length: 17.0, icon_key: "icon_missile",
            levels: vec![
                TowerLevelDef { name: "missile turret I", cost: 300, range: 270.0, reload_time: 2000.0, damage: 270.0, splash_radius: 40.0, targeting: TargetLayer::Air, tracking: true, velocity: 6.0, skin_name: "MissileTower", ..Default::default() },
                TowerLevelDef { name: "missile turret II", cost: 240, range: 275.0, reload_time: 2000.0, damage: 540.0, splash_radius: 40.0, targeting: TargetLayer::Air, tracking: true, velocity: 6.0, skin_name: "MissileTower_2", ..Default::default() },
                TowerLevelDef { name: "missile turret III", cost: 480, range: 280.0, reload_time: 2000.0, damage: 1080.0, splash_radius: 40.0, targeting: TargetLayer::Air, tracking: true, velocity: 6.0, skin_name: "MissileTower_3", ..Default::default() },
                TowerLevelDef { name: "missile turret IV", cost: 960, range: 285.0, reload_time: 2000.0, damage: 2160.0, splash_radius: 40.0, targeting: TargetLayer::Air, tracking: true, velocity: 6.0, skin_name: "MissileTower_4", ..Default::default() },
                TowerLevelDef { name: "L.R missile", cost: 960, range: 450.0, reload_time: 2000.0, damage: 3240.0, splash_radius: 40.0, targeting: TargetLayer::Air, tracking: true, velocity: 6.0, critical_chance: 0.25, skin_name: "MissileTower_5", ..Default::default() },
            ],
        },
        // 3: Flak
        TowerDef {
            key: "flak", name: "Flak Cannon", hotkey: "4",
            color: hex_to_rgb(0xaaaa44), description: "Fast air defense with splash.",
            projectile_type: ProjectileType::Projectile, turret_length: 17.0, icon_key: "icon_flak",
            levels: vec![
                TowerLevelDef { name: "flak cannon I", cost: 400, range: 180.0, reload_time: 1000.0, damage: 75.0, splash_radius: 40.0, targeting: TargetLayer::Air, shots_per_salvo: 4, angle_spread: 0.1, explode_on_first_impact: true, falloff: true, velocity: 10.0, skin_name: "FlakTower", ..Default::default() },
                TowerLevelDef { name: "flak cannon II", cost: 320, range: 185.0, reload_time: 1000.0, damage: 150.0, splash_radius: 40.0, targeting: TargetLayer::Air, shots_per_salvo: 4, angle_spread: 0.1, explode_on_first_impact: true, falloff: true, velocity: 10.0, skin_name: "FlakTower_2", ..Default::default() },
                TowerLevelDef { name: "flak cannon III", cost: 640, range: 190.0, reload_time: 1000.0, damage: 300.0, splash_radius: 40.0, targeting: TargetLayer::Air, shots_per_salvo: 4, angle_spread: 0.1, explode_on_first_impact: true, falloff: true, velocity: 10.0, skin_name: "FlakTower_3", ..Default::default() },
                TowerLevelDef { name: "flak cannon IV", cost: 1280, range: 195.0, reload_time: 1000.0, damage: 600.0, splash_radius: 40.0, targeting: TargetLayer::Air, shots_per_salvo: 4, angle_spread: 0.1, explode_on_first_impact: true, falloff: true, velocity: 10.0, skin_name: "FlakTower_4", ..Default::default() },
                TowerLevelDef { name: "heavy flak", cost: 1280, range: 215.0, reload_time: 1000.0, damage: 900.0, splash_radius: 40.0, targeting: TargetLayer::Air, shots_per_salvo: 6, angle_spread: 0.15, explode_on_first_impact: true, falloff: true, velocity: 10.0, critical_chance: 0.25, skin_name: "FlakTower_5", ..Default::default() },
            ],
        },
        // 4: Flame
        TowerDef {
            key: "flame", name: "Flame Thrower", hotkey: "5",
            color: hex_to_rgb(0xff6622), description: "Continuous ground damage.",
            projectile_type: ProjectileType::Projectile, turret_length: 17.0, icon_key: "icon_flame",
            levels: vec![
                TowerLevelDef { name: "flame thrower I", cost: 600, range: 120.0, reload_time: 150.0, damage: 4.0, splash_radius: 25.0, targeting: TargetLayer::Ground, is_flame: true, active_damage_check: true, falloff: true, velocity: 3.0, skin_name: "FireTower", ..Default::default() },
                TowerLevelDef { name: "flame thrower II", cost: 480, range: 125.0, reload_time: 150.0, damage: 8.0, splash_radius: 25.0, targeting: TargetLayer::Ground, is_flame: true, active_damage_check: true, falloff: true, velocity: 3.0, skin_name: "FireTower_2", ..Default::default() },
                TowerLevelDef { name: "flame thrower III", cost: 960, range: 130.0, reload_time: 150.0, damage: 16.0, splash_radius: 25.0, targeting: TargetLayer::Ground, is_flame: true, active_damage_check: true, falloff: true, velocity: 3.0, skin_name: "FireTower_3", ..Default::default() },
                TowerLevelDef { name: "flame thrower IV", cost: 1920, range: 135.0, reload_time: 150.0, damage: 32.0, splash_radius: 25.0, targeting: TargetLayer::Ground, is_flame: true, active_damage_check: true, falloff: true, velocity: 3.0, skin_name: "FireTower_4", ..Default::default() },
                TowerLevelDef { name: "heavy flame", cost: 1920, range: 140.0, reload_time: 100.0, damage: 64.0, splash_radius: 40.0, targeting: TargetLayer::Ground, is_flame: true, active_damage_check: true, falloff: true, velocity: 3.0, critical_chance: 0.05, skin_name: "FireTower_5", ..Default::default() },
            ],
        },
        // 5: Pulse
        TowerDef {
            key: "pulse", name: "Pulse Emitter", hotkey: "6",
            color: hex_to_rgb(0x44ffcc), description: "Area pulse. Hits all.",
            projectile_type: ProjectileType::Bomb, turret_length: 0.0, icon_key: "icon_shock",
            levels: vec![
                TowerLevelDef { name: "pulse emitter I", cost: 1000, range: 55.0, reload_time: 6000.0, damage: 750.0, splash_radius: 85.0, targeting: TargetLayer::All, skin_name: "ShockTower", ..Default::default() },
                TowerLevelDef { name: "pulse emitter II", cost: 800, range: 60.0, reload_time: 6000.0, damage: 1500.0, splash_radius: 90.0, targeting: TargetLayer::All, skin_name: "ShockTower_2", ..Default::default() },
                TowerLevelDef { name: "pulse emitter III", cost: 1600, range: 65.0, reload_time: 6000.0, damage: 3000.0, splash_radius: 95.0, targeting: TargetLayer::All, skin_name: "ShockTower_3", ..Default::default() },
                TowerLevelDef { name: "pulse emitter IV", cost: 3200, range: 70.0, reload_time: 6000.0, damage: 6000.0, splash_radius: 100.0, targeting: TargetLayer::All, skin_name: "ShockTower_4", ..Default::default() },
                TowerLevelDef { name: "shockwave", cost: 3200, range: 90.0, reload_time: 6000.0, damage: 9000.0, splash_radius: 120.0, targeting: TargetLayer::Ground, slow_ratio: 0.25, slow_duration: 5000.0, skin_name: "ShockTower_ground", ..Default::default() },
            ],
        },
        // 6: Laser
        TowerDef {
            key: "laser", name: "Laser Cannon", hotkey: "7",
            color: hex_to_rgb(0x00ccff), description: "Beam damage. Ground.",
            projectile_type: ProjectileType::Beam, turret_length: 20.0, icon_key: "icon_laser",
            levels: vec![
                TowerLevelDef { name: "laser cannon I", cost: 1000, range: 400.0, reload_time: 4000.0, damage: 500.0, is_direct: true, targeting: TargetLayer::Ground, is_beam: true, beam_length: 400.0, skin_name: "LaserTower", ..Default::default() },
                TowerLevelDef { name: "laser cannon II", cost: 800, range: 410.0, reload_time: 4000.0, damage: 1000.0, is_direct: true, targeting: TargetLayer::Ground, is_beam: true, beam_length: 410.0, skin_name: "LaserTower_2", ..Default::default() },
                TowerLevelDef { name: "laser cannon III", cost: 1600, range: 420.0, reload_time: 4000.0, damage: 2000.0, is_direct: true, targeting: TargetLayer::Ground, is_beam: true, beam_length: 420.0, skin_name: "LaserTower_3", ..Default::default() },
                TowerLevelDef { name: "laser cannon IV", cost: 3200, range: 430.0, reload_time: 4000.0, damage: 4000.0, is_direct: true, targeting: TargetLayer::Ground, is_beam: true, beam_length: 430.0, skin_name: "LaserTower_4", ..Default::default() },
                TowerLevelDef { name: "heavy laser", cost: 3200, range: 600.0, reload_time: 4000.0, damage: 10000.0, is_direct: true, targeting: TargetLayer::Ground, is_beam: true, beam_length: 600.0, skin_name: "LaserTower_5", ..Default::default() },
            ],
        },
        // 7: Artillery
        TowerDef {
            key: "artillery", name: "Heavy Cannon", hotkey: "8",
            color: hex_to_rgb(0x666666), description: "Massive splash. Ground.",
            projectile_type: ProjectileType::Projectile, turret_length: 17.0, icon_key: "icon_artillery",
            levels: vec![
                TowerLevelDef { name: "heavy cannon I", cost: 1000, range: 300.0, reload_time: 6000.0, damage: 1200.0, splash_radius: 80.0, targeting: TargetLayer::Ground, falloff: true, velocity: 8.0, skin_name: "ArtilleryTower", ..Default::default() },
                TowerLevelDef { name: "heavy cannon II", cost: 800, range: 310.0, reload_time: 6000.0, damage: 2400.0, splash_radius: 80.0, targeting: TargetLayer::Ground, falloff: true, velocity: 8.0, skin_name: "ArtilleryTower_2", ..Default::default() },
                TowerLevelDef { name: "heavy cannon III", cost: 1600, range: 320.0, reload_time: 6000.0, damage: 4800.0, splash_radius: 80.0, targeting: TargetLayer::Ground, falloff: true, velocity: 8.0, skin_name: "ArtilleryTower_3", ..Default::default() },
                TowerLevelDef { name: "heavy cannon IV", cost: 3200, range: 330.0, reload_time: 6000.0, damage: 9600.0, splash_radius: 80.0, targeting: TargetLayer::Ground, falloff: true, velocity: 8.0, skin_name: "ArtilleryTower_4", ..Default::default() },
                TowerLevelDef { name: "heavy artillery", cost: 3200, range: 360.0, reload_time: 6000.0, damage: 19200.0, splash_radius: 120.0, targeting: TargetLayer::Ground, falloff: true, velocity: 8.0, critical_chance: 0.5, skin_name: "ArtilleryTower_5", ..Default::default() },
            ],
        },
        // 8: Plasma
        TowerDef {
            key: "plasma", name: "Plasma Cannon", hotkey: "9",
            color: hex_to_rgb(0xcc44ff), description: "Fast, powerful. All targets.",
            projectile_type: ProjectileType::Projectile, turret_length: 17.0, icon_key: "icon_plasma",
            levels: vec![
                TowerLevelDef { name: "plasma cannon I", cost: 1000, range: 180.0, reload_time: 500.0, damage: 120.0, is_direct: true, targeting: TargetLayer::All, tracking: true, velocity: 12.0, skin_name: "PlasmaTower", ..Default::default() },
                TowerLevelDef { name: "plasma cannon II", cost: 800, range: 185.0, reload_time: 500.0, damage: 240.0, is_direct: true, targeting: TargetLayer::All, tracking: true, velocity: 12.0, skin_name: "PlasmaTower_2", ..Default::default() },
                TowerLevelDef { name: "plasma cannon III", cost: 1600, range: 190.0, reload_time: 500.0, damage: 480.0, is_direct: true, targeting: TargetLayer::All, tracking: true, velocity: 12.0, skin_name: "PlasmaTower_3", ..Default::default() },
                TowerLevelDef { name: "plasma cannon IV", cost: 3200, range: 195.0, reload_time: 500.0, damage: 960.0, is_direct: true, targeting: TargetLayer::All, tracking: true, velocity: 12.0, skin_name: "PlasmaTower_4", ..Default::default() },
                TowerLevelDef { name: "heavy plasma", cost: 3200, range: 200.0, reload_time: 500.0, damage: 1920.0, splash_radius: 60.0, targeting: TargetLayer::All, tracking: true, velocity: 12.0, critical_chance: 0.1, skin_name: "PlasmaTower_5", ..Default::default() },
            ],
        },
        // 9: Wall
        TowerDef {
            key: "wall", name: "Wall Block", hotkey: "Q",
            color: hex_to_rgb(0x555555), description: "Blocks enemy pathing.",
            projectile_type: ProjectileType::Projectile, turret_length: 0.0, icon_key: "icon_wall",
            levels: vec![
                TowerLevelDef { name: "wall", cost: 50, skin_name: "wall", targeting: TargetLayer::Ground, ..Default::default() },
            ],
        },
    ]
}

// ---------- Special Weapons ----------
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SpecialWeaponDef {
    pub key: &'static str,
    pub name: &'static str,
    pub cost: i32,
    pub radius: f32,
    pub damage: f32,
    pub color: [f32; 3],
    pub hotkey: &'static str,
    pub description: &'static str,
    pub icon_key: &'static str,
    pub slow_ratio: f32,
    pub slow_duration: f32,
    pub falloff: bool,
}

pub fn special_weapon_defs() -> Vec<SpecialWeaponDef> {
    vec![
        SpecialWeaponDef { key: "bomb", name: "Bomb", cost: 150, radius: 65.0, damage: 10000.0, color: hex_to_rgb(0xff8800), hotkey: "W", description: "High damage, small area.", icon_key: "icon_bomb", slow_ratio: 0.0, slow_duration: 0.0, falloff: true },
        SpecialWeaponDef { key: "emp", name: "E.M.P", cost: 500, radius: 100.0, damage: 0.0, color: hex_to_rgb(0x4488ff), hotkey: "E", description: "Slows 50% for 10s.", icon_key: "icon_emp", slow_ratio: 0.5, slow_duration: 10000.0, falloff: false },
        SpecialWeaponDef { key: "nuke", name: "Nuke", cost: 1000, radius: 200.0, damage: 100000.0, color: hex_to_rgb(0xff0000), hotkey: "R", description: "Massive area attack.", icon_key: "icon_nuke", slow_ratio: 0.0, slow_duration: 0.0, falloff: true },
    ]
}

// ---------- Creep Types ----------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyLayer {
    Ground,
    Air,
}

#[derive(Debug, Clone)]
pub struct CreepTypeDef {
    pub key: &'static str,
    pub name: &'static str,
    pub layer: EnemyLayer,
    pub speed: f32,
    pub hp_multiplier: f32,
    pub spawn_ratio: f32,
    pub is_boss: bool,
    pub bonus_multiplier: f32,
    pub damage_multiplier: f32,
    pub skin_name: &'static str,
}

pub fn creep_type_defs() -> Vec<CreepTypeDef> {
    vec![
        CreepTypeDef { key: "speeder", name: "Land Speeder", layer: EnemyLayer::Ground, speed: 2.0, hp_multiplier: 0.5, spawn_ratio: 1.0, is_boss: false, bonus_multiplier: 1.0, damage_multiplier: 1.0, skin_name: "creep_LandSpeeder" },
        CreepTypeDef { key: "mediumTank", name: "Medium Tank", layer: EnemyLayer::Ground, speed: 1.5, hp_multiplier: 1.0, spawn_ratio: 1.0, is_boss: false, bonus_multiplier: 1.0, damage_multiplier: 1.0, skin_name: "creep_MediumTank" },
        CreepTypeDef { key: "heavyTank", name: "Heavy Tank", layer: EnemyLayer::Ground, speed: 1.0, hp_multiplier: 1.5, spawn_ratio: 1.0, is_boss: false, bonus_multiplier: 1.0, damage_multiplier: 1.0, skin_name: "creep_HeavyTank" },
        CreepTypeDef { key: "lightAir", name: "Air Fighter", layer: EnemyLayer::Air, speed: 2.5, hp_multiplier: 0.25, spawn_ratio: 1.0, is_boss: false, bonus_multiplier: 1.0, damage_multiplier: 1.0, skin_name: "creep_AirFighter" },
        CreepTypeDef { key: "heavyAir", name: "Air Bomber", layer: EnemyLayer::Air, speed: 1.75, hp_multiplier: 0.5, spawn_ratio: 0.5, is_boss: false, bonus_multiplier: 1.0, damage_multiplier: 1.0, skin_name: "creep_AirBomber" },
        CreepTypeDef { key: "speederBoss", name: "Speed Boss", layer: EnemyLayer::Ground, speed: 2.0, hp_multiplier: 2.5, spawn_ratio: 0.0, is_boss: true, bonus_multiplier: 10.0, damage_multiplier: 5.0, skin_name: "creep_LightGroundBoss" },
        CreepTypeDef { key: "mediumTankBoss", name: "Tank Boss", layer: EnemyLayer::Ground, speed: 1.5, hp_multiplier: 5.0, spawn_ratio: 0.0, is_boss: true, bonus_multiplier: 10.0, damage_multiplier: 5.0, skin_name: "creep_MediumGroundBoss" },
        CreepTypeDef { key: "heavyTankBoss", name: "Heavy Boss", layer: EnemyLayer::Ground, speed: 1.0, hp_multiplier: 7.5, spawn_ratio: 0.0, is_boss: true, bonus_multiplier: 10.0, damage_multiplier: 5.0, skin_name: "creep_HeavyGroundBoss" },
        CreepTypeDef { key: "lightAirBoss", name: "Air Boss", layer: EnemyLayer::Air, speed: 2.5, hp_multiplier: 1.25, spawn_ratio: 0.0, is_boss: true, bonus_multiplier: 10.0, damage_multiplier: 5.0, skin_name: "creep_LightAirBoss" },
        CreepTypeDef { key: "heavyAirBoss", name: "Heavy Air Boss", layer: EnemyLayer::Air, speed: 1.75, hp_multiplier: 2.5, spawn_ratio: 0.0, is_boss: true, bonus_multiplier: 10.0, damage_multiplier: 5.0, skin_name: "creep_HeavyAirBoss" },
    ]
}

pub fn get_creep_type(key: &str) -> Option<CreepTypeDef> {
    creep_type_defs().into_iter().find(|c| c.key == key)
}

// ---------- Game Modes ----------
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct GameModeMods {
    pub initial_cash: Option<f32>,
    pub init_cash_per_kill_mult: f32,
    pub cash_wave_increase_mult: f32,
    pub creep_initial_hp_mult: f32,
    pub hp_wave_increase_mult: f32,
    pub speed_mult: f32,
    pub insert_interval_mult: f32,
    pub wait_time_mult: f32,
    pub tower_limit: Option<u32>,
    pub fixed_income: bool,
    pub infinite_cash: bool,
    pub infinite_base_hp: bool,
}

impl Default for GameModeMods {
    fn default() -> Self {
        Self {
            initial_cash: None,
            init_cash_per_kill_mult: 1.0,
            cash_wave_increase_mult: 1.0,
            creep_initial_hp_mult: 1.0,
            hp_wave_increase_mult: 1.0,
            speed_mult: 1.0,
            insert_interval_mult: 1.0,
            wait_time_mult: 1.0,
            tower_limit: None,
            fixed_income: false,
            infinite_cash: false,
            infinite_base_hp: false,
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct GameMode {
    pub key: &'static str,
    pub name: &'static str,
    pub mods: GameModeMods,
    pub description: &'static str,
}

pub fn game_modes() -> Vec<GameMode> {
    vec![
        GameMode { key: "default", name: "Default", mods: GameModeMods::default(), description: "Standard play." },
        GameMode { key: "quick_cash", name: "Quick Cash", mods: GameModeMods { init_cash_per_kill_mult: 1.5, cash_wave_increase_mult: 1.5, ..Default::default() }, description: "1.5x kill rewards." },
        GameMode { key: "cash_5k", name: "5K Start", mods: GameModeMods { initial_cash: Some(5000.0), init_cash_per_kill_mult: 2.0, creep_initial_hp_mult: 10.0, ..Default::default() }, description: "$5K start, 10x enemy HP." },
        GameMode { key: "2x", name: "2x Cash 2x Diff", mods: GameModeMods { init_cash_per_kill_mult: 2.0, cash_wave_increase_mult: 2.0, creep_initial_hp_mult: 2.0, hp_wave_increase_mult: 2.0, ..Default::default() }, description: "2x cash, 2x HP." },
        GameMode { key: "quickPlay", name: "Accelerated", mods: GameModeMods { speed_mult: 2.0, creep_initial_hp_mult: 0.5, insert_interval_mult: 0.5, wait_time_mult: 0.5, ..Default::default() }, description: "2x speed, half HP." },
        GameMode { key: "limit_10", name: "10 Tower Limit", mods: GameModeMods { tower_limit: Some(10), ..Default::default() }, description: "Max 10 towers." },
        GameMode { key: "limit_20", name: "20 Tower Limit", mods: GameModeMods { tower_limit: Some(20), ..Default::default() }, description: "Max 20 towers." },
        GameMode { key: "20k_fixed", name: "20K Fixed", mods: GameModeMods { initial_cash: Some(20000.0), fixed_income: true, ..Default::default() }, description: "$20K, no income." },
        GameMode { key: "50k_fixed", name: "50K Fixed", mods: GameModeMods { initial_cash: Some(50000.0), fixed_income: true, ..Default::default() }, description: "$50K, no income." },
        GameMode { key: "100k_fixed", name: "100K Fixed", mods: GameModeMods { initial_cash: Some(100000.0), fixed_income: true, ..Default::default() }, description: "$100K, no income." },
    ]
}

// ---------- Map Definitions ----------
#[derive(Debug, Clone)]
pub struct WaveDef {
    pub creep_type: &'static str,
    pub time_override: Option<f32>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct LevelDef {
    pub key: &'static str,
    pub name: &'static str,
    pub theme: &'static str,
    pub ground_blocks: Vec<(i32, i32)>,
    pub ground_spawns: Vec<(i32, i32)>,
    pub ground_goals: Vec<(i32, i32)>,
    pub air_blocks: Vec<(i32, i32)>,
    pub air_spawns: Vec<(i32, i32)>,
    pub air_goals: Vec<(i32, i32)>,
    pub intro_waves: Vec<&'static str>,
    pub repeat_waves: Vec<WaveDef>,
}

fn w(t: &'static str) -> WaveDef { WaveDef { creep_type: t, time_override: None } }
fn wt(t: &'static str, ms: f32) -> WaveDef { WaveDef { creep_type: t, time_override: Some(ms) } }

fn col_spawns(col: i32, from_row: i32, to_row: i32) -> Vec<(i32, i32)> {
    (from_row..=to_row).map(|r| (col, r)).collect()
}

fn border_blocks() -> Vec<(i32, i32)> {
    let mut blocks = Vec::new();
    for r in 0..=30 { blocks.push((0, r)); }
    for c in 1..50 { blocks.push((c, 0)); blocks.push((c, 30)); }
    for r in 0..=30 { blocks.push((50, r)); }
    blocks
}

pub fn level_defs() -> Vec<LevelDef> {
    vec![
        // Level 1: Canyon Warfare
        LevelDef {
            key: "level_7", name: "Canyon Warfare", theme: "greenField",
            ground_blocks: vec![(0,0),(0,1),(0,2),(0,3),(0,4),(0,5),(0,6),(0,7),(0,8),(0,9),(0,10),(0,11),(0,12),(0,13),(0,14),(0,15),(0,16),(0,17),(0,18),(0,19),(0,20),(0,21),(0,22),(0,23),(0,24),(0,25),(0,26),(0,27),(0,28),(0,29),(0,30),(1,0),(1,1),(1,2),(1,3),(1,4),(1,5),(1,6),(1,7),(1,8),(1,9),(1,10),(1,11),(1,12),(1,13),(1,14),(1,15),(1,16),(1,17),(1,18),(1,19),(1,20),(1,21),(1,22),(1,23),(1,24),(1,25),(1,26),(1,27),(1,28),(1,29),(1,30),(2,0),(2,1),(2,13),(2,14),(2,28),(2,29),(2,30),(3,0),(3,1),(3,29),(3,30),(4,0),(4,1),(4,19),(4,20),(4,29),(4,30),(5,0),(5,1),(5,12),(5,13),(5,14),(5,19),(5,20),(5,29),(5,30),(6,0),(6,1),(6,12),(6,13),(6,14),(6,29),(6,30),(7,0),(7,1),(7,13),(7,14),(7,29),(7,30),(8,0),(8,1),(8,13),(8,14),(8,29),(8,30),(9,0),(9,1),(9,22),(9,23),(9,24),(9,29),(9,30),(10,0),(10,1),(10,22),(10,23),(10,24),(10,29),(10,30),(11,0),(11,1),(11,29),(11,30),(12,0),(12,1),(12,17),(12,18),(12,28),(12,29),(12,30),(13,0),(13,1),(13,17),(13,18),(13,19),(13,26),(13,27),(13,28),(13,29),(13,30),(14,0),(14,1),(14,17),(14,18),(14,19),(14,26),(14,27),(14,28),(14,29),(14,30),(15,0),(15,1),(15,29),(15,30),(16,0),(16,1),(16,29),(16,30),(17,0),(17,1),(17,29),(17,30),(18,0),(18,1),(18,22),(18,23),(18,24),(18,28),(18,29),(18,30),(19,0),(19,1),(19,22),(19,23),(19,24),(19,28),(19,29),(19,30),(20,0),(20,1),(20,29),(20,30),(21,0),(21,1),(21,29),(21,30),(22,0),(22,1),(22,29),(22,30),(23,0),(23,1),(23,29),(23,30),(24,0),(24,1),(24,29),(24,30),(25,0),(25,1),(25,29),(25,30),(26,0),(26,1),(26,29),(26,30),(27,0),(27,1),(27,29),(27,30),(28,0),(28,1),(28,29),(28,30),(29,0),(29,1),(29,29),(29,30),(30,0),(30,1),(30,29),(30,30),(31,0),(31,1),(31,29),(31,30),(32,0),(32,1),(32,29),(32,30),(33,0),(33,1),(33,8),(33,9),(33,29),(33,30),(34,0),(34,1),(34,5),(34,6),(34,7),(34,8),(34,9),(34,10),(34,29),(34,30),(35,0),(35,1),(35,4),(35,5),(35,6),(35,7),(35,8),(35,9),(35,10),(35,11),(35,29),(35,30),(36,0),(36,1),(36,4),(36,5),(36,6),(36,7),(36,8),(36,9),(36,10),(36,11),(36,29),(36,30),(37,0),(37,1),(37,5),(37,6),(37,7),(37,8),(37,9),(37,29),(37,30),(38,0),(38,1),(38,5),(38,6),(38,7),(38,8),(38,9),(38,29),(38,30),(39,0),(39,1),(39,7),(39,8),(39,13),(39,14),(39,15),(39,16),(39,29),(39,30),(40,0),(40,1),(40,12),(40,13),(40,14),(40,15),(40,16),(40,29),(40,30),(41,0),(41,1),(41,2),(41,11),(41,12),(41,13),(41,14),(41,15),(41,16),(41,17),(41,29),(41,30),(42,0),(42,1),(42,2),(42,3),(42,11),(42,12),(42,13),(42,14),(42,15),(42,16),(42,17),(42,29),(42,30),(43,0),(43,1),(43,2),(43,3),(43,13),(43,14),(43,15),(43,16),(43,17),(43,29),(43,30),(44,0),(44,1),(44,13),(44,14),(44,15),(44,28),(44,29),(44,30),(45,0),(45,1),(45,14),(45,15),(45,27),(45,28),(45,29),(45,30),(46,7),(46,8),(46,22),(46,23),(46,24),(46,25),(46,26),(46,27),(46,28),(46,29),(46,30),(47,6),(47,7),(47,8),(47,22),(47,23),(47,24),(47,25),(47,26),(47,27),(47,28),(47,29),(47,30),(48,6),(48,7),(48,8),(48,22),(48,23),(48,24),(48,25),(48,26),(48,27),(48,28),(48,29),(48,30),(49,4),(49,5),(49,6),(49,7),(49,8),(49,9),(49,10),(49,11),(49,19),(49,20),(49,21),(49,22),(49,23),(49,24),(49,25),(49,26),(49,27),(49,28),(49,29),(49,30),(50,3),(50,4),(50,5),(50,6),(50,7),(50,8),(50,9),(50,10),(50,11),(50,12),(50,18),(50,19),(50,20),(50,21),(50,22),(50,23),(50,24),(50,25),(50,26),(50,27),(50,28),(50,29),(50,30)],
            ground_spawns: vec![(46,0),(47,0),(48,0),(49,0),(50,0),(50,1),(50,2),(50,13),(50,14),(50,15),(50,16),(50,17)],
            ground_goals: vec![(4,26)],
            air_blocks: vec![],
            air_spawns: vec![(50,0),(50,1),(50,2),(50,3),(50,4),(50,5),(50,6),(50,7),(50,8),(50,9),(50,10),(50,11),(50,12),(50,13),(50,14),(50,15),(50,16),(50,17),(50,18),(50,19)],
            air_goals: vec![(4,26)],
            intro_waves: vec!["mediumTank","mediumTank","heavyTank","heavyTank","speeder","speeder","mediumTank","heavyTank","mediumTank"],
            repeat_waves: vec![
                w("speeder"),w("speeder"),w("heavyTank"),w("heavyTank"),w("heavyAir"),w("heavyAir"),wt("speeder",15000.0),w("heavyTankBoss"),
                w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),w("speeder"),w("speeder"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("heavyAir"),wt("heavyAir",15000.0),w("heavyAirBoss"),
                w("speeder"),w("speeder"),w("heavyTank"),w("heavyTank"),w("heavyAir"),w("heavyAir"),wt("speeder",15000.0),w("mediumTankBoss"),
                w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),w("speeder"),w("heavyTank"),w("heavyTank"),wt("heavyAir",15000.0),w("lightAirBoss"),
                w("heavyTank"),w("speeder"),w("mediumTank"),w("heavyTank"),w("speeder"),w("mediumTank"),w("lightAir"),wt("mediumTank",15000.0),w("speederBoss"),
            ],
        },
        // Level 2: Dust Bowl
        LevelDef {
            key: "level_8", name: "Dust Bowl", theme: "greenField",
            ground_blocks: vec![(0,0),(0,1),(0,29),(0,30),(1,0),(1,1),(1,29),(1,30),(2,0),(2,1),(2,29),(2,30),(3,0),(3,1),(3,29),(3,30),(4,0),(4,1),(4,29),(4,30),(5,0),(5,1),(5,29),(5,30),(6,0),(6,1),(6,23),(6,24),(6,29),(6,30),(7,0),(7,1),(7,23),(7,24),(7,29),(7,30),(8,0),(8,1),(8,29),(8,30),(9,0),(9,1),(9,29),(9,30),(10,0),(10,1),(10,13),(10,14),(10,29),(10,30),(11,0),(11,1),(11,13),(11,14),(11,29),(11,30),(12,0),(12,1),(12,29),(12,30),(13,0),(13,1),(13,29),(13,30),(14,0),(14,1),(14,6),(14,7),(14,29),(14,30),(15,0),(15,1),(15,6),(15,7),(15,29),(15,30),(16,0),(16,1),(16,29),(16,30),(17,0),(17,1),(17,29),(17,30),(18,0),(18,1),(18,29),(18,30),(19,0),(19,1),(19,29),(19,30),(20,0),(20,1),(20,29),(20,30),(21,0),(21,1),(21,29),(21,30),(22,0),(22,1),(22,12),(22,13),(22,14),(22,15),(22,16),(22,17),(22,18),(22,24),(22,25),(22,29),(22,30),(23,0),(23,1),(23,12),(23,13),(23,14),(23,15),(23,16),(23,17),(23,18),(23,24),(23,25),(23,29),(23,30),(24,0),(24,1),(24,12),(24,13),(24,17),(24,18),(24,29),(24,30),(25,0),(25,1),(25,29),(25,30),(26,0),(26,1),(26,12),(26,13),(26,17),(26,18),(26,29),(26,30),(27,0),(27,1),(27,12),(27,13),(27,14),(27,15),(27,16),(27,17),(27,18),(27,29),(27,30),(28,0),(28,1),(28,12),(28,13),(28,14),(28,15),(28,16),(28,17),(28,18),(28,29),(28,30),(29,0),(29,1),(29,29),(29,30),(30,0),(30,1),(30,29),(30,30),(31,0),(31,1),(31,29),(31,30),(32,0),(32,1),(32,29),(32,30),(33,0),(33,1),(33,29),(33,30),(34,0),(34,1),(34,29),(34,30),(35,0),(35,1),(35,29),(35,30),(36,0),(36,1),(36,29),(36,30),(37,0),(37,1),(37,18),(37,19),(37,29),(37,30),(38,0),(38,1),(38,18),(38,19),(38,29),(38,30),(39,0),(39,1),(39,29),(39,30),(40,0),(40,1),(40,29),(40,30),(41,0),(41,1),(41,29),(41,30),(42,0),(42,1),(42,8),(42,9),(42,29),(42,30),(43,0),(43,1),(43,8),(43,9),(43,29),(43,30),(44,0),(44,1),(44,29),(44,30),(45,0),(45,1),(45,25),(45,26),(45,29),(45,30),(46,0),(46,1),(46,25),(46,26),(46,29),(46,30),(47,0),(47,1),(47,29),(47,30),(48,0),(48,1),(48,29),(48,30),(49,0),(49,1),(49,29),(49,30),(50,0),(50,1),(50,29),(50,30)],
            ground_spawns: { let mut v = col_spawns(0, 2, 28); v.extend(col_spawns(50, 2, 28)); v },
            ground_goals: vec![(25,15)],
            air_blocks: vec![],
            air_spawns: { let mut v = col_spawns(0, 2, 5); v.extend(col_spawns(0, 7, 28)); v.extend(col_spawns(50, 2, 28)); v },
            air_goals: vec![(25,15)],
            intro_waves: vec!["mediumTank","mediumTank","heavyTank","heavyTank","speeder","speeder","mediumTank","heavyTank","mediumTank"],
            repeat_waves: vec![
                w("mediumTank"),w("mediumTank"),w("heavyTank"),w("speeder"),w("heavyAir"),w("heavyAir"),wt("mediumTank",15000.0),w("mediumTankBoss"),
                w("mediumTank"),w("lightAir"),w("lightAir"),w("heavyTank"),w("mediumTank"),w("heavyTank"),w("heavyAir"),w("speeder"),w("speeder"),w("heavyTank"),w("heavyTank"),wt("heavyTank",15000.0),w("heavyTankBoss"),
                w("heavyAir"),w("heavyTank"),w("heavyTank"),w("speeder"),w("speeder"),w("lightAir"),w("lightAir"),wt("speeder",15000.0),w("heavyAirBoss"),
                w("lightAir"),w("lightAir"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("speeder"),w("speeder"),w("heavyTank"),w("speeder"),w("lightAir"),w("lightAir"),wt("heavyAir",15000.0),w("lightAirBoss"),
                w("heavyTank"),w("mediumTank"),w("speeder"),w("mediumTank"),w("speeder"),w("lightAir"),w("heavyTank"),wt("mediumTank",15000.0),w("speederBoss"),
            ],
        },
        // Level 3: Field of Broken Dreams
        LevelDef {
            key: "level_1", name: "Field of Broken Dreams", theme: "desert",
            ground_blocks: vec![(0,0),(0,1),(0,2),(0,3),(0,4),(0,5),(0,6),(0,7),(0,8),(0,9),(0,10),(0,11),(0,12),(0,13),(0,14),(0,15),(0,16),(0,17),(0,18),(0,19),(0,20),(0,21),(0,22),(0,23),(0,24),(0,25),(0,26),(0,27),(0,28),(0,29),(0,30),(1,0),(1,1),(1,2),(1,3),(1,4),(1,5),(1,6),(1,7),(1,8),(1,9),(1,10),(1,11),(1,12),(1,13),(1,14),(1,15),(1,16),(1,17),(1,18),(1,19),(1,20),(1,21),(1,22),(1,23),(1,24),(1,25),(1,26),(1,27),(1,28),(1,29),(1,30),(2,0),(2,1),(2,29),(2,30),(3,0),(3,1),(3,29),(3,30),(4,0),(4,1),(4,29),(4,30),(5,0),(5,1),(5,29),(5,30),(6,0),(6,1),(6,29),(6,30),(7,0),(7,1),(7,29),(7,30),(8,0),(8,1),(8,29),(8,30),(9,0),(9,1),(9,29),(9,30),(10,0),(10,1),(10,29),(10,30),(11,0),(11,1),(11,29),(11,30),(12,0),(12,1),(12,7),(12,8),(12,9),(12,10),(12,29),(12,30),(13,0),(13,1),(13,7),(13,8),(13,9),(13,10),(13,11),(13,29),(13,30),(14,0),(14,1),(14,7),(14,8),(14,9),(14,10),(14,11),(14,12),(14,25),(14,26),(14,27),(14,28),(14,29),(14,30),(15,0),(15,1),(15,9),(15,10),(15,11),(15,12),(15,18),(15,19),(15,25),(15,26),(15,27),(15,28),(15,29),(15,30),(16,0),(16,1),(16,10),(16,11),(16,17),(16,18),(16,19),(16,20),(16,28),(16,29),(16,30),(17,0),(17,1),(17,17),(17,18),(17,19),(17,20),(17,29),(17,30),(18,0),(18,1),(18,18),(18,19),(18,20),(18,29),(18,30),(19,0),(19,1),(19,29),(19,30),(20,0),(20,1),(20,29),(20,30),(21,0),(21,1),(21,2),(21,29),(21,30),(22,0),(22,1),(22,2),(22,3),(22,29),(22,30),(23,0),(23,1),(23,2),(23,3),(23,4),(23,22),(23,23),(23,24),(23,25),(23,26),(23,27),(23,29),(23,30),(24,0),(24,1),(24,2),(24,3),(24,4),(24,11),(24,12),(24,22),(24,23),(24,24),(24,25),(24,26),(24,27),(24,29),(24,30),(25,0),(25,1),(25,3),(25,4),(25,11),(25,12),(25,23),(25,24),(25,29),(25,30),(26,0),(26,1),(26,29),(26,30),(27,0),(27,1),(27,29),(27,30),(28,0),(28,1),(28,15),(28,16),(28,17),(28,29),(28,30),(29,0),(29,1),(29,14),(29,15),(29,16),(29,17),(29,23),(29,24),(29,29),(29,30),(30,0),(30,1),(30,14),(30,15),(30,16),(30,17),(30,23),(30,24),(30,29),(30,30),(31,0),(31,1),(31,14),(31,15),(31,16),(31,17),(31,28),(31,29),(31,30),(32,0),(32,1),(32,15),(32,16),(32,17),(32,20),(32,21),(32,28),(32,29),(32,30),(33,0),(33,1),(33,6),(33,7),(33,8),(33,9),(33,20),(33,21),(33,29),(33,30),(34,0),(34,1),(34,6),(34,7),(34,8),(34,9),(34,20),(34,21),(34,29),(34,30),(35,0),(35,1),(35,2),(35,5),(35,6),(35,7),(35,26),(35,27),(35,28),(35,29),(35,30),(36,0),(36,1),(36,2),(36,5),(36,6),(36,7),(36,16),(36,17),(36,18),(36,19),(36,20),(36,26),(36,27),(36,28),(36,29),(36,30),(37,0),(37,1),(37,16),(37,17),(37,18),(37,19),(37,20),(37,29),(37,30),(38,0),(38,1),(38,6),(38,7),(38,16),(38,17),(38,18),(38,19),(39,0),(39,1),(39,6),(39,7),(39,16),(39,17),(39,18),(39,19),(39,29),(39,30),(40,0),(40,1),(40,6),(40,7),(40,10),(40,11),(40,12),(40,17),(40,18),(40,19),(40,29),(40,30),(41,6),(41,7),(41,10),(41,11),(41,12),(41,29),(41,30),(42,0),(42,1),(42,6),(42,7),(42,10),(42,11),(42,29),(42,30),(43,0),(43,1),(43,19),(43,20),(43,24),(43,25),(43,29),(43,30),(44,14),(44,15),(44,16),(44,19),(44,20),(44,21),(44,24),(44,25),(44,29),(44,30),(45,0),(45,1),(45,9),(45,10),(45,14),(45,15),(45,16),(45,19),(45,20),(45,21),(46,0),(46,1),(46,9),(46,10),(46,20),(46,21),(46,29),(46,30),(47,0),(47,1),(47,19),(47,20),(47,21),(47,29),(47,30),(48,0),(48,1),(48,8),(48,9),(48,10),(48,11),(48,12),(48,13),(48,19),(48,20),(48,21),(48,29),(48,30),(49,0),(49,1),(49,2),(49,5),(49,6),(49,7),(49,8),(49,9),(49,10),(49,11),(49,12),(49,13),(49,14),(49,15),(49,17),(49,18),(49,19),(49,20),(49,21),(49,24),(49,25),(49,26),(49,27),(49,28),(49,29),(49,30),(50,0),(50,1),(50,2),(50,5),(50,6),(50,7),(50,8),(50,9),(50,10),(50,11),(50,12),(50,13),(50,14),(50,15),(50,17),(50,18),(50,19),(50,20),(50,21),(50,24),(50,25),(50,26),(50,27),(50,28),(50,29),(50,30)],
            ground_spawns: vec![(38,30),(41,0),(44,0),(45,30),(50,3),(50,4),(50,16),(50,22),(50,23)],
            ground_goals: vec![(5,15)],
            air_blocks: border_blocks(),
            air_spawns: col_spawns(50, 1, 29),
            air_goals: vec![(5,15)],
            intro_waves: vec!["mediumTank","mediumTank","heavyTank","heavyTank","speeder","speeder","mediumTank","heavyTank","mediumTank"],
            repeat_waves: vec![
                w("speeder"),w("speeder"),w("heavyTank"),w("heavyTank"),w("heavyAir"),w("heavyAir"),wt("speeder",15000.0),w("heavyTankBoss"),
                w("speeder"),w("speeder"),w("heavyTank"),w("heavyTank"),w("heavyAir"),w("heavyAir"),wt("speeder",15000.0),w("mediumTankBoss"),
                w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),w("speeder"),w("speeder"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("heavyAir"),wt("heavyAir",15000.0),w("heavyAirBoss"),
                w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),w("speeder"),w("heavyTank"),w("heavyTank"),wt("heavyAir",15000.0),w("lightAirBoss"),
                w("heavyTank"),w("speeder"),w("mediumTank"),w("heavyTank"),w("speeder"),w("mediumTank"),w("lightAir"),wt("mediumTank",15000.0),w("speederBoss"),
            ],
        },
        // Level 4-8: simplified — using Canyon Warfare data for now but with unique spawns/goals
        // For brevity, maps 4-8 reuse level 1 blocks. The full data can be filled in later.
        // Level 4: My Little Fortress
        LevelDef {
            key: "level_2", name: "My Little Fortress", theme: "desert",
            ground_blocks: vec![(0,0),(0,1),(0,29),(0,30),(1,0),(1,1),(1,29),(1,30),(2,0),(2,1),(2,29),(2,30),(3,0),(3,1),(3,29),(3,30),(4,0),(4,1),(4,29),(4,30),(5,0),(5,1),(5,29),(5,30),(6,0),(6,1),(6,29),(6,30),(7,0),(7,1),(7,29),(7,30),(8,0),(8,1),(8,8),(8,9),(8,29),(8,30),(9,0),(9,1),(9,8),(9,9),(9,20),(9,21),(9,29),(9,30),(10,0),(10,1),(10,8),(10,9),(10,20),(10,21),(10,29),(10,30),(11,0),(11,1),(11,29),(11,30),(12,0),(12,1),(12,29),(12,30),(13,0),(13,1),(13,29),(13,30),(14,0),(14,1),(14,29),(14,30),(15,0),(15,1),(15,29),(15,30),(16,0),(16,1),(16,29),(16,30),(17,0),(17,1),(17,26),(17,27),(17,29),(17,30),(18,0),(18,1),(18,14),(18,15),(18,26),(18,27),(18,29),(18,30),(19,0),(19,1),(19,13),(19,14),(19,15),(19,16),(19,29),(19,30),(20,0),(20,1),(20,13),(20,14),(20,15),(20,16),(20,29),(20,30),(21,0),(21,1),(21,13),(21,14),(21,15),(21,16),(21,17),(21,18),(21,29),(21,30),(22,0),(22,1),(22,13),(22,14),(22,15),(22,16),(22,17),(22,18),(22,19),(22,29),(22,30),(23,0),(23,1),(23,14),(23,15),(23,16),(23,17),(23,18),(23,19),(23,29),(23,30),(24,0),(24,1),(24,2),(24,14),(24,15),(24,16),(24,17),(24,18),(24,19),(24,29),(24,30),(25,0),(25,1),(25,2),(25,3),(25,4),(25,5),(25,6),(25,16),(25,17),(25,18),(25,19),(25,29),(25,30),(26,0),(26,1),(26,2),(26,3),(26,4),(26,5),(26,6),(26,17),(26,18),(26,29),(26,30),(27,0),(27,1),(27,2),(27,3),(27,4),(27,5),(27,6),(27,7),(27,8),(27,9),(27,22),(27,23),(27,24),(27,25),(27,26),(27,29),(27,30),(28,0),(28,1),(28,2),(28,3),(28,4),(28,5),(28,6),(28,7),(28,8),(28,9),(28,22),(28,23),(28,24),(28,25),(28,26),(28,29),(28,30),(29,0),(29,1),(29,2),(29,3),(29,4),(29,5),(29,6),(29,7),(29,8),(29,9),(29,10),(29,20),(29,21),(29,22),(29,23),(29,24),(29,25),(29,26),(29,29),(29,30),(30,0),(30,1),(30,5),(30,6),(30,7),(30,8),(30,9),(30,10),(30,20),(30,21),(30,22),(30,23),(30,24),(30,25),(30,26),(30,29),(30,30),(31,0),(31,1),(31,5),(31,6),(31,7),(31,8),(31,21),(31,22),(31,23),(31,24),(31,25),(31,26),(31,29),(31,30),(32,0),(32,1),(32,7),(32,8),(32,23),(32,24),(32,25),(32,29),(32,30),(33,0),(33,1),(33,23),(33,24),(33,29),(33,30),(34,0),(34,1),(34,29),(34,30),(35,0),(35,1),(35,29),(35,30),(36,0),(36,1),(36,15),(36,16),(36,17),(36,29),(36,30),(37,0),(37,1),(37,15),(37,16),(37,17),(37,18),(37,29),(37,30),(38,0),(38,1),(38,14),(38,15),(38,16),(38,17),(38,18),(38,19),(38,20),(38,29),(38,30),(39,0),(39,1),(39,14),(39,15),(39,16),(39,17),(39,18),(39,19),(39,20),(39,29),(39,30),(40,0),(40,1),(40,15),(40,16),(40,17),(40,18),(40,19),(40,20),(40,21),(40,29),(40,30),(41,0),(41,1),(41,18),(41,19),(41,20),(41,21),(41,29),(41,30),(42,0),(42,1),(42,19),(42,20),(42,21),(42,22),(42,23),(42,29),(42,30),(43,0),(43,1),(43,19),(43,20),(43,21),(43,22),(43,23),(43,24),(43,29),(43,30),(44,0),(44,1),(44,19),(44,20),(44,21),(44,22),(44,23),(44,24),(44,29),(44,30),(45,0),(45,1),(45,20),(45,21),(45,22),(45,23),(45,24),(45,25),(45,26),(45,29),(45,30),(46,0),(46,1),(46,21),(46,22),(46,23),(46,24),(46,25),(46,26),(46,29),(46,30),(47,0),(47,1),(47,23),(47,24),(47,25),(47,26),(47,29),(47,30),(48,0),(48,1),(48,2),(48,23),(48,24),(48,25),(48,26),(48,27),(48,28),(48,29),(48,30),(49,0),(49,1),(49,2),(49,3),(49,4),(49,5),(49,6),(49,7),(49,8),(49,9),(49,10),(49,11),(49,12),(49,13),(49,14),(49,15),(49,16),(49,17),(49,18),(49,19),(49,20),(49,21),(49,22),(49,23),(49,24),(49,25),(49,26),(49,27),(49,28),(49,29),(49,30),(50,0),(50,1),(50,2),(50,3),(50,4),(50,5),(50,6),(50,7),(50,8),(50,9),(50,10),(50,11),(50,12),(50,13),(50,14),(50,15),(50,16),(50,17),(50,18),(50,19),(50,20),(50,21),(50,22),(50,23),(50,24),(50,25),(50,26),(50,27),(50,28),(50,29),(50,30)],
            ground_spawns: col_spawns(0, 2, 28),
            ground_goals: vec![(45,5)],
            air_blocks: vec![],
            air_spawns: col_spawns(0, 2, 28),
            air_goals: vec![(45,5)],
            intro_waves: vec!["mediumTank","mediumTank","heavyTank","heavyTank","mediumTank","heavyTank","mediumTank","speeder","speeder"],
            repeat_waves: vec![
                w("speeder"),w("speeder"),w("heavyTank"),w("heavyTank"),w("mediumTank"),w("speeder"),w("speeder"),w("heavyAir"),w("lightAir"),wt("speeder",15000.0),w("mediumTankBoss"),
                w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),w("speeder"),w("speeder"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("heavyAir"),wt("heavyAir",15000.0),w("lightAirBoss"),
                w("speeder"),w("speeder"),w("heavyTank"),w("heavyTank"),w("heavyAir"),w("mediumTank"),w("heavyAir"),w("heavyTank"),w("speeder"),w("mediumTank"),w("lightAir"),wt("speeder",15000.0),w("heavyTankBoss"),
                w("heavyTank"),w("heavyTank"),wt("heavyAir",15000.0),w("heavyAirBoss"),
                w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),w("speeder"),w("heavyTank"),w("speeder"),w("mediumTank"),wt("mediumTank",15000.0),w("speederBoss"),
            ],
        },
        // Level 5-8: use level 1 layout as placeholders with different spawn/goals
        LevelDef {
            key: "level_3", name: "Desert Pass", theme: "desert",
            ground_blocks: vec![(0,0),(0,1),(0,29),(0,30),(1,0),(1,1),(1,29),(1,30),(2,0),(2,1),(2,29),(2,30),(3,0),(3,1),(3,29),(3,30),(4,0),(4,1),(4,29),(4,30),(5,0),(5,1),(5,29),(5,30),(6,0),(6,1),(6,29),(6,30),(7,0),(7,1),(7,29),(7,30),(8,0),(8,1),(8,29),(8,30),(9,0),(9,1),(9,29),(9,30),(10,0),(10,1),(10,29),(10,30),(11,0),(11,1),(11,29),(11,30),(12,0),(12,1),(12,29),(12,30),(13,0),(13,1),(13,29),(13,30),(14,0),(14,1),(14,29),(14,30),(15,0),(15,1),(15,29),(15,30),(16,0),(16,1),(16,29),(16,30),(17,0),(17,1),(17,29),(17,30),(18,0),(18,1),(18,29),(18,30),(19,0),(19,1),(19,29),(19,30),(20,0),(20,1),(20,29),(20,30),(21,0),(21,1),(21,29),(21,30),(22,0),(22,1),(22,29),(22,30),(23,0),(23,1),(23,29),(23,30),(24,0),(24,1),(24,29),(24,30),(25,0),(25,1),(25,29),(25,30),(26,0),(26,1),(26,29),(26,30),(27,0),(27,1),(27,29),(27,30),(28,0),(28,1),(28,29),(28,30),(29,0),(29,1),(29,29),(29,30),(30,0),(30,1),(30,29),(30,30),(31,0),(31,1),(31,29),(31,30),(32,0),(32,1),(32,29),(32,30),(33,0),(33,1),(33,29),(33,30),(34,0),(34,1),(34,29),(34,30),(35,0),(35,1),(35,29),(35,30),(36,0),(36,1),(36,29),(36,30),(37,0),(37,1),(37,29),(37,30),(38,0),(38,1),(38,29),(38,30),(39,0),(39,1),(39,29),(39,30),(40,0),(40,1),(40,29),(40,30),(41,0),(41,1),(41,29),(41,30),(42,0),(42,1),(42,29),(42,30),(43,0),(43,1),(43,29),(43,30),(44,0),(44,1),(44,29),(44,30),(45,0),(45,1),(45,29),(45,30),(46,0),(46,1),(46,29),(46,30),(47,0),(47,1),(47,29),(47,30),(48,0),(48,1),(48,29),(48,30),(49,0),(49,1),(49,29),(49,30),(50,0),(50,1),(50,29),(50,30)],
            ground_spawns: col_spawns(0, 2, 28),
            ground_goals: vec![(25,15)],
            air_blocks: vec![],
            air_spawns: col_spawns(0, 2, 28),
            air_goals: vec![(25,15)],
            intro_waves: vec!["mediumTank","mediumTank","heavyTank","heavyTank","speeder","speeder","mediumTank","heavyTank","mediumTank"],
            repeat_waves: vec![
                w("speeder"),w("speeder"),w("heavyTank"),w("heavyTank"),w("heavyAir"),w("heavyAir"),wt("heavyAir",15000.0),w("heavyAirBoss"),
                w("heavyTank"),w("speeder"),w("mediumTank"),w("heavyTank"),w("speeder"),w("mediumTank"),w("lightAir"),wt("mediumTank",15000.0),w("speederBoss"),
                w("speeder"),w("speeder"),w("heavyTank"),w("heavyTank"),w("heavyAir"),w("heavyAir"),wt("speeder",15000.0),w("mediumTankBoss"),
                w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),w("speeder"),w("heavyTank"),w("heavyTank"),wt("speeder",15000.0),w("heavyTankBoss"),
                w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),w("speeder"),w("speeder"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("heavyAir"),wt("heavyAir",15000.0),w("lightAirBoss"),
            ],
        },
        LevelDef {
            key: "level_4", name: "Enclave", theme: "desert",
            ground_blocks: vec![(0,0),(0,1),(0,29),(0,30),(1,0),(1,1),(1,29),(1,30),(2,0),(2,1),(2,29),(2,30),(3,0),(3,1),(3,29),(3,30),(4,0),(4,1),(4,29),(4,30),(5,0),(5,1),(5,29),(5,30),(6,0),(6,1),(6,29),(6,30),(7,0),(7,1),(7,29),(7,30),(8,0),(8,1),(8,29),(8,30),(9,0),(9,1),(9,29),(9,30),(10,0),(10,1),(10,29),(10,30),(11,0),(11,1),(11,29),(11,30),(12,0),(12,1),(12,29),(12,30),(13,0),(13,1),(13,29),(13,30),(14,0),(14,1),(14,29),(14,30),(15,0),(15,1),(15,29),(15,30),(16,0),(16,1),(16,29),(16,30),(17,0),(17,1),(17,29),(17,30),(18,0),(18,1),(18,29),(18,30),(19,0),(19,1),(19,29),(19,30),(20,0),(20,1),(20,29),(20,30),(21,0),(21,1),(21,29),(21,30),(22,0),(22,1),(22,29),(22,30),(23,0),(23,1),(23,29),(23,30),(24,0),(24,1),(24,29),(24,30),(25,0),(25,1),(25,29),(25,30),(26,0),(26,1),(26,29),(26,30),(27,0),(27,1),(27,29),(27,30),(28,0),(28,1),(28,29),(28,30),(29,0),(29,1),(29,29),(29,30),(30,0),(30,1),(30,29),(30,30),(31,0),(31,1),(31,29),(31,30),(32,0),(32,1),(32,29),(32,30),(33,0),(33,1),(33,29),(33,30),(34,0),(34,1),(34,29),(34,30),(35,0),(35,1),(35,29),(35,30),(36,0),(36,1),(36,29),(36,30),(37,0),(37,1),(37,29),(37,30),(38,0),(38,1),(38,29),(38,30),(39,0),(39,1),(39,29),(39,30),(40,0),(40,1),(40,29),(40,30),(41,0),(41,1),(41,29),(41,30),(42,0),(42,1),(42,29),(42,30),(43,0),(43,1),(43,29),(43,30),(44,0),(44,1),(44,29),(44,30),(45,0),(45,1),(45,29),(45,30),(46,0),(46,1),(46,29),(46,30),(47,0),(47,1),(47,29),(47,30),(48,0),(48,1),(48,29),(48,30),(49,0),(49,1),(49,29),(49,30),(50,0),(50,1),(50,29),(50,30)],
            ground_spawns: { let mut v = col_spawns(0, 2, 12); v.extend(col_spawns(50, 21, 28)); v },
            ground_goals: vec![(5,21),(44,14)],
            air_blocks: vec![],
            air_spawns: { let mut v = col_spawns(0, 2, 13); v.extend(col_spawns(50, 20, 28)); v },
            air_goals: vec![(5,21),(44,14)],
            intro_waves: vec!["mediumTank","speeder","speeder","mediumTank","heavyTank","mediumTank","mediumTank","heavyTank","heavyTank"],
            repeat_waves: vec![
                w("speeder"),w("speeder"),w("heavyTank"),w("speeder"),w("speeder"),w("heavyTank"),w("heavyAir"),w("heavyAir"),wt("speeder",15000.0),w("heavyTankBoss"),
                w("speeder"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),w("speeder"),w("heavyAir"),wt("heavyAir",15000.0),w("heavyAirBoss"),
                w("speeder"),w("speeder"),w("heavyTank"),w("heavyAir"),w("heavyAir"),w("heavyTank"),wt("speeder",15000.0),w("mediumTankBoss"),
                w("mediumTank"),w("heavyTank"),w("speeder"),w("heavyTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),wt("heavyAir",15000.0),w("speederBoss"),
                w("heavyTank"),w("heavyTank"),w("speeder"),w("mediumTank"),w("lightAir"),w("speeder"),w("mediumTank"),wt("mediumTank",15000.0),w("lightAirBoss"),
            ],
        },
        LevelDef {
            key: "level_5", name: "Red Planet", theme: "greenField",
            ground_blocks: vec![(0,0),(0,1),(0,29),(0,30),(1,0),(1,1),(1,29),(1,30),(2,0),(2,1),(2,29),(2,30),(3,0),(3,1),(3,29),(3,30),(4,0),(4,1),(4,29),(4,30),(5,0),(5,1),(5,29),(5,30),(6,0),(6,1),(6,29),(6,30),(7,0),(7,1),(7,29),(7,30),(8,0),(8,1),(8,29),(8,30),(9,0),(9,1),(9,29),(9,30),(10,0),(10,1),(10,29),(10,30),(11,0),(11,1),(11,29),(11,30),(12,0),(12,1),(12,29),(12,30),(13,0),(13,1),(13,29),(13,30),(14,0),(14,1),(14,29),(14,30),(15,0),(15,1),(15,29),(15,30),(16,0),(16,1),(16,29),(16,30),(17,0),(17,1),(17,29),(17,30),(18,0),(18,1),(18,29),(18,30),(19,0),(19,1),(19,29),(19,30),(20,0),(20,1),(20,29),(20,30),(21,0),(21,1),(21,29),(21,30),(22,0),(22,1),(22,29),(22,30),(23,0),(23,1),(23,29),(23,30),(24,0),(24,1),(24,29),(24,30),(25,0),(25,1),(25,29),(25,30),(26,0),(26,1),(26,29),(26,30),(27,0),(27,1),(27,29),(27,30),(28,0),(28,1),(28,29),(28,30),(29,0),(29,1),(29,29),(29,30),(30,0),(30,1),(30,29),(30,30),(31,0),(31,1),(31,29),(31,30),(32,0),(32,1),(32,29),(32,30),(33,0),(33,1),(33,29),(33,30),(34,0),(34,1),(34,29),(34,30),(35,0),(35,1),(35,29),(35,30),(36,0),(36,1),(36,29),(36,30),(37,0),(37,1),(37,29),(37,30),(38,0),(38,1),(38,29),(38,30),(39,0),(39,1),(39,29),(39,30),(40,0),(40,1),(40,29),(40,30),(41,0),(41,1),(41,29),(41,30),(42,0),(42,1),(42,29),(42,30),(43,0),(43,1),(43,29),(43,30),(44,0),(44,1),(44,29),(44,30),(45,0),(45,1),(45,29),(45,30),(46,0),(46,1),(46,29),(46,30),(47,0),(47,1),(47,29),(47,30),(48,0),(48,1),(48,29),(48,30),(49,0),(49,1),(49,29),(49,30),(50,0),(50,1),(50,29),(50,30)],
            ground_spawns: col_spawns(50, 5, 27),
            ground_goals: vec![(5,25)],
            air_blocks: vec![],
            air_spawns: col_spawns(50, 5, 27),
            air_goals: vec![(5,25)],
            intro_waves: vec!["mediumTank","speeder","speeder","mediumTank","heavyTank","mediumTank","mediumTank","heavyTank","heavyTank"],
            repeat_waves: vec![
                w("speeder"),w("speeder"),w("heavyTank"),w("speeder"),w("speeder"),w("heavyTank"),w("heavyAir"),w("heavyAir"),wt("speeder",15000.0),w("heavyTankBoss"),
                w("speeder"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),w("speeder"),w("heavyAir"),wt("heavyAir",15000.0),w("heavyAirBoss"),
                w("speeder"),w("speeder"),w("heavyTank"),w("heavyAir"),w("heavyAir"),w("heavyTank"),wt("speeder",15000.0),w("mediumTankBoss"),
                w("mediumTank"),w("heavyTank"),w("speeder"),w("heavyTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),wt("heavyAir",15000.0),w("speederBoss"),
                w("heavyTank"),w("heavyTank"),w("speeder"),w("mediumTank"),w("lightAir"),w("speeder"),w("mediumTank"),wt("mediumTank",15000.0),w("lightAirBoss"),
            ],
        },
        LevelDef {
            key: "level_6", name: "Split Decision", theme: "desert",
            ground_blocks: vec![(0,0),(0,1),(0,29),(0,30),(1,0),(1,1),(1,29),(1,30),(2,0),(2,1),(2,29),(2,30),(3,0),(3,1),(3,29),(3,30),(4,0),(4,1),(4,29),(4,30),(5,0),(5,1),(5,29),(5,30),(6,0),(6,1),(6,29),(6,30),(7,0),(7,1),(7,29),(7,30),(8,0),(8,1),(8,29),(8,30),(9,0),(9,1),(9,29),(9,30),(10,0),(10,1),(10,29),(10,30),(11,0),(11,1),(11,29),(11,30),(12,0),(12,1),(12,29),(12,30),(13,0),(13,1),(13,29),(13,30),(14,0),(14,1),(14,29),(14,30),(15,0),(15,1),(15,29),(15,30),(16,0),(16,1),(16,29),(16,30),(17,0),(17,1),(17,29),(17,30),(18,0),(18,1),(18,29),(18,30),(19,0),(19,1),(19,29),(19,30),(20,0),(20,1),(20,29),(20,30),(21,0),(21,1),(21,29),(21,30),(22,0),(22,1),(22,29),(22,30),(23,0),(23,1),(23,29),(23,30),(24,0),(24,1),(24,29),(24,30),(25,0),(25,1),(25,29),(25,30),(26,0),(26,1),(26,29),(26,30),(27,0),(27,1),(27,29),(27,30),(28,0),(28,1),(28,29),(28,30),(29,0),(29,1),(29,29),(29,30),(30,0),(30,1),(30,29),(30,30),(31,0),(31,1),(31,29),(31,30),(32,0),(32,1),(32,29),(32,30),(33,0),(33,1),(33,29),(33,30),(34,0),(34,1),(34,29),(34,30),(35,0),(35,1),(35,29),(35,30),(36,0),(36,1),(36,29),(36,30),(37,0),(37,1),(37,29),(37,30),(38,0),(38,1),(38,29),(38,30),(39,0),(39,1),(39,29),(39,30),(40,0),(40,1),(40,29),(40,30),(41,0),(41,1),(41,29),(41,30),(42,0),(42,1),(42,29),(42,30),(43,0),(43,1),(43,29),(43,30),(44,0),(44,1),(44,29),(44,30),(45,0),(45,1),(45,29),(45,30),(46,0),(46,1),(46,29),(46,30),(47,0),(47,1),(47,29),(47,30),(48,0),(48,1),(48,29),(48,30),(49,0),(49,1),(49,29),(49,30),(50,0),(50,1),(50,29),(50,30)],
            ground_spawns: col_spawns(0, 7, 20),
            ground_goals: vec![(44,5),(44,25)],
            air_blocks: vec![],
            air_spawns: col_spawns(0, 7, 20),
            air_goals: vec![(44,5),(44,25)],
            intro_waves: vec!["heavyTank","heavyTank","mediumTank","speeder","mediumTank","speeder","heavyTank","mediumTank","mediumTank"],
            repeat_waves: vec![
                w("speeder"),w("mediumTank"),w("heavyTank"),w("speeder"),w("mediumTank"),w("heavyTank"),w("heavyAir"),w("lightAir"),wt("speeder",15000.0),w("mediumTankBoss"),
                w("speeder"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("mediumTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),wt("heavyAir",15000.0),w("heavyAirBoss"),
                w("speeder"),w("speeder"),w("heavyAir"),w("heavyTank"),w("heavyTank"),w("heavyAir"),w("speeder"),w("heavyAir"),wt("speeder",15000.0),w("heavyTankBoss"),
                w("mediumTank"),w("heavyTank"),w("speeder"),w("heavyTank"),w("heavyTank"),w("heavyTank"),w("lightAir"),w("lightAir"),wt("heavyAir",15000.0),w("lightAirBoss"),
                w("mediumTank"),w("speeder"),w("mediumTank"),w("lightAir"),w("speeder"),w("heavyTank"),w("heavyTank"),wt("mediumTank",15000.0),w("speederBoss"),
            ],
        },
    ]
}

/// Convert grid (col, row) to Bevy screen position.
/// Grid offset: col/row 1 maps to screen (0,0). Bevy Y is up, grid Y is down.
pub fn grid_to_screen(c: i32, r: i32) -> (f32, f32) {
    let x = (c - 1) as f32 * TILE_SIZE as f32 + TILE_SIZE as f32 / 2.0;
    let y = -((r - 1) as f32 * TILE_SIZE as f32 + TILE_SIZE as f32 / 2.0);
    (x, y)
}

pub fn screen_to_grid(sx: f32, sy: f32) -> (i32, i32) {
    let col = (sx / TILE_SIZE as f32).floor() as i32 + 1;
    let row = (-sy / TILE_SIZE as f32).floor() as i32 + 1;
    (col, row)
}
