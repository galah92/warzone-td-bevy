use bevy::prelude::*;
use crate::config::*;
use crate::game::GameData;
use crate::pathfinding::find_path;
use crate::AppState;

#[derive(Component)]
pub struct Enemy {
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub base_speed: f32,
    pub reward: f32,
    pub score_reward: f32,
    pub creep_type: CreepTypeDef,
    pub path: Vec<(i32, i32)>,
    pub path_index: usize,
    pub slow_timer: f32,
    pub alive: bool,
    pub _wave_spawned: u32,
}

#[derive(Component)]
pub struct EnemyHpBar;

#[derive(Component)]
pub struct DeathEffect {
    pub timer: f32,
    pub max_time: f32,
}

#[derive(Component)]
pub struct Shrapnel {
    pub timer: f32,
    pub velocity: Vec2,
}

#[derive(Component)]
pub struct CraterMark;

#[derive(Component)]
pub struct AirShadow;


impl Enemy {
    pub fn reached_end(&self) -> bool {
        self.path_index >= self.path.len()
    }
}

pub fn enemy_spawning_system(
    mut commands: Commands,
    time: Res<Time>,
    mut game: ResMut<GameData>,
    asset_server: Res<AssetServer>,
) {
    if game.game_over || !game.wave_active { return; }
    let creep_type = match &game.current_creep_type {
        Some(ct) => ct.clone(),
        None => return,
    };

    let insert_interval = CREEP_INSERT_INTERVAL * game.game_mode.mods.insert_interval_mult;
    let speed_mult = game.game_mode.mods.speed_mult;
    let fixed_income = game.game_mode.mods.fixed_income;
    let spawn_count = if creep_type.is_boss {
        1
    } else {
        (game.to_spawn_count * creep_type.spawn_ratio).ceil().max(1.0) as u32
    };

    game.spawn_timer -= time.delta_secs() * 1000.0;
    if game.spawn_timer > 0.0 || game.spawned >= spawn_count {
        return;
    }

    let is_air = creep_type.layer == EnemyLayer::Air;
    let spawns: Vec<(i32,i32)> = if is_air { game.level_def.air_spawns.clone() } else { game.level_def.ground_spawns.clone() };
    if spawns.is_empty() { return; }

    let (sc, sr) = spawns[game.current_spawn_idx % spawns.len()];
    game.current_spawn_idx += 1;

    let hp = (game.creep_current_hp * creep_type.hp_multiplier).round();
    let speed = creep_type.speed * speed_mult;
    let cash_reward = if fixed_income {
        0.0
    } else {
        (game.current_cash_per_kill * creep_type.bonus_multiplier).round()
    };
    let score_reward = ((INIT_KILL_POINTS + (game.wave_num as f32 - 1.0) * KILL_WAVE_INCREASE) * creep_type.bonus_multiplier).round();

    // Find path
    let goals = if is_air { &game.level_def.air_goals } else { &game.level_def.ground_goals };
    let walkable = if is_air { &game.walkable_air } else { &game.walkable_ground };

    let mut best_path: Option<Vec<(i32, i32)>> = None;
    let mut best_len = usize::MAX;
    for &(gc, gr) in goals {
        if let Some(path) = find_path(walkable, sc, sr, gc, gr)
            && path.len() < best_len
        {
            best_len = path.len();
            best_path = Some(path);
        }
    }

    let path = match best_path {
        Some(p) => p,
        None => return,
    };

    if path.len() >= 2 {
        let preview: Vec<_> = path.iter().take(5).collect();
        info!(
            "Enemy spawn at ({},{}) — first {} path tiles: {:?}",
            sc, sr, preview.len(), preview
        );
    }

    let (sx, sy) = grid_to_screen(sc, sr);
    let z = if is_air { 5.0 } else { 3.0 };

    let texture: Handle<Image> = asset_server.load(format!("enemies/{}.png", creep_type.skin_name));

    let _entity = commands.spawn((
        Sprite {
            image: texture,
            ..default()
        },
        Transform::from_xyz(sx, sy, z).with_scale(Vec3::splat(0.7)),
        Enemy {
            hp,
            max_hp: hp,
            speed,
            base_speed: speed,
            reward: cash_reward,
            score_reward,
            creep_type: creep_type.clone(),
            path,
            path_index: 1,
            slow_timer: 0.0,
            alive: true,
            _wave_spawned: game.wave_num,
        },
    )).with_children(|parent| {
        // HP bar background
        parent.spawn((
            Sprite {
                color: Color::srgba(0.0, 0.0, 0.0, 0.7),
                custom_size: Some(Vec2::new(if creep_type.is_boss { 24.0 } else { 18.0 }, if creep_type.is_boss { 4.0 } else { 3.0 })),
                ..default()
            },
            Transform::from_xyz(0.0, 12.0, 0.1),
            EnemyHpBar,
        ));

        // HP bar fill
        parent.spawn((
            Sprite {
                color: Color::srgb(0.0, 1.0, 0.0),
                custom_size: Some(Vec2::new(if creep_type.is_boss { 22.0 } else { 16.0 }, if creep_type.is_boss { 3.0 } else { 2.0 })),
                ..default()
            },
            Transform::from_xyz(0.0, 12.0, 0.2),
            EnemyHpBar,
        ));

        // Feature 12: Drop shadow for air enemies
        if is_air {
            parent.spawn((
                Sprite {
                    color: Color::srgba(0.0, 0.0, 0.0, 0.2),
                    custom_size: Some(Vec2::new(14.0, 8.0)),
                    ..default()
                },
                Transform::from_xyz(5.0, -5.0, -0.1),
                AirShadow,
            ));
        }
    });

    game.spawned += 1;
    game.spawn_timer = insert_interval;
}

pub fn enemy_movement_system(
    time: Res<Time>,
    mut query: Query<(&mut Enemy, &mut Transform, &mut Sprite), Without<EnemyHpBar>>,
) {
    let delta_ms = time.delta_secs() * 1000.0;

    for (mut enemy, mut transform, mut sprite) in query.iter_mut() {
        if !enemy.alive || enemy.path_index >= enemy.path.len() {
            continue;
        }

        // Slow timer
        if enemy.slow_timer > 0.0 {
            enemy.slow_timer -= delta_ms;
            if enemy.slow_timer <= 0.0 {
                enemy.speed = enemy.base_speed;
                // Feature 7: Reset color when slow expires
                sprite.color = Color::WHITE;
            } else {
                // Feature 7: Blue tint when slowed
                sprite.color = Color::srgba(0.3, 0.3, 1.0, 1.0);
            }
        }

        let (tc, tr) = enemy.path[enemy.path_index];
        let (tx, ty) = grid_to_screen(tc, tr);

        let dx = tx - transform.translation.x;
        let dy = ty - transform.translation.y;
        let dist = (dx * dx + dy * dy).sqrt();
        // Speed is pixels per tick at 30fps in original
        let step = enemy.speed * time.delta_secs() * GAME_FPS;

        if dist > 0.5 {
            let angle = dy.atan2(dx);
            transform.rotation = Quat::from_rotation_z(angle - std::f32::consts::FRAC_PI_2);
        }

        if dist <= step {
            transform.translation.x = tx;
            transform.translation.y = ty;
            enemy.path_index += 1;
        } else {
            transform.translation.x += (dx / dist) * step;
            transform.translation.y += (dy / dist) * step;
        }
    }
}

pub fn enemy_reach_base_system(
    mut commands: Commands,
    mut game: ResMut<GameData>,
    query: Query<(Entity, &Enemy)>,
) {
    if game.game_over { return; }
    for (entity, enemy) in query.iter() {
        if !enemy.alive { continue; }
        if enemy.reached_end() {
            game.base_hp -= enemy.creep_type.damage_multiplier;
            commands.entity(entity).despawn();
            if game.base_hp <= 0.0 && !game.game_mode.mods.infinite_base_hp {
                game.game_over = true;
            }
        }
    }
}

pub fn enemy_death_cleanup_system(
    mut commands: Commands,
    mut game: ResMut<GameData>,
    query: Query<(Entity, &Enemy, &Transform), Without<EnemyHpBar>>,
) {
    for (entity, enemy, transform) in query.iter() {
        if !enemy.alive && !enemy.reached_end() {
            if !game.game_mode.mods.fixed_income {
                game.gold += enemy.reward;
            }
            game.score += enemy.score_reward;

            let pos = transform.translation;

            // Expanding orange explosion circle
            commands.spawn((
                Sprite {
                    color: Color::srgba(1.0, 0.6, 0.0, 0.9),
                    custom_size: Some(Vec2::splat(12.0)),
                    ..default()
                },
                Transform::from_xyz(pos.x, pos.y, 7.0),
                DeathEffect { timer: 0.3, max_time: 0.3 },
            ));

            // 4 shrapnel pieces flying outward
            let angles = [0.0_f32, std::f32::consts::FRAC_PI_2, std::f32::consts::PI, std::f32::consts::PI + std::f32::consts::FRAC_PI_2];
            for a in angles {
                let vel = Vec2::new(a.cos() * 80.0, a.sin() * 80.0);
                commands.spawn((
                    Sprite {
                        color: Color::srgba(0.5, 0.5, 0.5, 0.8),
                        custom_size: Some(Vec2::new(4.0, 2.0)),
                        ..default()
                    },
                    Transform::from_xyz(pos.x, pos.y, 7.0)
                        .with_rotation(Quat::from_rotation_z(a)),
                    Shrapnel { timer: 0.3, velocity: vel },
                ));
            }

            // Feature 11: Crater mark for ground enemies
            if enemy.creep_type.layer == EnemyLayer::Ground {
                commands.spawn((
                    Sprite {
                        color: Color::srgba(0.15, 0.12, 0.1, 0.15),
                        custom_size: Some(Vec2::splat(4.0)),
                        ..default()
                    },
                    Transform::from_xyz(pos.x, pos.y, 0.6),
                    CraterMark,
                ));
            }

            commands.entity(entity).despawn();
        }
    }
}

pub fn death_effect_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut DeathEffect, &mut Sprite, &mut Transform)>,
) {
    for (entity, mut fx, mut sprite, mut tf) in query.iter_mut() {
        fx.timer -= time.delta_secs();
        if fx.timer <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let progress = 1.0 - fx.timer / fx.max_time;
        tf.scale = Vec3::splat(1.0 + progress * 2.0);
        sprite.color = sprite.color.with_alpha((1.0 - progress) * 0.9);
    }
}

pub fn shrapnel_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Shrapnel, &mut Sprite, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut shrap, mut sprite, mut tf) in query.iter_mut() {
        shrap.timer -= dt;
        if shrap.timer <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        tf.translation.x += shrap.velocity.x * dt;
        tf.translation.y += shrap.velocity.y * dt;
        let alpha = shrap.timer / 0.3;
        sprite.color = sprite.color.with_alpha(alpha * 0.8);
    }
}

pub fn wave_completion_system(
    mut game: ResMut<GameData>,
    query: Query<&Enemy>,
) {
    if !game.wave_active || game.game_over { return; }

    let creep_type = match &game.current_creep_type {
        Some(ct) => ct.clone(),
        None => return,
    };

    let spawn_count = if creep_type.is_boss {
        1
    } else {
        (game.to_spawn_count * creep_type.spawn_ratio).ceil().max(1.0) as u32
    };

    if game.spawned >= spawn_count {
        let alive_count = query.iter().filter(|e| e.alive).count();
        if alive_count == 0 {
            game.wave_active = false;
            let mods = &game.game_mode.mods;
            game.wave_wait_timer = game.current_wave_time_override
                .unwrap_or(WAVE_WAIT_TIME * mods.wait_time_mult);
        }
    }
}

pub fn wave_auto_start_system(
    time: Res<Time>,
    mut game: ResMut<GameData>,
) {
    if game.wave_active || game.game_over { return; }
    game.wave_wait_timer -= time.delta_secs() * 1000.0;
    if game.wave_wait_timer <= 0.0 {
        game.start_wave();
    }
}

pub fn enemy_hp_bar_system(
    enemy_query: Query<(&Enemy, &Children)>,
    mut hp_bar_query: Query<(&mut Sprite, &mut Transform), With<EnemyHpBar>>,
) {
    for (enemy, children) in enemy_query.iter() {
        let ratio = (enemy.hp / enemy.max_hp).clamp(0.0, 1.0);
        let bar_w: f32 = if enemy.creep_type.is_boss { 22.0 } else { 16.0 };
        let bar_h: f32 = if enemy.creep_type.is_boss { 3.0 } else { 2.0 };

        if ratio < 1.0 {
            debug!("Enemy HP bar ratio: {:.2} (hp={:.0}/{:.0})", ratio, enemy.hp, enemy.max_hp);
        }

        // Second child is the fill bar
        let mut child_idx = 0;
        for child in children.iter() {
            if let Ok((mut sprite, mut tf)) = hp_bar_query.get_mut(child) {
                if child_idx == 1 {
                    // Fill bar: shrink width and shift left so bar drains from right
                    let new_w = bar_w * ratio;
                    sprite.custom_size = Some(Vec2::new(new_w, bar_h));
                    tf.translation.x = -(bar_w - new_w) * 0.5;
                    sprite.color = if ratio > 0.5 {
                        Color::srgb(0.0, 1.0, 0.0)
                    } else if ratio > 0.25 {
                        Color::srgb(1.0, 0.67, 0.0)
                    } else {
                        Color::srgb(1.0, 0.0, 0.0)
                    };
                }
                child_idx += 1;
            }
        }
    }
}

pub fn recalc_enemy_paths(
    mut game: ResMut<GameData>,
    mut query: Query<(&mut Enemy, &Transform)>,
) {
    if !game.paths_dirty { return; }
    game.paths_dirty = false;

    let goals_g = game.level_def.ground_goals.clone();
    let goals_a = game.level_def.air_goals.clone();

    for (mut enemy, transform) in query.iter_mut() {
        if !enemy.alive || enemy.reached_end() { continue; }
        let (cc, cr) = screen_to_grid(transform.translation.x, transform.translation.y);
        let cc = cc.clamp(0, MAP_COLS - 1);
        let cr = cr.clamp(0, MAP_ROWS - 1);

        let is_air = enemy.creep_type.layer == EnemyLayer::Air;
        let goals = if is_air { &goals_a } else { &goals_g };
        let walkable = if is_air { &game.walkable_air } else { &game.walkable_ground };

        // Temporarily make current cell walkable for pathing
        let was_walkable = walkable[cr as usize][cc as usize];
        // We can't mutate game.walkable_ground while borrowing game, so just attempt path
        let mut best_path: Option<Vec<(i32, i32)>> = None;
        let mut best_len = usize::MAX;
        for &(gc, gr) in goals {
            if let Some(path) = find_path(walkable, cc, cr, gc, gr) {
                if path.len() < best_len {
                    best_len = path.len();
                    best_path = Some(path);
                }
            } else if !was_walkable {
                // Try adjacent walkable cells
                for (dc, dr) in [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)] {
                    let nc = cc + dc;
                    let nr = cr + dr;
                    if (0..MAP_COLS).contains(&nc) && (0..MAP_ROWS).contains(&nr) && walkable[nr as usize][nc as usize]
                        && let Some(path) = find_path(walkable, nc, nr, gc, gr)
                        && path.len() + 1 < best_len
                    {
                        let mut full = vec![(cc, cr)];
                        full.extend(path);
                        best_len = full.len();
                        best_path = Some(full);
                    }
                }
            }
        }
        if let Some(path) = best_path {
            enemy.path = path;
            enemy.path_index = 1;
        }
    }
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            recalc_enemy_paths,
            wave_auto_start_system,
            enemy_spawning_system,
            enemy_movement_system,
            enemy_reach_base_system,
            enemy_death_cleanup_system,
            wave_completion_system,
            enemy_hp_bar_system,
            death_effect_system,
            shrapnel_system,
        ).chain().run_if(in_state(AppState::InGame)));
    }
}
