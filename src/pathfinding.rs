use crate::config::{MAP_COLS, MAP_ROWS};
use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;

const SQRT2: f32 = std::f32::consts::SQRT_2;

// 8 directions: (dc, dr, cost)
const DIRS: [(i32, i32, f32); 8] = [
    (0, -1, 1.0), (1, -1, SQRT2), (1, 0, 1.0), (1, 1, SQRT2),
    (0, 1, 1.0), (-1, 1, SQRT2), (-1, 0, 1.0), (-1, -1, SQRT2),
];

fn heuristic(c1: i32, r1: i32, c2: i32, r2: i32) -> f32 {
    // Chebyshev distance for 8-directional
    (c1 - c2).abs().max((r1 - r2).abs()) as f32
}

fn key(c: i32, r: i32) -> i32 {
    r * MAP_COLS + c
}

#[derive(Clone)]
struct Node {
    col: i32,
    row: i32,
    g: f32,
    f: f32,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool { self.f == other.f }
}
impl Eq for Node {}
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.partial_cmp(&self.f).unwrap_or(Ordering::Equal)
    }
}

pub fn find_path(
    walkable: &[Vec<bool>],
    start_col: i32, start_row: i32,
    end_col: i32, end_row: i32,
) -> Option<Vec<(i32, i32)>> {
    if !(0..MAP_ROWS).contains(&start_row) || !(0..MAP_COLS).contains(&start_col) {
        return None;
    }
    if !(0..MAP_ROWS).contains(&end_row) || !(0..MAP_COLS).contains(&end_col) {
        return None;
    }
    if !walkable[start_row as usize][start_col as usize] || !walkable[end_row as usize][end_col as usize] {
        return None;
    }

    let mut open_set = BinaryHeap::new();
    let mut g_scores: HashMap<i32, f32> = HashMap::new();
    let mut parents: HashMap<i32, i32> = HashMap::new();
    let mut closed: HashMap<i32, bool> = HashMap::new();

    let sk = key(start_col, start_row);
    let h = heuristic(start_col, start_row, end_col, end_row);
    g_scores.insert(sk, 0.0);
    open_set.push(Node { col: start_col, row: start_row, g: 0.0, f: h });

    while let Some(current) = open_set.pop() {
        let ck = key(current.col, current.row);

        if current.col == end_col && current.row == end_row {
            // Reconstruct path
            let mut path = Vec::new();
            let mut k = key(end_col, end_row);
            loop {
                let r = k / MAP_COLS;
                let c = k % MAP_COLS;
                path.push((c, r));
                if let Some(&pk) = parents.get(&k) {
                    k = pk;
                } else {
                    break;
                }
            }
            path.reverse();
            return Some(path);
        }

        if closed.contains_key(&ck) {
            continue;
        }
        closed.insert(ck, true);

        let cur_g = current.g;

        for &(dc, dr, cost) in &DIRS {
            let nc = current.col + dc;
            let nr = current.row + dr;
            if !(0..MAP_COLS).contains(&nc) || !(0..MAP_ROWS).contains(&nr) {
                continue;
            }
            if !walkable[nr as usize][nc as usize] {
                continue;
            }

            // Corner-cutting prevention for diagonal moves
            if dc != 0 && dr != 0
                && (!walkable[(current.row + dr) as usize][current.col as usize]
                    || !walkable[current.row as usize][(current.col + dc) as usize])
            {
                continue;
            }

            let nk = key(nc, nr);
            if closed.contains_key(&nk) {
                continue;
            }

            let tent_g = cur_g + cost;
            let prev_g = g_scores.get(&nk).copied().unwrap_or(f32::INFINITY);

            if tent_g < prev_g {
                g_scores.insert(nk, tent_g);
                parents.insert(nk, ck);
                let h = heuristic(nc, nr, end_col, end_row);
                open_set.push(Node { col: nc, row: nr, g: tent_g, f: tent_g + h });
            }
        }
    }

    None
}

/// Check if placing a block at (col, row) would block ALL paths from any spawn to any goal
pub fn would_block_path(
    walkable: &mut [Vec<bool>],
    col: i32, row: i32,
    spawns: &[(i32, i32)],
    goals: &[(i32, i32)],
) -> bool {
    if !(0..MAP_ROWS).contains(&row) || !(0..MAP_COLS).contains(&col) {
        return true;
    }
    walkable[row as usize][col as usize] = false;

    let mut blocked = false;
    for &(sc, sr) in spawns {
        for &(gc, gr) in goals {
            if find_path(walkable, sc, sr, gc, gr).is_none() {
                blocked = true;
                break;
            }
        }
        if blocked { break; }
    }

    walkable[row as usize][col as usize] = true;
    blocked
}
