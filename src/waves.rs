// Wave management is integrated into game.rs (GameData) and enemies.rs (spawning systems).
// This module provides the WaveController resource for any additional wave state tracking.

use bevy::prelude::*;

/// Optional resource for wave state display/debug
#[derive(Resource, Default)]
pub struct WaveController {
    pub _total_waves_completed: u32,
}
