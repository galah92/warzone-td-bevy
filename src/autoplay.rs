use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use crate::config::*;
use crate::enemies::Enemy;
use crate::game::GameData;
use crate::towers::Tower;
use crate::AppState;

/// Auto-playtest system: places towers, sends waves, captures screenshots.
/// Activated by running with `--autoplay` or setting AUTOPLAY=1 env var.

#[derive(Resource)]
pub struct AutoPlay {
    timer: f32,
    step: usize,
    frame: u32,
    actions: Vec<AutoAction>,
}

enum AutoAction {
    Wait(f32),                          // wait N seconds
    Screenshot(String),                 // capture with label
    SelectTower(usize),                 // select tower def index
    PlaceTower(i32, i32),               // place at grid col, row
    SendWave,
    SelectPlaced(i32, i32),             // click on placed tower
    #[allow(dead_code)]
    Upgrade,
}

impl Default for AutoPlay {
    fn default() -> Self {
        use AutoAction::*;
        Self {
            timer: 0.0,
            step: 0,
            frame: 0,
            actions: vec![
                Wait(1.0),
                Screenshot("01_initial".into()),

                // Place machine guns ON the enemy path
                // Path from spawn (50,13) to goal (4,26) crosses ~row 20-22 at col 20-25
                SelectTower(0), // machine gun ($250 each, $1000 budget = 4 towers)
                PlaceTower(25, 20),
                PlaceTower(26, 20),
                PlaceTower(25, 21),
                PlaceTower(26, 21),
                Wait(0.3),
                Screenshot("02_towers_placed".into()),

                // Send first wave immediately
                SendWave,
                Wait(1.5),
                Screenshot("03_wave_started".into()),

                // Combat: capture every 1.5s to catch projectiles in flight
                Wait(1.5),
                Screenshot("04_combat_a".into()),
                Wait(1.5),
                Screenshot("05_combat_b".into()),
                Wait(1.5),
                Screenshot("06_combat_c".into()),
                Wait(1.5),
                Screenshot("07_combat_d".into()),
                Wait(1.5),
                Screenshot("08_combat_e".into()),
                Wait(1.5),
                Screenshot("09_combat_f".into()),
                Wait(1.5),
                Screenshot("10_combat_g".into()),
                Wait(1.5),
                Screenshot("11_combat_h".into()),

                // Select a tower to see highlight
                SelectPlaced(25, 20),
                Wait(0.5),
                Screenshot("12_tower_selected".into()),

                // Wait for wave 2
                Wait(5.0),
                Screenshot("13_wave2".into()),
                Wait(5.0),
                Screenshot("14_final".into()),
            ],
        }
    }
}

impl AutoPlay {
    #[allow(dead_code)]
    fn capture(&mut self, commands: &mut Commands, label: &str) {
        std::fs::create_dir_all("screenshots").ok();
        let path = format!("./screenshots/{:03}_{}.png", self.frame, label);
        self.frame += 1;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.clone()));
        info!("AutoPlay screenshot: {}", path);
    }
}

pub fn autoplay_system(
    mut commands: Commands,
    time: Res<Time>,
    mut auto: ResMut<AutoPlay>,
    mut game: ResMut<GameData>,
    tower_query: Query<(Entity, &Tower, &Transform)>,
    _enemy_query: Query<&Enemy>,
    asset_server: Res<AssetServer>,
) {
    if auto.step >= auto.actions.len() {
        return;
    }

    // Clone the action to avoid borrow conflict
    let action_idx = auto.step;
    if action_idx >= auto.actions.len() {
        return;
    }

    // Handle wait separately (needs mutable timer)
    if let AutoAction::Wait(duration) = &auto.actions[action_idx] {
        let d = *duration;
        auto.timer += time.delta_secs();
        if auto.timer < d {
            return;
        }
        auto.timer = 0.0;
        auto.step += 1;
        return;
    }

    // Handle screenshot (needs mutable frame counter)
    if let AutoAction::Screenshot(label) = &auto.actions[action_idx] {
        let label = label.clone();
        let frame = auto.frame;
        auto.frame += 1;
        auto.step += 1;
        std::fs::create_dir_all("screenshots").ok();
        let path = format!("./screenshots/{frame:03}_{label}.png");
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.clone()));
        info!("AutoPlay screenshot: {}", path);
        return;
    }

    // Process other actions
    match &auto.actions[action_idx] {
        AutoAction::SelectTower(idx) => {
            game.selected_tower_def_index = Some(*idx);
            game.selected_special_index = None;
            game.selected_placed_tower = None;
            info!("AutoPlay: selected tower {}", idx);
        }
        AutoAction::PlaceTower(col, row) => {
            let col = *col;
            let row = *row;
            // Reuse placement logic from input.rs
            let defs = tower_defs();
            if let Some(def_idx) = game.selected_tower_def_index
                && def_idx < defs.len()
            {
                let def = &defs[def_idx];
                let cost = def.levels[0].cost as f32;
                if game.gold >= cost
                    && (0..MAP_ROWS).contains(&row)
                    && (0..MAP_COLS).contains(&col)
                    && game.grid[row as usize][col as usize] == TILE_EMPTY
                {
                    // Check path blocking
                    if !crate::pathfinding::would_block_path(
                        &mut game.walkable_ground.clone(),
                        col,
                        row,
                        &game.level_def.ground_spawns,
                        &game.level_def.ground_goals,
                    ) {
                        game.gold -= cost;
                        game.grid[row as usize][col as usize] = if def.key == "wall" {
                            TILE_WALL
                        } else {
                            TILE_TOWER
                        };
                        game.walkable_ground[row as usize][col as usize] = false;
                        game.paths_dirty = true;

                        let (sx, sy) = grid_to_screen(col, row);
                        let skin = &def.levels[0].skin_name;
                        let texture: Handle<Image> = asset_server.load(format!("towers/{}.png", skin));

                        commands.spawn((
                            Sprite {
                                image: texture,
                                ..default()
                            },
                            Transform::from_xyz(sx, sy, 2.0).with_scale(Vec3::splat(0.5)),
                            Tower {
                                def_index: def_idx,
                                level: 0,
                                cooldown: 0.0,
                                col,
                                row,
                                total_invested: cost as i32,
                                turret_angle: 0.0,
                                rotation_speed: 0.0,
                            },
                        ));
                        info!("AutoPlay: placed {} at ({},{})", def.name, col, row);
                    }
                }
            }
        }
        AutoAction::SendWave => {
            game.start_wave();
            info!("AutoPlay: sent wave {}", game.wave_num);
        }
        AutoAction::SelectPlaced(col, row) => {
            let col = *col;
            let row = *row;
            for (entity, tower, _tf) in tower_query.iter() {
                if tower.col == col && tower.row == row {
                    game.selected_placed_tower = Some(entity);
                    game.selected_tower_def_index = None;
                    info!("AutoPlay: selected tower at ({},{})", col, row);
                    break;
                }
            }
        }
        AutoAction::Upgrade => {
            if let Some(entity) = game.selected_placed_tower
                && let Ok((_e, tower, _tf)) = tower_query.get(entity)
            {
                let defs = tower_defs();
                if tower.can_upgrade(&defs) {
                    let cost = tower.upgrade_cost(&defs) as f32;
                    if game.gold >= cost {
                        game.gold -= cost;
                        info!("AutoPlay: upgrade cost {}", cost);
                    }
                }
            }
        }
        // Wait and Screenshot are handled above, should never reach here
        AutoAction::Wait(_) | AutoAction::Screenshot(_) => {}
    }

    auto.step += 1;
}

pub struct AutoPlayPlugin;

impl Plugin for AutoPlayPlugin {
    fn build(&self, app: &mut App) {
        // Only enable if AUTOPLAY=1 env var is set
        if std::env::var("AUTOPLAY").unwrap_or_default() == "1" {
            info!("AutoPlay mode enabled");
            app.init_resource::<AutoPlay>()
                .add_systems(Update, autoplay_system.run_if(in_state(AppState::InGame)));
        }
    }
}
