use bevy::prelude::*;
use crate::config::*;
use crate::enemies::Enemy;
use crate::AppState;
use rand::Rng;

#[derive(Component)]
pub struct Projectile {
    pub damage: f32,
    pub target_entity: Option<Entity>,
    pub target_pos: Vec2,
    pub velocity: f32,
    pub splash_radius: f32,
    pub tracking: bool,
    pub falloff: bool,
    pub critical_chance: f32,
    pub targeting: TargetLayer,
    pub is_flame: bool,
    pub tower_color: [f32; 3],
    pub lifetime: f32,
}

#[derive(Component)]
pub struct TrailParticle {
    pub timer: f32,
    pub max_time: f32,
}

#[derive(Component)]
pub struct BeamEffect {
    pub start: Vec2,
    pub end: Vec2,
    pub timer: f32,
    pub color: [f32; 3],
}

#[derive(Component)]
pub struct BombEffect {
    pub pos: Vec2,
    pub radius: f32,
    pub timer: f32,
    pub color: [f32; 3],
}

#[derive(Component)]
pub struct ExplosionEffect {
    pub timer: f32,
}

pub fn projectile_movement_system(
    mut commands: Commands,
    time: Res<Time>,
    mut proj_query: Query<(Entity, &mut Projectile, &mut Transform)>,
    mut enemy_query: Query<(Entity, &mut Enemy, &Transform), Without<Projectile>>,
) {
    let dt = time.delta_secs();
    let max_rotation: f32 = 0.157; // Max turn rate per frame for tracking projectiles
    let bounce_range_limit: f32 = 150.0;

    for (proj_entity, mut proj, mut proj_tf) in proj_query.iter_mut() {
        // Despawn projectiles that have lived too long (prevents strays flying forever)
        proj.lifetime -= dt;
        if proj.lifetime <= 0.0 {
            commands.entity(proj_entity).despawn();
            continue;
        }

        // Feature 2: Tracking with turn rate limit and re-acquisition
        if proj.tracking {
            let target_alive = if let Some(te) = proj.target_entity {
                if let Ok((_e, enemy, e_tf)) = enemy_query.get(te) {
                    if enemy.alive {
                        proj.target_pos = Vec2::new(e_tf.translation.x, e_tf.translation.y);
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            } else {
                false
            };

            // Re-acquire target if current target is dead/despawned
            if !target_alive {
                let proj_pos = Vec2::new(proj_tf.translation.x, proj_tf.translation.y);
                let mut best_entity: Option<Entity> = None;
                let mut best_dist = f32::MAX;
                for (e_entity, enemy, e_tf) in enemy_query.iter() {
                    if !enemy.alive { continue; }
                    match proj.targeting {
                        TargetLayer::Ground => if enemy.creep_type.layer == EnemyLayer::Air { continue; },
                        TargetLayer::Air => if enemy.creep_type.layer == EnemyLayer::Ground { continue; },
                        TargetLayer::All => {},
                    }
                    let d = Vec2::new(e_tf.translation.x - proj_pos.x, e_tf.translation.y - proj_pos.y).length();
                    if d <= bounce_range_limit && d < best_dist {
                        best_dist = d;
                        best_entity = Some(e_entity);
                    }
                }
                if let Some(new_target) = best_entity {
                    proj.target_entity = Some(new_target);
                    if let Ok((_e, _enemy, e_tf)) = enemy_query.get(new_target) {
                        proj.target_pos = Vec2::new(e_tf.translation.x, e_tf.translation.y);
                    }
                }
            }
        }

        let dx = proj.target_pos.x - proj_tf.translation.x;
        let dy = proj.target_pos.y - proj_tf.translation.y;
        let dist = (dx * dx + dy * dy).sqrt();
        let step = proj.velocity * dt * GAME_FPS;

        // Feature 2: Rotate projectile sprite to match flight direction
        if dist > 0.5 {
            let desired_angle = dy.atan2(dx);
            if proj.tracking {
                // Apply turn rate limit
                let current_angle = proj_tf.rotation.to_euler(EulerRot::ZYX).0;
                let mut angle_diff = desired_angle - current_angle;
                while angle_diff > std::f32::consts::PI { angle_diff -= 2.0 * std::f32::consts::PI; }
                while angle_diff < -std::f32::consts::PI { angle_diff += 2.0 * std::f32::consts::PI; }
                let clamped = angle_diff.clamp(-max_rotation, max_rotation);
                let new_angle = current_angle + clamped;
                proj_tf.rotation = Quat::from_rotation_z(new_angle);

                // Update velocity direction based on clamped angle
                let move_dx = new_angle.cos();
                let move_dy = new_angle.sin();
                proj_tf.translation.x += move_dx * step;
                proj_tf.translation.y += move_dy * step;

                // Recalculate dist for arrival check below using new position
                let new_dx = proj.target_pos.x - proj_tf.translation.x;
                let new_dy = proj.target_pos.y - proj_tf.translation.y;
                let new_dist = (new_dx * new_dx + new_dy * new_dy).sqrt();
                if new_dist > step && new_dist >= 2.0 {
                    // Spawn trail particle
                    if !proj.is_flame {
                        commands.spawn((
                            Sprite {
                                color: Color::srgba(0.7, 0.7, 0.7, 0.2),
                                custom_size: Some(Vec2::splat(1.5)),
                                ..default()
                            },
                            Transform::from_xyz(proj_tf.translation.x, proj_tf.translation.y, 5.5),
                            TrailParticle { timer: 0.1, max_time: 0.1 },
                        ));
                    }
                    continue;
                }
                // Fall through to arrival handling
            } else {
                proj_tf.rotation = Quat::from_rotation_z(desired_angle);
            }
        }

        if dist <= step || dist < 2.0 {
            // Arrived at target
            if proj.is_flame {
                // Flame projectiles just disappear
                commands.entity(proj_entity).despawn();
                continue;
            }

            if proj.splash_radius > 0.0 {
                // Apply splash damage
                let cx = proj.target_pos.x;
                let cy = proj.target_pos.y;
                for (_e, mut enemy, e_tf) in enemy_query.iter_mut() {
                    if !enemy.alive { continue; }
                    match proj.targeting {
                        TargetLayer::Ground => if enemy.creep_type.layer == EnemyLayer::Air { continue; },
                        TargetLayer::Air => if enemy.creep_type.layer == EnemyLayer::Ground { continue; },
                        TargetLayer::All => {},
                    }
                    let d = Vec2::new(e_tf.translation.x - cx, e_tf.translation.y - cy).length();
                    if d <= proj.splash_radius {
                        let falloff = if proj.falloff { 1.0 - (d / proj.splash_radius) * 0.5 } else { 1.0 };
                        let mut dmg = (proj.damage * falloff).floor();
                        if proj.critical_chance > 0.0 {
                            let mut rng = rand::rng();
                            if rng.random::<f32>() <= proj.critical_chance {
                                dmg *= 2.0;
                            }
                        }
                        enemy.hp -= dmg;
                        if enemy.hp <= 0.0 {
                            enemy.alive = false;
                        }
                    }
                }

                // Spawn explosion effect
                commands.spawn((
                    Sprite {
                        color: Color::srgba(proj.tower_color[0], proj.tower_color[1], proj.tower_color[2], 0.6),
                        custom_size: Some(Vec2::splat(proj.splash_radius * 0.5)),
                        ..default()
                    },
                    Transform::from_xyz(cx, cy, 7.0),
                    ExplosionEffect { timer: 0.3 },
                ));
            } else {
                // Direct hit on target
                if let Some(te) = proj.target_entity
                    && let Ok((_e, mut enemy, _e_tf)) = enemy_query.get_mut(te)
                    && enemy.alive
                {
                    let mut dmg = proj.damage;
                    if proj.critical_chance > 0.0 {
                        let mut rng = rand::rng();
                        if rng.random::<f32>() <= proj.critical_chance {
                            dmg *= 2.0;
                        }
                    }
                    enemy.hp -= dmg;
                    if enemy.hp <= 0.0 {
                        enemy.alive = false;
                    }
                }
            }

            commands.entity(proj_entity).despawn();
        } else {
            // Feature 8: Spawn trail for non-flame projectiles
            if !proj.is_flame {
                commands.spawn((
                    Sprite {
                        color: Color::srgba(0.7, 0.7, 0.7, 0.2),
                        custom_size: Some(Vec2::splat(1.5)),
                        ..default()
                    },
                    Transform::from_xyz(proj_tf.translation.x, proj_tf.translation.y, 5.5),
                    TrailParticle { timer: 0.1, max_time: 0.1 },
                ));
            }
            proj_tf.translation.x += (dx / dist) * step;
            proj_tf.translation.y += (dy / dist) * step;
        }
    }
}

pub fn beam_effect_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut BeamEffect)>,
    mut gizmos: Gizmos,
) {
    for (entity, mut beam) in query.iter_mut() {
        beam.timer -= time.delta_secs();
        if beam.timer <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = beam.timer / 0.3;
        let color = Color::srgba(beam.color[0], beam.color[1], beam.color[2], alpha * 0.8);
        gizmos.line_2d(beam.start, beam.end, color);
        // Draw a thicker line by drawing multiple
        let perp = (beam.end - beam.start).perp().normalize_or_zero() * 1.5;
        gizmos.line_2d(beam.start + perp, beam.end + perp, color);
        gizmos.line_2d(beam.start - perp, beam.end - perp, color);
    }
}

pub fn bomb_effect_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut BombEffect)>,
    mut gizmos: Gizmos,
) {
    for (entity, mut bomb) in query.iter_mut() {
        bomb.timer -= time.delta_secs();
        if bomb.timer <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let progress = 1.0 - bomb.timer / 0.4;
        let r = bomb.radius * progress;
        let alpha = 1.0 - progress;
        let color = Color::srgba(bomb.color[0], bomb.color[1], bomb.color[2], alpha * 0.5);
        gizmos.circle_2d(bomb.pos, r, color);
    }
}

pub fn explosion_effect_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut ExplosionEffect, &mut Sprite, &mut Transform)>,
) {
    for (entity, mut fx, mut sprite, mut tf) in query.iter_mut() {
        let initial_timer = fx.timer;
        fx.timer -= time.delta_secs();
        if fx.timer <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        // For the first half, expand slightly; then fade out
        let total = if initial_timer > 0.5 { initial_timer } else { 0.5 };
        let progress = 1.0 - fx.timer / total;
        let scale = 1.0 + progress * 0.3;
        tf.scale = Vec3::splat(scale);
        sprite.color = sprite.color.with_alpha((1.0 - progress).max(0.0));
    }
}

pub fn trail_particle_system(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut TrailParticle, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (entity, mut trail, mut sprite) in query.iter_mut() {
        trail.timer -= dt;
        if trail.timer <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = (trail.timer / trail.max_time) * 0.2;
        sprite.color = sprite.color.with_alpha(alpha);
    }
}

pub struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (
            projectile_movement_system,
            beam_effect_system,
            bomb_effect_system,
            explosion_effect_system,
            trail_particle_system,
        ).run_if(in_state(AppState::InGame)));
    }
}
