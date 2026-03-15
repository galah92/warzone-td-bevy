# Warzone Tower Defense Extended — Bevy Port

A modern recreation of the 2010 Flash game *Warzone Tower Defense Extended* by Jeff Gold / Mad Cow Interactive, built with [Bevy](https://bevy.org/) 0.18 (Rust).

All game parameters were extracted by reverse-engineering the original SWF — see [Reverse Engineering](#reverse-engineering) below.

## Quick Start

```bash
cargo run                    # Play (opens map selection menu)
AUTOPLAY=1 cargo run         # Automated playtest
RUST_LOG=info cargo run      # With debug logging
```

## Controls

| Key | Action |
|-----|--------|
| **1–9** | Select tower (Machine Gun, Cannon, Missile, Flak, Flame, Pulse, Laser, Heavy Cannon, Plasma) |
| **Q** | Wall block |
| **W / E / R** | Bomb / EMP / Nuke |
| **Click** | Place tower, use weapon, or select placed tower |
| **U** / **S** | Upgrade / Sell selected tower |
| **N** | Send next wave early |
| **P** | Pause |
| **F** | 2× speed |
| **Esc** | Deselect |
| **F9** | Screenshot → `screenshots/` |

HUD buttons for tower selection, SEND, UP, SELL are also clickable.

## What's In

- **9 tower types + wall**, 5 upgrade levels each (exact stats from original)
- **10 enemy types** (5 normal + 5 bosses) with HP scaling (1.045× compound/wave)
- **3 special weapons** — Bomb ($150), EMP ($500), Nuke ($1,000)
- **8 maps** with unique obstacle layouts, spawn/goal positions, and wave lists
- **10 game modes** (Default, Quick Cash, 5K Start, Accelerated, tower limits, fixed income)
- **A\* pathfinding** — 8-directional, corner-cutting prevention, maze building with walls
- **Turret rotation** — acceleration-based aiming, fires only when locked on target
- **Projectile tracking** — missiles follow targets, re-acquire if target dies (150px search)
- **Target priority** — enemies closest to base are targeted first
- **Critical hits** — per-tower chance to deal 2× damage
- **Minimum range** — towers can't fire point-blank (turret length)
- **Barrel-tip firing** — projectiles spawn from turret end, not tower center
- **Wave preview** — next 5 enemy types shown in HUD
- **Speed controls** — pause (P) and 2× fast-forward (F)
- **Map selection menu** — choose from all 8 maps before playing
- **Original sprites** — terrain textures, autotiled rocks (edge/corner/center + shadows), tower/enemy art
- **Visual effects** — muzzle flash, projectile trails, death explosions, craters, slow tint, HP bars, air shadows
- **Clickable UI** — tower buttons, upgrade/sell/send actions, hover tooltips with full upgrade chain

## Not Yet Implemented

From analysis of the decompiled original (370 ActionScript source files):

| Feature | Original Source | Notes |
|---------|----------------|-------|
| Sound effects | `Tower.shotSound`, `GameMain.GameLoop` | Shot/explosion/music audio per tower type |
| Manual target override | `Tower.targetOverride` | Click enemy to force tower targeting |
| Upgrade path branching | `GridSelectableItem.upgradePaths` | Level-5 branch choice (e.g., Laser → Air Laser) |
| Per-goal-point HP | `GameStats`, `BaseStatusIndicator` | Multiple bases with independent health |
| `explodeOnFirstImpact` | `Projectile.as` | Flak detonates on walls/towers |
| Multi-target towers | `Tower.simTargets` | Fire at N enemies per salvo |
| Game-over animation | `GameMain.setGameOverAnimation` | Base explosions, 90-frame delay |
| Precise wave timer | `WaveController` | Shows "3.45s" not "3s" |

## Project Structure

```
src/
├── main.rs          App setup, camera, states, screenshots
├── config.rs        All game data (towers, enemies, weapons, maps, modes, constants)
├── game.rs          GameData resource (mutable game state, grid, wave scaling)
├── menu.rs          Map selection screen
├── map.rs           Terrain + autotiled obstacle rendering
├── pathfinding.rs   A* (8-dir, corner-cut prevention)
├── enemies.rs       Spawn, move, damage, death effects, HP bars, wave logic
├── towers.rs        Targeting, turret rotation, 6 fire types, muzzle flash
├── projectiles.rs   Movement, tracking, re-acquisition, trails, explosions
├── input.rs         Click/keyboard handling, placement ghost, selection highlight
├── ui.rs            HUD buttons, info panel, score, wave preview, game over
├── autoplay.rs      Built-in playtest automation (AUTOPLAY=1)
└── waves.rs         WaveController resource
```

4,176 lines of Rust · 13 modules · 163 original sprite assets · 0 clippy warnings

## Reverse Engineering

The original game's SWF is protected with MochiCrypt DRM. We decrypted it by:

1. **Download** — `https://www.gamesflow.com/jeux/4e3ac5c9a5820.swf`
2. **Extract payload** — JPEXS exports `mochicrypt.Payload` as a binary blob
3. **RC4 decrypt** — key = last 32 bytes of payload; decrypt first 131,072 bytes; algorithm from decompiled `Preloader.as`
4. **Zlib decompress** — the decrypted data is zlib-compressed; produces a valid `FWS` (uncompressed SWF v10)
5. **Decompile** — JPEXS exports 370 ActionScript 3 source files + 221 images

All artifacts are in `../warzone-td/`:

| Path | Content |
|------|---------|
| `warzone_inner.swf` | Decrypted inner SWF |
| `game_src/scripts/` | 370 decompiled `.as` files |
| `assets/` | 221 extracted sprites |
| `ffdec_dir/` | JPEXS Free Flash Decompiler |
| `public/debug_map.html` | Interactive tile inspector |

### Key Original Source Files

| File | What it defines |
|------|-----------------|
| `com/game/ai/towers/Tower.as` | Turret rotation, targeting, fire logic |
| `com/game/ai/creeps/Creep.as` | Movement, damage, slow, death |
| `com/game/projectiles/Projectile.as` | Tracking, re-acquisition, trails, lifetime |
| `com/game/grid/GameGrid.as` | Autotiling, pathfinding cost map |
| `com/game/waves/WaveController.as` | Wave sequencing, preview, auto-send |
| `com/game/stats/GameStats.as` | HP/gold/score scaling formulas |
| `com/jgp/xml/XMLEmbeded__level_*` | Per-map blocks, spawns, goals, wave lists |

### Extracted Constants

| Constant | Value |
|----------|-------|
| Grid | 51×31 tiles, 17px |
| Base HP | 10 |
| Start cash | $1,000 |
| Kill reward | $30 + $1/wave |
| Sell value | 50% invested |
| HP scaling | 100 + 15/wave × 1.045 compound |
| Spawns/wave | 2–6, ×1.025/wave |
| Wave timing | 10s first, 5s between, 1s between spawns |

## License

Fan recreation for educational purposes. Original game © Jeff Gold / Mad Cow Interactive.
