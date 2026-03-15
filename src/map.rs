use bevy::prelude::*;
use bevy::sprite::Anchor;
use std::collections::{HashMap, HashSet, VecDeque};

use crate::config::*;

/// Convert grid (col, row) to screen position.
/// Grid offset: col/row 1 maps to screen (0,0). Bevy Y is up, grid Y is down.
fn grid_to_screen(c: i32, r: i32) -> Vec3 {
    let x = (c - 1) as f32 * TILE_SIZE as f32 + TILE_SIZE as f32 / 2.0;
    let y = -((r - 1) as f32 * TILE_SIZE as f32 + TILE_SIZE as f32 / 2.0);
    Vec3::new(x, y, 0.0)
}

pub fn spawn_terrain(mut commands: Commands, asset_server: Res<AssetServer>) {
    let terrain: Handle<Image> = asset_server.load("terrain/grass.png");

    // Terrain background — Anchor::TOP_LEFT places origin at top-left
    commands.spawn((
        Sprite {
            image: terrain,
            ..default()
        },
        Anchor::TOP_LEFT,
        Transform::from_xyz(-(TILE_SIZE as f32), TILE_SIZE as f32, 0.0),
    ));

    // HUD background — extend well below game area to cover any camera overflow
    commands.spawn((
        Sprite {
            color: Color::srgb(0.07, 0.07, 0.07),
            custom_size: Some(Vec2::new(
                CANVAS_WIDTH as f32 * 2.0,
                500.0,
            )),
            ..default()
        },
        Anchor::TOP_LEFT,
        Transform::from_xyz(-200.0, -(GAME_AREA_HEIGHT as f32), 50.0),
    ));

    // Divider line
    commands.spawn((
        Sprite {
            color: Color::srgb(0.2, 0.2, 0.2),
            custom_size: Some(Vec2::new(CANVAS_WIDTH as f32, 1.0)),
            ..default()
        },
        Anchor::TOP_LEFT,
        Transform::from_xyz(0.0, -(GAME_AREA_HEIGHT as f32), 51.0),
    ));
}

pub fn spawn_obstacles(mut commands: Commands, asset_server: Res<AssetServer>, game: Res<crate::game::GameData>) {
    let blocks_vec = game.level_def.ground_blocks.clone();
    let blocks: &[(i32, i32)] = &blocks_vec;
    let block_set: HashSet<(i32, i32)> = blocks.iter().copied().collect();
    let is_b = |c: i32, r: i32| block_set.contains(&(c, r));
    let cluster_sizes = compute_clusters(blocks);

    // Load tile textures
    let standalone_keys = ["B1", "B2", "B3", "B4", "B5", "B6", "B7", "B8", "B9"];
    let standalone: Vec<Handle<Image>> = standalone_keys
        .iter()
        .map(|n| asset_server.load(format!("blocks/{n}.png")))
        .collect();

    let edge_names = [
        "T_C_1", "T_C_3", "T_CN_1", "T_CN_2", "T_CN_3", "T_CN_4",
        "B_C_1", "B_C_3", "B_CN_1", "B_CN_2", "B_CN_3", "B_CN_4",
        "L_C_1", "L_C_2", "L_C_3", "R_C_1", "R_C_2", "R_C_3",
        "C_1",
        "S_T_C_1", "S_T_C_3", "S_B_C_1", "S_B_C_3",
    ];
    let edges: HashMap<&str, Handle<Image>> = edge_names
        .iter()
        .map(|n| (*n, asset_server.load(format!("blocks/{n}.png"))))
        .collect();

    // Pass 1: dark fill behind all blocks (prevents terrain bleed)
    for &(c, r) in blocks {
        if !(1..=MAP_COLS - 1).contains(&c) || !(1..=MAP_ROWS - 1).contains(&r) {
            continue;
        }
        let mut pos = grid_to_screen(c, r);
        pos.z = 0.5;
        commands.spawn((
            Sprite {
                color: Color::srgb(0.35, 0.35, 0.35),
                custom_size: Some(Vec2::splat(TILE_SIZE as f32)),
                ..default()
            },
            Transform::from_translation(pos),
        ));
    }

    // Pass 2: shadow layer
    for &(c, r) in blocks {
        if !(1..=MAP_COLS - 1).contains(&c) || !(1..=MAP_ROWS - 1).contains(&r) {
            continue;
        }
        let mut pos = grid_to_screen(c, r);
        pos.x += 2.0;
        pos.y -= 2.0;
        pos.z = 0.8;
        let size = cluster_sizes.get(&(c, r)).copied().unwrap_or(1);
        let tile = pick_tile(c, r, size, &is_b);
        let handle = resolve_handle(&tile, &edges, &standalone, c, r);

        commands.spawn((
            Sprite {
                image: handle,
                color: Color::srgba(0.0, 0.0, 0.0, 0.25),
                flip_y: true,
                ..default()
            },
            Transform::from_translation(pos),
        ));
    }

    // Pass 3: actual tiles
    for &(c, r) in blocks {
        if !(1..=MAP_COLS - 1).contains(&c) || !(1..=MAP_ROWS - 1).contains(&r) {
            continue;
        }
        let mut pos = grid_to_screen(c, r);
        pos.z = 1.0;
        let size = cluster_sizes.get(&(c, r)).copied().unwrap_or(1);
        let tile = pick_tile(c, r, size, &is_b);
        let handle = resolve_handle(&tile, &edges, &standalone, c, r);

        commands.spawn((
            Sprite {
                image: handle,
                flip_y: true,
                ..default()
            },
            Transform::from_translation(pos),
        ));
    }
}

fn resolve_handle(
    tile: &str,
    edges: &HashMap<&str, Handle<Image>>,
    standalone: &[Handle<Image>],
    c: i32,
    r: i32,
) -> Handle<Image> {
    if let Some(h) = edges.get(tile) {
        h.clone()
    } else {
        standalone[tile_hash(c, r, standalone.len())].clone()
    }
}

fn tile_hash(c: i32, r: i32, max: usize) -> usize {
    let mut h = (c as u32)
        .wrapping_mul(374761393)
        .wrapping_add((r as u32).wrapping_mul(668265263))
        ^ 0x55555555;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) % max as u32) as usize
}

fn pick_tile(c: i32, r: i32, cluster_size: usize, is_b: &dyn Fn(i32, i32) -> bool) -> String {
    let standalone = ["B1", "B2", "B3", "B4", "B5", "B6", "B7", "B8", "B9"];

    if cluster_size <= 6 {
        return standalone[tile_hash(c, r, standalone.len())].into();
    }

    let n = is_b(c, r - 1);
    let s = is_b(c, r + 1);
    let w = is_b(c - 1, r);
    let e = is_b(c + 1, r);
    let card = n as u8 + s as u8 + w as u8 + e as u8;

    if card == 0 {
        return standalone[tile_hash(c, r, standalone.len())].into();
    }

    if card == 4 {
        if cluster_size >= 50 {
            let nw = is_b(c - 1, r - 1);
            let ne = is_b(c + 1, r - 1);
            let sw = is_b(c - 1, r + 1);
            let se = is_b(c + 1, r + 1);
            let missing = (!nw as u8) + (!ne as u8) + (!sw as u8) + (!se as u8);
            let deep =
                is_b(c, r - 2) && is_b(c, r + 2) && is_b(c - 2, r) && is_b(c + 2, r);
            if missing == 1 && deep {
                if !nw { return "S_T_C_1".into(); }
                if !ne { return "S_T_C_3".into(); }
                if !sw { return "S_B_C_1".into(); }
                if !se { return "S_B_C_3".into(); }
            }
        }
        return "C_1".into();
    }

    if card == 3 {
        let pick = |opts: &[&str]| -> String { opts[tile_hash(c, r, opts.len())].into() };
        if !n { return pick(&["T_CN_1", "T_CN_2", "T_CN_3", "T_CN_4"]); }
        if !s { return pick(&["B_CN_1", "B_CN_2", "B_CN_3", "B_CN_4"]); }
        if !w { return pick(&["L_C_1", "L_C_2", "L_C_3"]); }
        return pick(&["R_C_1", "R_C_2", "R_C_3"]);
    }

    if card == 2 {
        if s && e && !n && !w { return "T_C_1".into(); }
        if s && w && !n && !e { return "T_C_3".into(); }
        if n && e && !s && !w { return "B_C_1".into(); }
        if n && w && !s && !e { return "B_C_3".into(); }
        if n && s { return ["L_C_2", "R_C_2"][tile_hash(c, r, 2)].into(); }
        if w && e { return ["T_CN_2", "B_CN_2"][tile_hash(c, r, 2)].into(); }
    }

    if s { return ["T_C_1", "T_C_3"][tile_hash(c, r, 2)].into(); }
    if n { return ["B_C_1", "B_C_3"][tile_hash(c, r, 2)].into(); }
    if e { return ["T_C_1", "B_C_1"][tile_hash(c, r, 2)].into(); }
    if w { return ["T_C_3", "B_C_3"][tile_hash(c, r, 2)].into(); }

    standalone[tile_hash(c, r, standalone.len())].into()
}

fn compute_clusters(blocks: &[(i32, i32)]) -> HashMap<(i32, i32), usize> {
    let block_set: HashSet<(i32, i32)> = blocks.iter().copied().collect();
    let mut visited = HashSet::new();
    let mut sizes = HashMap::new();

    for &pos in blocks {
        if visited.contains(&pos) { continue; }
        let mut queue = VecDeque::new();
        let mut members = Vec::new();
        queue.push_back(pos);
        visited.insert(pos);
        while let Some((c, r)) = queue.pop_front() {
            members.push((c, r));
            for (dc, dr) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                let n = (c + dc, r + dr);
                if block_set.contains(&n) && !visited.contains(&n) {
                    visited.insert(n);
                    queue.push_back(n);
                }
            }
        }
        let size = members.len();
        for m in members {
            sizes.insert(m, size);
        }
    }
    sizes
}
