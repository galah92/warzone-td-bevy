use bevy::prelude::*;
use crate::config::*;

/// Main game data resource — holds all mutable game state
#[derive(Resource)]
pub struct GameData {
    pub gold: f32,
    pub base_hp: f32,
    pub score: f32,
    pub wave_num: u32,
    pub wave_active: bool,
    pub spawn_timer: f32,
    pub spawned: u32,
    pub current_spawn_idx: usize,
    pub wave_wait_timer: f32,

    pub creep_current_hp: f32,
    pub current_hp_wave_increase: f32,
    pub to_spawn_count: f32,
    pub current_cash_per_kill: f32,

    pub intro_index: usize,
    pub repeat_index: usize,

    pub current_creep_type: Option<CreepTypeDef>,
    pub current_wave_time_override: Option<f32>,

    // Grid state
    pub grid: Vec<Vec<u8>>,
    pub walkable_ground: Vec<Vec<bool>>,
    pub walkable_air: Vec<Vec<bool>>,

    // Level and mode
    pub level_def: LevelDef,
    pub game_mode: GameMode,
    pub ground_only: bool,

    // Cached paths
    pub paths_dirty: bool,

    // Selected item
    pub selected_tower_def_index: Option<usize>,
    pub selected_special_index: Option<usize>,
    pub selected_placed_tower: Option<Entity>,

    pub game_over: bool,

    // UI button click flags
    pub sell_requested: bool,
    pub upgrade_requested: bool,
}

impl GameData {
    pub fn new(level_def: LevelDef, game_mode: GameMode) -> Self {
        let mods = &game_mode.mods;
        let initial_cash = mods.initial_cash.unwrap_or(INITIAL_CASH);

        let mut grid = vec![vec![TILE_EMPTY; MAP_COLS as usize]; MAP_ROWS as usize];
        let mut walkable_ground = vec![vec![true; MAP_COLS as usize]; MAP_ROWS as usize];
        let walkable_air = vec![vec![true; MAP_COLS as usize]; MAP_ROWS as usize];

        for &(c, r) in &level_def.ground_blocks {
            if (0..MAP_ROWS).contains(&r) && (0..MAP_COLS).contains(&c) {
                grid[r as usize][c as usize] = TILE_OBSTACLE;
                walkable_ground[r as usize][c as usize] = false;
            }
        }
        for &(c, r) in &level_def.ground_spawns {
            if (0..MAP_ROWS).contains(&r) && (0..MAP_COLS).contains(&c) {
                grid[r as usize][c as usize] = TILE_SPAWN;
            }
        }
        for &(c, r) in &level_def.ground_goals {
            if (0..MAP_ROWS).contains(&r) && (0..MAP_COLS).contains(&c) {
                grid[r as usize][c as usize] = TILE_BASE;
            }
        }

        Self {
            gold: initial_cash,
            base_hp: BASE_INITIAL_HIT_POINTS,
            score: 0.0,
            wave_num: 0,
            wave_active: false,
            spawn_timer: 0.0,
            spawned: 0,
            current_spawn_idx: 0,
            wave_wait_timer: TIME_UNTIL_FIRST_WAVE * mods.wait_time_mult,

            creep_current_hp: CREEP_INITIAL_HIT_POINTS * mods.creep_initial_hp_mult,
            current_hp_wave_increase: INIT_HP_WAVE_INCREASE * mods.hp_wave_increase_mult,
            to_spawn_count: INIT_SPAWN_COUNT,
            current_cash_per_kill: INIT_CASH_PER_KILL * mods.init_cash_per_kill_mult,

            intro_index: 0,
            repeat_index: 0,

            current_creep_type: None,
            current_wave_time_override: None,

            grid,
            walkable_ground,
            walkable_air,

            level_def,
            game_mode,
            ground_only: false,

            paths_dirty: true,

            selected_tower_def_index: Some(0),
            selected_special_index: None,
            selected_placed_tower: None,

            game_over: false,
            sell_requested: false,
            upgrade_requested: false,
        }
    }

    pub fn get_next_wave(&mut self) -> Option<WaveDef> {
        if self.intro_index < self.level_def.intro_waves.len() {
            let t = self.level_def.intro_waves[self.intro_index];
            self.intro_index += 1;
            return Some(WaveDef { creep_type: t, time_override: None });
        }
        if self.level_def.repeat_waves.is_empty() {
            return None;
        }
        if self.repeat_index >= self.level_def.repeat_waves.len() {
            self.repeat_index = 0;
        }
        let wd = self.level_def.repeat_waves[self.repeat_index].clone();
        self.repeat_index += 1;
        Some(wd)
    }

    pub fn start_wave(&mut self) {
        if self.wave_active || self.game_over { return; }
        let wave_def = match self.get_next_wave() {
            Some(wd) => wd,
            None => return,
        };
        let creep_type = match get_creep_type(wave_def.creep_type) {
            Some(ct) => ct,
            None => return,
        };
        if self.ground_only && creep_type.layer == EnemyLayer::Air {
            self.start_wave();
            return;
        }

        self.wave_num += 1;
        self.wave_active = true;
        self.spawned = 0;
        self.current_spawn_idx = 0;

        self.current_hp_wave_increase *= HP_WAVE_INCREASE_MULTIPLIER;
        self.creep_current_hp += self.current_hp_wave_increase;
        self.to_spawn_count = (self.to_spawn_count * SPAWN_WAVE_MULTIPLIER).min(MAX_SPAWN_COUNT);

        self.current_creep_type = Some(creep_type);
        self.current_wave_time_override = wave_def.time_override;
        self.spawn_timer = 0.0;
        self.wave_wait_timer = 0.0;
    }

}
