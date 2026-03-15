use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::config::*;
use crate::enemies::Enemy;
use crate::game::GameData;
use crate::pathfinding::would_block_path;
use crate::towers::Tower;
use crate::AppState;

#[derive(Resource, Default)]
pub struct GhostOverlay;

#[derive(Component)]
pub struct SelectionIndicator;

/// Marker component for the ghost tower sprite shown at the cursor during placement.
#[derive(Component)]
pub struct GhostTowerSprite;

pub fn keyboard_input_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<GameData>,
    mut time: ResMut<Time<Virtual>>,
) {
    // Feature 9: Speed controls (always available, even during game over)
    if keys.just_pressed(KeyCode::KeyP) {
        if time.is_paused() {
            time.unpause();
        } else {
            time.pause();
        }
    }
    if keys.just_pressed(KeyCode::KeyF) {
        if time.relative_speed() > 1.5 {
            time.set_relative_speed(1.0);
        } else {
            time.set_relative_speed(2.0);
        }
    }

    if game.game_over { return; }

    let defs = tower_defs();
    let specials = special_weapon_defs();

    // Tower hotkeys 1-9
    for (i, def) in defs.iter().enumerate() {
        let key = match def.hotkey {
            "1" => KeyCode::Digit1,
            "2" => KeyCode::Digit2,
            "3" => KeyCode::Digit3,
            "4" => KeyCode::Digit4,
            "5" => KeyCode::Digit5,
            "6" => KeyCode::Digit6,
            "7" => KeyCode::Digit7,
            "8" => KeyCode::Digit8,
            "9" => KeyCode::Digit9,
            "Q" => KeyCode::KeyQ,
            _ => continue,
        };
        if keys.just_pressed(key) {
            game.selected_tower_def_index = Some(i);
            game.selected_special_index = None;
            game.selected_placed_tower = None;
        }
    }

    // Special weapon hotkeys
    for (i, sw) in specials.iter().enumerate() {
        let key = match sw.hotkey {
            "W" => KeyCode::KeyW,
            "E" => KeyCode::KeyE,
            "R" => KeyCode::KeyR,
            _ => continue,
        };
        if keys.just_pressed(key) {
            game.selected_special_index = Some(i);
            game.selected_tower_def_index = None;
            game.selected_placed_tower = None;
        }
    }

    // U = upgrade
    if keys.just_pressed(KeyCode::KeyU) {
        // Handled in upgrade system
    }

    // S = sell
    if keys.just_pressed(KeyCode::KeyS) {
        // Handled in sell system
    }

    // Space/Esc = clear selection
    if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Escape) {
        game.selected_tower_def_index = None;
        game.selected_special_index = None;
        game.selected_placed_tower = None;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn mouse_click_system(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    mut game: ResMut<GameData>,
    tower_query: Query<(Entity, &Tower)>,
    mut enemy_query: Query<&mut Enemy>,
    asset_server: Res<AssetServer>,
    selection_query: Query<Entity, With<SelectionIndicator>>,
) {
    if game.game_over { return; }
    if !buttons.just_pressed(MouseButton::Left) { return; }

    let window = match window_query.single() {
        Ok(w) => w,
        Err(_) => return,
    };

    let (camera, camera_tf) = match camera_query.single() {
        Ok(c) => c,
        Err(_) => return,
    };

    let cursor_pos = match window.cursor_position() {
        Some(pos) => pos,
        None => return,
    };

    let world_pos = match camera.viewport_to_world_2d(camera_tf, cursor_pos) {
        Ok(pos) => pos,
        Err(_) => return,
    };

    // Check if click is in HUD area
    if world_pos.y < -(GAME_AREA_HEIGHT as f32) {
        return;
    }

    let (col, row) = screen_to_grid(world_pos.x, world_pos.y);

    // Debug logging for tower placement diagnosis
    info!(
        "mouse_click: world=({:.1}, {:.1}) col={} row={} in_bounds={} grid_val={} gold={:.0} sel_def={:?} sel_special={:?}",
        world_pos.x, world_pos.y, col, row,
        (0..MAP_COLS).contains(&col) && (0..MAP_ROWS).contains(&row),
        if (0..MAP_COLS).contains(&col) && (0..MAP_ROWS).contains(&row) {
            game.grid[row as usize][col as usize]
        } else { 255 },
        game.gold,
        game.selected_tower_def_index,
        game.selected_special_index,
    );

    if !(0..MAP_COLS).contains(&col) || !(0..MAP_ROWS).contains(&row) {
        return;
    }

    // Clear selection indicators
    for entity in selection_query.iter() {
        commands.entity(entity).despawn();
    }

    // Special weapon use
    if let Some(sw_idx) = game.selected_special_index {
        let specials = special_weapon_defs();
        if sw_idx < specials.len() {
            let sw = &specials[sw_idx];
            if game.gold < sw.cost as f32 {
                return;
            }
            game.gold -= sw.cost as f32;

            // Apply special weapon effects
            let px = world_pos.x;
            let py = world_pos.y;
            for enemy in enemy_query.iter_mut() {
                if !enemy.alive { continue; }
                // We need enemy position but can't easily get it here without Transform
                // This is handled via a separate system below
            }
            // Spawn effect marker — use full radius diameter and higher alpha for visibility
            commands.spawn((
                Sprite {
                    color: Color::srgba(sw.color[0], sw.color[1], sw.color[2], 0.7),
                    custom_size: Some(Vec2::splat(sw.radius * 2.0)),
                    ..default()
                },
                Transform::from_xyz(px, py, 7.0),
                crate::projectiles::ExplosionEffect { timer: 0.8 },
                SpecialWeaponMarker {
                    damage: sw.damage,
                    radius: sw.radius,
                    slow_ratio: sw.slow_ratio,
                    slow_duration: sw.slow_duration,
                    falloff: sw.falloff,
                },
            ));
        }
        return;
    }

    // Check if clicking on existing tower — show its info but keep tower def selected
    for (entity, tower) in tower_query.iter() {
        if tower.col == col && tower.row == row {
            game.selected_placed_tower = Some(entity);
            // Don't clear selected_tower_def_index — user can still place after inspecting

            // Draw selection indicator
            let (sx, sy) = grid_to_screen(col, row);
            commands.spawn((
                Sprite {
                    color: Color::srgba(1.0, 1.0, 0.0, 0.3),
                    custom_size: Some(Vec2::splat(TILE_SIZE as f32 + 2.0)),
                    ..default()
                },
                Transform::from_xyz(sx, sy, 7.0),
                SelectionIndicator,
            ));
            return;
        }
    }

    // Place tower — clear placed tower selection when placing on empty ground
    game.selected_placed_tower = None;
    if let Some(def_idx) = game.selected_tower_def_index {
        let defs = tower_defs();
        if def_idx >= defs.len() { return; }
        let def = &defs[def_idx];

        if !(0..MAP_ROWS).contains(&row) || !(0..MAP_COLS).contains(&col) {
            info!("placement_fail: out of bounds col={} row={}", col, row);
            return;
        }
        if game.grid[row as usize][col as usize] != TILE_EMPTY {
            info!("placement_fail: cell not empty, val={}", game.grid[row as usize][col as usize]);
            return;
        }
        if game.gold < def.levels[0].cost as f32 {
            info!("placement_fail: not enough gold, have={:.0} need={}", game.gold, def.levels[0].cost);
            return;
        }

        // Check tower limit
        if let Some(limit) = game.game_mode.mods.tower_limit
            && def.key != "wall"
        {
            let count = tower_query.iter().filter(|(_, t)| {
                let d = &defs[t.def_index];
                d.key != "wall"
            }).count() as u32;
            if count >= limit {
                info!("placement_fail: tower limit reached, count={} limit={}", count, limit);
                return;
            }
        }

        // Check path blocking
        let spawns = game.level_def.ground_spawns.clone();
        let goals = game.level_def.ground_goals.clone();
        if would_block_path(
            &mut game.walkable_ground,
            col, row,
            &spawns,
            &goals,
        ) {
            info!("placement_fail: would block path at col={} row={}", col, row);
            return;
        }

        game.gold -= def.levels[0].cost as f32;
        game.grid[row as usize][col as usize] = if def.key == "wall" { TILE_WALL } else { TILE_TOWER };
        game.walkable_ground[row as usize][col as usize] = false;
        game.paths_dirty = true;

        let (sx, sy) = grid_to_screen(col, row);
        let texture: Handle<Image> = asset_server.load(format!("towers/{}.png", def.levels[0].skin_name));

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
                total_invested: def.levels[0].cost,
                turret_angle: 0.0,
                rotation_speed: 0.0,
            },
        ));
    }
}

#[derive(Component)]
pub struct SpecialWeaponMarker {
    pub damage: f32,
    pub radius: f32,
    pub slow_ratio: f32,
    pub slow_duration: f32,
    pub falloff: bool,
}

pub fn special_weapon_apply_system(
    mut commands: Commands,
    query: Query<(Entity, &SpecialWeaponMarker, &Transform)>,
    mut enemy_query: Query<(&mut Enemy, &Transform), Without<SpecialWeaponMarker>>,
) {
    for (entity, sw, sw_tf) in query.iter() {
        let px = sw_tf.translation.x;
        let py = sw_tf.translation.y;

        for (mut enemy, e_tf) in enemy_query.iter_mut() {
            if !enemy.alive { continue; }
            let d = Vec2::new(e_tf.translation.x - px, e_tf.translation.y - py).length();
            if d <= sw.radius {
                if sw.slow_ratio > 0.0 && sw.slow_duration > 0.0 {
                    enemy.slow_timer = enemy.slow_timer.max(sw.slow_duration);
                    enemy.speed = enemy.base_speed * sw.slow_ratio;
                }
                if sw.damage > 0.0 {
                    let falloff = if sw.falloff { 1.0 - (d / sw.radius) * 0.4 } else { 1.0 };
                    let dmg = (sw.damage * falloff).floor();
                    enemy.hp -= dmg;
                    if enemy.hp <= 0.0 {
                        enemy.alive = false;
                    }
                }
            }
        }

        // Remove the marker component so it doesn't apply again
        commands.entity(entity).remove::<SpecialWeaponMarker>();
    }
}

pub fn upgrade_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<GameData>,
    mut tower_query: Query<&mut Tower>,
    asset_server: Res<AssetServer>,
    mut sprite_query: Query<&mut Sprite>,
) {
    let btn_requested = game.upgrade_requested;
    game.upgrade_requested = false;
    if !keys.just_pressed(KeyCode::KeyU) && !btn_requested { return; }
    let entity = match game.selected_placed_tower {
        Some(e) => e,
        None => return,
    };
    let defs = tower_defs();
    if let Ok(mut tower) = tower_query.get_mut(entity) {
        if !tower.can_upgrade(&defs) { return; }
        let cost = tower.upgrade_cost(&defs);
        if game.gold < cost as f32 { return; }
        game.gold -= cost as f32;
        tower.total_invested += cost;
        tower.level += 1;

        // Update sprite
        let new_skin = defs[tower.def_index].levels[tower.level].skin_name;
        if let Ok(mut sprite) = sprite_query.get_mut(entity) {
            sprite.image = asset_server.load(format!("towers/{}.png", new_skin));
        }
    }
}

pub fn sell_system(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<GameData>,
    tower_query: Query<&Tower>,
    selection_query: Query<Entity, With<SelectionIndicator>>,
) {
    let btn_requested = game.sell_requested;
    game.sell_requested = false;
    if !keys.just_pressed(KeyCode::KeyS) && !btn_requested { return; }
    let entity = match game.selected_placed_tower {
        Some(e) => e,
        None => return,
    };
    if let Ok(tower) = tower_query.get(entity) {
        game.gold += tower.sell_value() as f32;
        game.grid[tower.row as usize][tower.col as usize] = TILE_EMPTY;
        game.walkable_ground[tower.row as usize][tower.col as usize] = true;
        game.paths_dirty = true;
        commands.entity(entity).despawn();
        game.selected_placed_tower = None;

        for sel in selection_query.iter() {
            commands.entity(sel).despawn();
        }
    }
}

pub fn send_wave_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<GameData>,
) {
    // Enter key or N key to send wave early
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::KeyN) {
        game.start_wave();
    }
}

pub fn ghost_overlay_system(
    window_query: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    game: Res<GameData>,
    mut gizmos: Gizmos,
    tower_query: Query<(&Tower, &Transform)>,
) {
    if game.game_over { return; }

    // Draw selection highlight on selected placed tower
    if let Some(selected_entity) = game.selected_placed_tower
        && let Ok((tower, tower_tf)) = tower_query.get(selected_entity)
    {
        let pos = Vec2::new(tower_tf.translation.x, tower_tf.translation.y);
        let defs = tower_defs();
        let def = &defs[tower.def_index];
        let st = &def.levels[tower.level];

        // Yellow rectangle outline around the tower — two rects for border effect
        gizmos.rect_2d(
            Isometry2d::from_translation(pos),
            Vec2::splat(TILE_SIZE as f32 + 4.0),
            Color::srgba(1.0, 1.0, 0.0, 0.6),
        );
        gizmos.rect_2d(
            Isometry2d::from_translation(pos),
            Vec2::splat(TILE_SIZE as f32 + 2.0),
            Color::srgba(1.0, 1.0, 0.0, 1.0),
        );

        // Semi-transparent range circle with filled inner
        if st.range > 0.0 {
            gizmos.circle_2d(pos, st.range, Color::srgba(1.0, 1.0, 1.0, 0.2));
            // Filled circle approximation via concentric rings
            gizmos.circle_2d(pos, st.range * 0.97, Color::srgba(1.0, 1.0, 1.0, 0.15));
            gizmos.circle_2d(pos, st.range * 0.7, Color::srgba(1.0, 1.0, 1.0, 0.05));
            gizmos.circle_2d(pos, st.range * 0.4, Color::srgba(1.0, 1.0, 1.0, 0.05));
        }
    }

    let window = match window_query.single() {
        Ok(w) => w,
        Err(_) => return,
    };
    let (camera, camera_tf) = match camera_query.single() {
        Ok(c) => c,
        Err(_) => return,
    };
    let cursor_pos = match window.cursor_position() {
        Some(pos) => pos,
        None => return,
    };
    let world_pos = match camera.viewport_to_world_2d(camera_tf, cursor_pos) {
        Ok(pos) => pos,
        Err(_) => return,
    };

    if world_pos.y < -(GAME_AREA_HEIGHT as f32) { return; }

    let (col, row) = screen_to_grid(world_pos.x, world_pos.y);
    if !(1..MAP_COLS - 1).contains(&col) || !(1..MAP_ROWS - 1).contains(&row) { return; }

    // Special weapon radius preview — draw multiple concentric circles for visibility
    if let Some(sw_idx) = game.selected_special_index {
        let specials = special_weapon_defs();
        if sw_idx < specials.len() {
            let sw = &specials[sw_idx];
            let color_outer = Color::srgba(sw.color[0], sw.color[1], sw.color[2], 0.6);
            let color_mid = Color::srgba(sw.color[0], sw.color[1], sw.color[2], 0.3);
            let color_inner = Color::srgba(sw.color[0], sw.color[1], sw.color[2], 0.15);
            gizmos.circle_2d(world_pos, sw.radius, color_outer);
            gizmos.circle_2d(world_pos, sw.radius * 0.97, color_mid);
            gizmos.circle_2d(world_pos, sw.radius * 0.7, color_inner);
            gizmos.circle_2d(world_pos, sw.radius * 0.4, color_inner);
        }
        return;
    }

    // Tower placement ghost (gizmo overlay — the sprite ghost is handled by ghost_sprite_system)
    if let Some(def_idx) = game.selected_tower_def_index {
        let defs = tower_defs();
        if def_idx >= defs.len() { return; }
        let def = &defs[def_idx];

        let can_build = (0..MAP_ROWS).contains(&row) && (0..MAP_COLS).contains(&col)
            && game.grid[row as usize][col as usize] == TILE_EMPTY;
        let affordable = game.gold >= def.levels[0].cost as f32;
        let valid = can_build && affordable;

        let (cx, cy) = grid_to_screen(col, row);

        let color = if valid {
            Color::srgba(0.0, 0.8, 0.0, 0.25)
        } else {
            Color::srgba(0.8, 0.0, 0.0, 0.25)
        };

        gizmos.rect_2d(
            Isometry2d::from_translation(Vec2::new(cx, cy)),
            Vec2::splat(TILE_SIZE as f32),
            color,
        );

        if valid && def.levels[0].range > 0.0 {
            gizmos.circle_2d(Vec2::new(cx, cy), def.levels[0].range, Color::srgba(1.0, 1.0, 1.0, 0.1));
        }
    }
}

/// Manages a persistent ghost tower sprite entity that follows the cursor during tower placement.
#[allow(clippy::too_many_arguments)]
pub fn ghost_sprite_system(
    mut commands: Commands,
    window_query: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    game: Res<GameData>,
    asset_server: Res<AssetServer>,
    mut ghost_query: Query<(Entity, &mut Transform, &mut Sprite, &mut Visibility), With<GhostTowerSprite>>,
) {
    // If no tower def is selected, despawn ghost
    let def_idx = match game.selected_tower_def_index {
        Some(idx) => idx,
        None => {
            for (entity, _, _, _) in ghost_query.iter() {
                commands.entity(entity).despawn();
            }
            return;
        }
    };

    if game.game_over {
        for (entity, _, _, _) in ghost_query.iter() {
            commands.entity(entity).despawn();
        }
        return;
    }

    let defs = tower_defs();
    if def_idx >= defs.len() { return; }
    let def = &defs[def_idx];
    let skin_name = def.levels[0].skin_name;

    // Get cursor world position
    let world_pos = (|| -> Option<Vec2> {
        let window = window_query.single().ok()?;
        let (camera, camera_tf) = camera_query.single().ok()?;
        let cursor_pos = window.cursor_position()?;
        camera.viewport_to_world_2d(camera_tf, cursor_pos).ok()
    })();

    let world_pos = match world_pos {
        Some(p) => p,
        None => {
            // Hide ghost if no cursor
            for (_, _, _, mut vis) in ghost_query.iter_mut() {
                *vis = Visibility::Hidden;
            }
            return;
        }
    };

    if world_pos.y < -(GAME_AREA_HEIGHT as f32) {
        for (_, _, _, mut vis) in ghost_query.iter_mut() {
            *vis = Visibility::Hidden;
        }
        return;
    }

    let (col, row) = screen_to_grid(world_pos.x, world_pos.y);
    if !(1..MAP_COLS - 1).contains(&col) || !(1..MAP_ROWS - 1).contains(&row) {
        for (_, _, _, mut vis) in ghost_query.iter_mut() {
            *vis = Visibility::Hidden;
        }
        return;
    }

    let (cx, cy) = grid_to_screen(col, row);
    let texture: Handle<Image> = asset_server.load(format!("towers/{}.png", skin_name));

    if let Some((_, mut tf, mut sprite, mut vis)) = ghost_query.iter_mut().next() {
        // Update existing ghost entity
        tf.translation.x = cx;
        tf.translation.y = cy;
        sprite.image = texture;
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.5);
        *vis = Visibility::Visible;
    } else {
        // Spawn new ghost entity
        commands.spawn((
            Sprite {
                image: texture,
                color: Color::srgba(1.0, 1.0, 1.0, 0.5),
                ..default()
            },
            Transform::from_xyz(cx, cy, 6.0).with_scale(Vec3::splat(0.5)),
            Visibility::Visible,
            GhostTowerSprite,
        ));
    }
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GhostOverlay>()
            .add_systems(Update, (
                keyboard_input_system,
                mouse_click_system,
                special_weapon_apply_system,
                upgrade_system,
                sell_system,
                send_wave_system,
                ghost_overlay_system,
                ghost_sprite_system,
            ).run_if(in_state(AppState::InGame)));
    }
}
