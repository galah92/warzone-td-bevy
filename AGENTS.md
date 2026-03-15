# AGENTS.md

This file provides guidance to AI coding assistants when working with code in this repository.

## Build & Run

```bash
cargo run                     # Play (map selection → game)
cargo check                   # Type-check without building
cargo clippy                  # Lint — must produce 0 warnings
AUTOPLAY=1 cargo run          # Automated playtest (places towers, sends waves, captures screenshots)
RUST_LOG=info cargo run       # With input/spawn/placement debug logging
cargo build --release         # Optimized build (~5 min first time, deps cached after)
```

No tests exist yet. The autoplay system (`AUTOPLAY=1`) is the primary verification tool — it exercises placement, combat, wave progression, and captures screenshots to `screenshots/`.

## Architecture

**Bevy 0.18 ECS game.** State machine: `Loading → Menu → InGame`. All gameplay systems are gated with `.run_if(in_state(AppState::InGame))`.

### Central Resource: `GameData` (`game.rs`)

Single mutable resource holding all game state: gold, base HP, score, wave state, HP scaling accumulators, the 51×31 walkable grid, selected tower/weapon, and the current level/mode. Nearly every system reads or writes it.

### Coordinate System

Grid is 51 cols × 31 rows, 17px tiles. Bevy Y-axis is **up**, game grid Y is **down**. Two conversion functions in `config.rs`:
- `grid_to_screen(col, row) → (f32, f32)` — col/row 1 maps to screen origin, Y is negated
- `screen_to_grid(sx, sy) → (i32, i32)` — inverse

Border rows/cols (0 and last) are offscreen. All obstacle sprites use `flip_y: true` to correct for the Y inversion.

### Data vs Logic Split

`config.rs` (590 lines) is pure data — all tower definitions, enemy types, special weapons, 8 map layouts with block coordinates/spawn/goal/wave lists, 10 game modes, and game constants. Functions like `tower_defs()`, `level_defs()`, `game_modes()` return owned Vecs. This data was extracted from the decompiled Flash game.

### Plugin Organization

Each gameplay domain is a Bevy Plugin registering its own systems:
- `EnemyPlugin` — spawn, move, damage, death, HP bars, wave completion (systems are `.chain()`ed for ordering)
- `TowerPlugin` — targeting, turret rotation, 6 fire types (bullet/splash/salvo/flame/beam/bomb)
- `ProjectilePlugin` — movement, tracking, re-acquisition, trails, explosion effects
- `InputPlugin` — mouse clicks → placement/selection, keyboard shortcuts, ghost overlay
- `UiPlugin` — HUD layout, button interaction, info panel, wave preview, game over
- `MenuPlugin` — map selection screen
- `AutoPlayPlugin` — only activates when `AUTOPLAY=1` env var is set

### Asset Conventions

Sprites load from `assets/` by convention:
- `assets/towers/{SkinName}.png` — tower sprites (e.g., `MachineGunTower.png`, `MachineGunTower_2.png`)
- `assets/towers/{icon_key}.png` — HUD button icons (e.g., `icon_machinegun.png`)
- `assets/enemies/{skin_name}.png` — enemy sprites (e.g., `creep_MediumTank.png`)
- `assets/blocks/{TileName}.png` — obstacle tiles with autotiling names (T_CN_1, B_C_3, C_1, B1–B9, etc.)
- `assets/terrain/{theme}.png` — background textures (grass.png, sand.png)

Tower sprites are scaled `Vec3::splat(0.5)`, enemy sprites `Vec3::splat(0.7)` to fit the 17px tile grid.

### Autotiling System (`map.rs`)

Obstacle blocks use neighbor analysis to pick edge/corner/center tile sprites. Small clusters (≤6 tiles) use standalone boulder sprites (B1–B9). Large clusters use edge pieces (T_CN, B_CN, L_C, R_C), outer corners (T_C_1/3, B_C_1/3), and inner corners (S_T_C, S_B_C — only for clusters ≥50 tiles, 2-deep). All tiles render onto separate shadow + foreground layers.

### Original Game Reference

The decompiled Flash source is at `../warzone-td/game_src/scripts/`. Key files for understanding game mechanics:
- `com/game/ai/towers/Tower.as` — turret rotation, targeting, fire logic
- `com/game/ai/creeps/Creep.as` — movement, damage, slow
- `com/game/projectiles/Projectile.as` — tracking, re-acquisition, trails
- `com/game/stats/GameStats.as` — HP/gold/score scaling formulas

## Window & UI Scaling

Window is 1250×911 (1.5× the 833×607 game world). Camera uses `ScalingMode::Fixed` at 833×607 so Bevy stretches to fill. UI is in screen-space pixels, so all UI sizes are pre-scaled by 1.5× (e.g., 66px buttons, 24px cash font). If the window size changes, UI sizes in `ui.rs` need proportional adjustment.
