use bevy::prelude::*;
use crate::config::*;
use crate::enemies::Enemy;
use crate::game::GameData;
use crate::projectiles::{Projectile, BeamEffect, BombEffect};
use crate::AppState;
use rand::Rng;

#[derive(Component)]
pub struct Tower {
    pub def_index: usize,
    pub level: usize,
    pub cooldown: f32,
    pub col: i32,
    pub row: i32,
    pub total_invested: i32,
    pub turret_angle: f32,
    pub rotation_speed: f32,
}

#[derive(Component)]
pub struct MuzzleFlash {
    pub timer: f32,
}

impl Tower {
    pub fn can_upgrade(&self, defs: &[TowerDef]) -> bool {
        self.level < defs[self.def_index].levels.len() - 1
    }

    pub fn upgrade_cost(&self, defs: &[TowerDef]) -> i32 {
        if !self.can_upgrade(defs) { return 0; }
        defs[self.def_index].levels[self.level + 1].cost
    }

    pub fn sell_value(&self) -> i32 {
        (self.total_invested as f32 * CASH_VALUE_MULTIPLIER).floor() as i32
    }
}

pub fn tower_targeting_and_shooting_system(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<GameData>,
    mut tower_query: Query<(Entity, &mut Tower, &mut Transform)>,
    mut enemy_query: Query<(Entity, &mut Enemy, &Transform), Without<Tower>>,
) {
    if game.game_over { return; }
    let defs = tower_defs();
    let delta_ms = time.delta_secs() * 1000.0;

    for (_tower_entity, mut tower, mut tower_tf) in tower_query.iter_mut() {
        let def = &defs[tower.def_index];
        let st = &def.levels[tower.level];

        if def.key == "wall" || st.reload_time == 0.0 {
            continue;
        }

        tower.cooldown -= delta_ms;

        // Find best target: closest to goal (highest path_index)
        let tx = tower_tf.translation.x;
        let ty = tower_tf.translation.y;
        let turret_length = def.turret_length;

        let mut best_entity: Option<Entity> = None;
        let mut best_progress: i32 = -1;
        let mut best_pos = Vec2::ZERO;

        for (e_entity, enemy, e_tf) in enemy_query.iter() {
            if !enemy.alive { continue; }
            // Target filtering
            match st.targeting {
                TargetLayer::Ground => if enemy.creep_type.layer == EnemyLayer::Air { continue; },
                TargetLayer::Air => if enemy.creep_type.layer == EnemyLayer::Ground { continue; },
                TargetLayer::All => {},
            }
            let dx = e_tf.translation.x - tx;
            let dy = e_tf.translation.y - ty;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > st.range { continue; }
            // Feature 5: Minimum range check
            if turret_length > 0.0 && dist < turret_length { continue; }
            if enemy.path_index as i32 > best_progress {
                best_entity = Some(e_entity);
                best_progress = enemy.path_index as i32;
                best_pos = Vec2::new(e_tf.translation.x, e_tf.translation.y);
            }
        }

        let target_entity = match best_entity {
            Some(e) => e,
            None => continue,
        };

        // Feature 1: Turret rotation with acceleration
        let desired_angle = (best_pos.y - ty).atan2(best_pos.x - tx);
        let mut angle_diff = desired_angle - tower.turret_angle;
        // Normalize to [-PI, PI]
        while angle_diff > std::f32::consts::PI { angle_diff -= 2.0 * std::f32::consts::PI; }
        while angle_diff < -std::f32::consts::PI { angle_diff += 2.0 * std::f32::consts::PI; }

        let rotation_accel: f32 = 0.0125;
        let max_turret_rotation: f32 = 0.5;

        // Accelerate rotation toward target
        if angle_diff > 0.0 {
            tower.rotation_speed = (tower.rotation_speed + rotation_accel).min(max_turret_rotation);
        } else {
            tower.rotation_speed = (tower.rotation_speed - rotation_accel).max(-max_turret_rotation);
        }

        // Clamp step to not overshoot
        if tower.rotation_speed.abs() > angle_diff.abs() {
            tower.turret_angle = desired_angle;
            tower.rotation_speed = 0.0;
        } else {
            tower.turret_angle += tower.rotation_speed;
        }

        // Normalize turret_angle
        while tower.turret_angle > std::f32::consts::PI { tower.turret_angle -= 2.0 * std::f32::consts::PI; }
        while tower.turret_angle < -std::f32::consts::PI { tower.turret_angle += 2.0 * std::f32::consts::PI; }

        // Apply turret rotation to sprite
        tower_tf.rotation = Quat::from_rotation_z(tower.turret_angle);

        // Only fire when turret is facing target (within tolerance)
        let target_locked = angle_diff.abs() < 0.1;
        if !target_locked || tower.cooldown > 0.0 {
            continue;
        }

        let angle = tower.turret_angle;
        tower.cooldown = st.reload_time;

        // Feature 14: Fire from barrel tip
        let fire_offset = Vec2::from_angle(angle) * turret_length;
        let tower_pos = Vec2::new(tx, ty);
        let fire_pos = tower_pos + fire_offset;

        // Muzzle flash at barrel tip
        commands.spawn((
            Sprite {
                color: Color::srgba(1.0, 1.0, 0.8, 0.9),
                custom_size: Some(Vec2::splat(4.0)),
                ..default()
            },
            Transform::from_xyz(fire_pos.x, fire_pos.y, 8.0),
            MuzzleFlash { timer: 0.08 },
        ));

        if st.is_beam {
            // Beam: instant damage along line
            let beam_len = if st.beam_length > 0.0 { st.beam_length } else { st.range };
            commands.spawn(BeamEffect {
                start: fire_pos,
                end: best_pos,
                timer: 0.3,
                color: def.color,
            });

            let nx = (best_pos.x - tx) / (best_pos - tower_pos).length().max(0.001);
            let ny = (best_pos.y - ty) / (best_pos - tower_pos).length().max(0.001);

            for (_e_entity, mut enemy, e_tf) in enemy_query.iter_mut() {
                if !enemy.alive { continue; }
                match st.targeting {
                    TargetLayer::Ground => if enemy.creep_type.layer == EnemyLayer::Air { continue; },
                    TargetLayer::Air => if enemy.creep_type.layer == EnemyLayer::Ground { continue; },
                    TargetLayer::All => {},
                }
                let ex = e_tf.translation.x - tx;
                let ey = e_tf.translation.y - ty;
                let proj = ex * nx + ey * ny;
                if proj < 0.0 || proj > beam_len { continue; }
                let perp = (ex * ny - ey * nx).abs();
                if perp <= TILE_SIZE as f32 {
                    apply_damage(&mut enemy, st.damage, st.critical_chance);
                }
            }
        } else if def.projectile_type == ProjectileType::Bomb {
            // Bomb: instant splash around tower
            commands.spawn(BombEffect {
                pos: tower_pos,
                radius: st.splash_radius,
                timer: 0.4,
                color: def.color,
            });

            for (_e_entity, mut enemy, e_tf) in enemy_query.iter_mut() {
                if !enemy.alive { continue; }
                match st.targeting {
                    TargetLayer::Ground => if enemy.creep_type.layer == EnemyLayer::Air { continue; },
                    TargetLayer::Air => if enemy.creep_type.layer == EnemyLayer::Ground { continue; },
                    TargetLayer::All => {},
                }
                let d = Vec2::new(e_tf.translation.x - tx, e_tf.translation.y - ty).length();
                if d <= st.splash_radius {
                    apply_damage(&mut enemy, st.damage, st.critical_chance);
                    if st.slow_ratio > 0.0 && st.slow_duration > 0.0 {
                        enemy.slow_timer = enemy.slow_timer.max(st.slow_duration);
                        enemy.speed = enemy.base_speed * st.slow_ratio;
                    }
                }
            }
        } else if st.is_flame {
            // Flame: instant splash at end of flame cone
            let mut rng = rand::rng();
            let a = angle + (rng.random::<f32>() - 0.5) * 0.25;
            let ex = fire_pos.x + a.cos() * st.range;
            let ey = fire_pos.y + a.sin() * st.range;

            // Spawn a short-lived flame visual projectile
            commands.spawn((
                Sprite {
                    color: Color::srgba(1.0, 0.5, 0.0, 0.8),
                    custom_size: Some(Vec2::splat(6.0)),
                    ..default()
                },
                Transform::from_xyz(fire_pos.x, fire_pos.y, 6.0),
                Projectile {
                    damage: 0.0, // damage applied directly
                    target_entity: None,
                    target_pos: Vec2::new(ex, ey),
                    velocity: st.velocity * TILE_SIZE as f32 * 0.3,
                    splash_radius: 0.0,
                    tracking: false,
                    falloff: false,
                    critical_chance: 0.0,
                    targeting: st.targeting,
                    is_flame: true,
                    tower_color: def.color,
                    lifetime: 3.0,
                },
            ));

            for (_e_entity, mut enemy, e_tf) in enemy_query.iter_mut() {
                if !enemy.alive { continue; }
                match st.targeting {
                    TargetLayer::Ground => if enemy.creep_type.layer == EnemyLayer::Air { continue; },
                    TargetLayer::Air => if enemy.creep_type.layer == EnemyLayer::Ground { continue; },
                    TargetLayer::All => {},
                }
                let d = Vec2::new(e_tf.translation.x - ex, e_tf.translation.y - ey).length();
                if d <= st.splash_radius {
                    apply_damage(&mut enemy, st.damage, st.critical_chance);
                }
            }
        } else if st.shots_per_salvo > 1 {
            // Salvo: multiple projectiles with angle spread
            let count = st.shots_per_salvo;
            let spread = st.angle_spread;
            for i in 0..count {
                let a = angle + (i as f32 - (count - 1) as f32 / 2.0) * spread;
                let px = fire_pos.x + a.cos() * st.range;
                let py = fire_pos.y + a.sin() * st.range;
                commands.spawn((
                    Sprite {
                        color: Color::srgb(def.color[0], def.color[1], def.color[2]),
                        custom_size: Some(Vec2::splat(4.0)),
                        ..default()
                    },
                    Transform::from_xyz(fire_pos.x, fire_pos.y, 6.0),
                    Projectile {
                        damage: st.damage,
                        target_entity: None,
                        target_pos: Vec2::new(px, py),
                        velocity: st.velocity * TILE_SIZE as f32 * 0.3,
                        splash_radius: st.splash_radius,
                        tracking: false,
                        falloff: st.falloff,
                        critical_chance: st.critical_chance,
                        targeting: st.targeting,
                        is_flame: false,
                        tower_color: def.color,
                        lifetime: 3.0,
                    },
                ));
            }
        } else if st.splash_radius > 0.0 {
            // Splash projectile
            commands.spawn((
                Sprite {
                    color: Color::srgb(def.color[0], def.color[1], def.color[2]),
                    custom_size: Some(Vec2::splat(5.0)),
                    ..default()
                },
                Transform::from_xyz(fire_pos.x, fire_pos.y, 6.0),
                Projectile {
                    damage: st.damage,
                    target_entity: Some(target_entity),
                    target_pos: best_pos,
                    velocity: st.velocity * TILE_SIZE as f32 * 0.3,
                    splash_radius: st.splash_radius,
                    tracking: st.tracking,
                    falloff: st.falloff,
                    critical_chance: st.critical_chance,
                    targeting: st.targeting,
                    is_flame: false,
                    tower_color: def.color,
                    lifetime: 3.0,
                },
            ));
        } else {
            // Direct bullet
            commands.spawn((
                Sprite {
                    color: Color::srgb(def.color[0], def.color[1], def.color[2]),
                    custom_size: Some(Vec2::splat(4.0)),
                    ..default()
                },
                Transform::from_xyz(fire_pos.x, fire_pos.y, 6.0),
                Projectile {
                    damage: st.damage,
                    target_entity: Some(target_entity),
                    target_pos: best_pos,
                    velocity: st.velocity * TILE_SIZE as f32 * 0.3,
                    splash_radius: 0.0,
                    tracking: st.tracking,
                    falloff: false,
                    critical_chance: st.critical_chance,
                    targeting: st.targeting,
                    is_flame: false,
                    tower_color: def.color,
                    lifetime: 3.0,
                },
            ));
        }
    }
}

fn apply_damage(enemy: &mut Enemy, damage: f32, critical_chance: f32) {
    let mut dmg = damage;
    if critical_chance > 0.0 {
        let mut rng = rand::rng();
        if rng.random::<f32>() <= critical_chance {
            dmg *= 2.0;
        }
    }
    enemy.hp -= dmg;
    if enemy.hp <= 0.0 {
        enemy.alive = false;
    }
}

pub fn muzzle_flash_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut MuzzleFlash, &mut Sprite, &mut Transform)>,
) {
    for (entity, mut flash, mut sprite, mut tf) in query.iter_mut() {
        flash.timer -= time.delta_secs();
        if flash.timer <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let progress = 1.0 - flash.timer / 0.08;
        tf.scale = Vec3::splat(1.0 + progress * 0.5);
        sprite.color = sprite.color.with_alpha(1.0 - progress);
    }
}

pub struct TowerPlugin;

impl Plugin for TowerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            tower_targeting_and_shooting_system,
            muzzle_flash_system,
        ).run_if(in_state(AppState::InGame)));
    }
}
