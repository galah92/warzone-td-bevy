use bevy::{
    camera::ScalingMode,
    prelude::*,
    render::view::screenshot::{save_to_disk, Screenshot},
};

mod config;
mod enemies;
mod game;
mod input;
mod map;
mod menu;
mod pathfinding;
mod projectiles;
mod towers;
mod ui;
mod autoplay;
mod waves;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Warzone Tower Defense Extended".to_string(),
                        // 833x607 * 1.5 = 1250x911, fitting well on most screens
                        resolution: (1250u32, 911u32).into(),
                        resizable: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .init_state::<AppState>()
        .init_resource::<waves::WaveController>()
        .init_resource::<ScreenshotState>()
        .add_systems(Startup, setup_camera)
        .add_systems(OnEnter(AppState::InGame), (
            map::spawn_terrain,
            map::spawn_obstacles,
            spawn_markers,
        ))
        .add_systems(Update, auto_start.run_if(in_state(AppState::Loading)))
        .add_systems(Update, screenshot_system)
        .add_plugins(menu::MenuPlugin)
        .add_plugins(enemies::EnemyPlugin)
        .add_plugins(towers::TowerPlugin)
        .add_plugins(projectiles::ProjectilePlugin)
        .add_plugins(input::InputPlugin)
        .add_plugins(ui::UiPlugin)
        .add_plugins(autoplay::AutoPlayPlugin)
        .run();
}

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Loading,
    Menu,
    InGame,
}

// --- Screenshot system ---
// Press F12 to save a screenshot to screenshots/ directory
// Auto-captures a frame every 2 seconds when F11 is held
#[derive(Resource, Default)]
struct ScreenshotState {
    frame_counter: u32,
    auto_timer: f32,
}

fn screenshot_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<ScreenshotState>,
    time: Res<Time>,
    mut commands: Commands,
) {
    let mut take = false;

    // F12: single screenshot
    if keys.just_pressed(KeyCode::F9) {
        take = true;
    }

    // F11 held: auto-capture every 2 seconds (hold for filmstrip recording)
    if keys.pressed(KeyCode::F10) {
        state.auto_timer += time.delta_secs();
        if state.auto_timer >= 2.0 {
            state.auto_timer = 0.0;
            take = true;
        }
    } else {
        state.auto_timer = 0.0;
    }

    if take {
        std::fs::create_dir_all("screenshots").ok();
        let path = format!("./screenshots/frame_{:04}.png", state.frame_counter);
        state.frame_counter += 1;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
}

// --- Camera ---
fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::from(OrthographicProjection {
            // Fixed projection keeps game at 833x607 world units,
            // Bevy scales it to fill the window automatically
            scaling_mode: ScalingMode::Fixed {
                width: config::CANVAS_WIDTH as f32,
                height: config::CANVAS_HEIGHT as f32,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_xyz(
            config::CANVAS_WIDTH as f32 / 2.0,
            -(config::CANVAS_HEIGHT as f32 / 2.0),
            999.0,
        ),
    ));
}

fn auto_start(mut commands: Commands, mut next: ResMut<NextState<AppState>>) {
    if std::env::var("AUTOPLAY").unwrap_or_default() == "1" {
        // Skip menu for autoplay mode
        let levels = config::level_defs();
        let modes = config::game_modes();
        let level = levels.into_iter().next().unwrap();
        let mode = modes.into_iter().next().unwrap();
        commands.insert_resource(game::GameData::new(level, mode));
        next.set(AppState::InGame);
    } else {
        next.set(AppState::Menu);
    }
}

fn spawn_markers(
    mut commands: Commands,
    game: Res<game::GameData>,
) {
    // Spawn point markers (green triangles as sprites)
    for &(c, r) in &game.level_def.ground_spawns {
        if !(1..config::MAP_COLS - 1).contains(&c) || !(1..config::MAP_ROWS - 1).contains(&r) {
            continue;
        }
        let (sx, sy) = config::grid_to_screen(c, r);
        commands.spawn((
            Sprite {
                color: Color::srgba(0.0, 1.0, 0.0, 0.5),
                custom_size: Some(Vec2::new(6.0, 6.0)),
                ..default()
            },
            Transform::from_xyz(sx, sy, 0.9),
        ));
    }

    // Goal markers (red)
    for &(c, r) in &game.level_def.ground_goals {
        let (sx, sy) = config::grid_to_screen(c, r);
        commands.spawn((
            Sprite {
                color: Color::srgba(1.0, 0.2, 0.2, 0.7),
                custom_size: Some(Vec2::new(8.0, 8.0)),
                ..default()
            },
            Transform::from_xyz(sx, sy, 0.9),
        ));
    }
}
