use bevy::prelude::*;
use crate::config::*;
use crate::game::GameData;
use crate::towers::Tower;
use crate::enemies::Enemy;
use crate::AppState;

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct CashText;

#[derive(Component)]
pub struct BaseHpText;

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct WaveText;

#[derive(Component)]
pub struct WaveTimerText;

#[derive(Component)]
pub struct InfoText;

#[derive(Component)]
pub struct ItemButtonData {
    pub index: usize,
    pub is_special: bool,
}

#[derive(Component)]
pub struct WavePreviewText;

#[derive(Component)]
pub struct GameOverText;

#[derive(Component)]
pub struct ActionButtonLabel(pub String);

#[derive(Component)]
pub struct SpeedText;

pub fn setup_hud(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    // Root HUD node - anchored to bottom of screen, ~18% of window height
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(18.0),
            min_height: Val::Px(190.0),
            flex_direction: FlexDirection::Row,
            ..default()
        },
        BackgroundColor(Color::srgb(0.1, 0.1, 0.1)),
        GlobalZIndex(100),
        HudRoot,
    )).with_children(|parent| {
        // Left section: item buttons
        parent.spawn((
            Node {
                width: Val::Px(510.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(6.0)),
                ..default()
            },
        )).with_children(|left| {
            // Row 1: towers 1-7
            left.spawn(Node {
                flex_direction: FlexDirection::Row,
                margin: UiRect::bottom(Val::Px(3.0)),
                ..default()
            }).with_children(|row| {
                let defs = tower_defs();
                for (i, def) in defs.iter().enumerate().take(7) {
                    spawn_item_button(row, i, false, def.hotkey, def.levels[0].cost, def.color, def.icon_key, &asset_server);
                }
            });

            // Row 2: towers 8-10 + specials
            left.spawn(Node {
                flex_direction: FlexDirection::Row,
                ..default()
            }).with_children(|row| {
                let defs = tower_defs();
                for (i, def) in defs.iter().enumerate().skip(7) {
                    spawn_item_button(row, i, false, def.hotkey, def.levels[0].cost, def.color, def.icon_key, &asset_server);
                }
                let specials = special_weapon_defs();
                for (i, sw) in specials.iter().enumerate() {
                    spawn_item_button(row, i, true, sw.hotkey, sw.cost, sw.color, sw.icon_key, &asset_server);
                }
            });
        });

        // Center section: info panel
        parent.spawn((
            Node {
                width: Val::Px(375.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(9.0)),
                margin: UiRect::horizontal(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.13, 0.13, 0.13)),
        )).with_children(|center| {
            center.spawn((
                Text::new("$1000"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.8, 0.0)),
                CashText,
            ));
            center.spawn((
                Text::new(""),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(Color::srgb(0.73, 0.73, 0.73)),
                InfoText,
            ));
        });

        // Right section: score, wave, actions
        parent.spawn((
            Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(9.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.13, 0.13, 0.13)),
        )).with_children(|right| {
            right.spawn((
                Text::new("SCORE: 0"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.67, 0.67, 1.0)),
                ScoreText,
            ));
            right.spawn((
                Text::new("BASE: 10/10"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.4, 0.4)),
                BaseHpText,
            ));
            right.spawn((
                Text::new("WAVE 0"),
                TextFont {
                    font_size: 19.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 1.0, 1.0)),
                WaveText,
            ));
            right.spawn((
                Text::new(""),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(Color::srgb(0.53, 0.53, 0.53)),
                WaveTimerText,
            ));

            // Feature 6: Wave preview
            right.spawn((
                Text::new(""),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.6, 0.8)),
                WavePreviewText,
            ));

            // Feature 9: Speed indicator
            right.spawn((
                Text::new(""),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 1.0, 0.0)),
                SpeedText,
            ));

            // Action buttons row
            right.spawn(Node {
                flex_direction: FlexDirection::Row,
                margin: UiRect::top(Val::Px(9.0)),
                ..default()
            }).with_children(|btns| {
                spawn_action_button(btns, "SEND [N]", Color::srgb(0.27, 1.0, 0.27));
                spawn_action_button(btns, "UP [U]", Color::srgb(1.0, 0.87, 0.27));
                spawn_action_button(btns, "SELL [S]", Color::srgb(1.0, 0.53, 0.27));
            });
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn spawn_item_button(
    parent: &mut bevy::ecs::hierarchy::ChildSpawnerCommands,
    index: usize,
    is_special: bool,
    hotkey: &str,
    cost: i32,
    color: [f32; 3],
    icon_key: &str,
    asset_server: &AssetServer,
) {
    parent.spawn((
        Node {
            width: Val::Px(66.0),
            height: Val::Px(80.0),
            margin: UiRect::right(Val::Px(3.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::all(Val::Px(2.0)),
            overflow: Overflow::clip(),
            border: UiRect::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(color[0] * 0.3, color[1] * 0.3, color[2] * 0.3)),
        BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.0)),
        Interaction::default(),
        ItemButtonData { index, is_special },
    )).with_children(|btn| {
        // Hotkey label top
        btn.spawn((
            Text::new(hotkey.to_string()),
            TextFont { font_size: 14.0, ..default() },
            TextColor(Color::srgb(0.7, 0.7, 0.7)),
        ));
        // Tower icon image
        btn.spawn((
            ImageNode::new(asset_server.load(format!("towers/{icon_key}.png"))),
            Node { width: Val::Px(45.0), height: Val::Px(42.0), ..default() },
        ));
        // Cost label bottom
        btn.spawn((
            Text::new(format!("${cost}")),
            TextFont { font_size: 12.0, ..default() },
            TextColor(Color::srgb(0.8, 0.67, 0.0)),
        ));
    });
}

fn spawn_action_button(parent: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, label: &str, color: Color) {
    parent.spawn((
        Node {
            padding: UiRect::axes(Val::Px(9.0), Val::Px(5.0)),
            margin: UiRect::right(Val::Px(6.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
        Interaction::default(),
        ActionButtonLabel(label.to_string()),
    )).with_child((
        Text::new(label.to_string()),
        TextFont {
            font_size: 15.0,
            ..default()
        },
        TextColor(color),
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_hud_system(
    game: Res<GameData>,
    time: Res<Time<Virtual>>,
    mut cash_query: Query<&mut Text, (With<CashText>, Without<BaseHpText>, Without<ScoreText>, Without<WaveText>, Without<WaveTimerText>, Without<InfoText>, Without<WavePreviewText>, Without<SpeedText>)>,
    mut hp_query: Query<&mut Text, (With<BaseHpText>, Without<CashText>, Without<ScoreText>, Without<WaveText>, Without<WaveTimerText>, Without<InfoText>, Without<WavePreviewText>, Without<SpeedText>)>,
    mut score_query: Query<&mut Text, (With<ScoreText>, Without<CashText>, Without<BaseHpText>, Without<WaveText>, Without<WaveTimerText>, Without<InfoText>, Without<WavePreviewText>, Without<SpeedText>)>,
    mut wave_query: Query<&mut Text, (With<WaveText>, Without<CashText>, Without<BaseHpText>, Without<ScoreText>, Without<WaveTimerText>, Without<InfoText>, Without<WavePreviewText>, Without<SpeedText>)>,
    mut timer_query: Query<&mut Text, (With<WaveTimerText>, Without<CashText>, Without<BaseHpText>, Without<ScoreText>, Without<WaveText>, Without<InfoText>, Without<WavePreviewText>, Without<SpeedText>)>,
    mut info_query: Query<&mut Text, (With<InfoText>, Without<CashText>, Without<BaseHpText>, Without<ScoreText>, Without<WaveText>, Without<WaveTimerText>, Without<WavePreviewText>, Without<SpeedText>)>,
    mut preview_query: Query<&mut Text, (With<WavePreviewText>, Without<CashText>, Without<BaseHpText>, Without<ScoreText>, Without<WaveText>, Without<WaveTimerText>, Without<InfoText>, Without<SpeedText>)>,
    mut speed_query: Query<&mut Text, (With<SpeedText>, Without<CashText>, Without<BaseHpText>, Without<ScoreText>, Without<WaveText>, Without<WaveTimerText>, Without<InfoText>, Without<WavePreviewText>)>,
    tower_query: Query<&Tower>,
    enemy_query: Query<&Enemy>,
    mut action_btn_query: Query<(&ActionButtonLabel, &mut BackgroundColor, &Children)>,
    mut action_text_query: Query<&mut TextColor>,
) {
    for mut text in cash_query.iter_mut() {
        **text = format!("${}", game.gold.floor() as i32);
    }
    for mut text in hp_query.iter_mut() {
        **text = format!("BASE: {}/{}", (game.base_hp * 10.0).round() / 10.0, BASE_INITIAL_HIT_POINTS as i32);
    }
    for mut text in score_query.iter_mut() {
        **text = format!("SCORE: {}", game.score as i32);
    }
    for mut text in wave_query.iter_mut() {
        **text = format!("WAVE {}", game.wave_num);
    }

    // Wave timer / enemy count
    for mut text in timer_query.iter_mut() {
        if game.wave_active {
            if let Some(ref ct) = game.current_creep_type {
                let alive = enemy_query.iter().filter(|e| e.alive).count();
                **text = format!("{} x{}", ct.name, alive);
            }
        } else {
            let secs = (game.wave_wait_timer / 1000.0).ceil().max(0.0) as i32;
            **text = format!("Next wave: {}s", secs);
        }
    }

    // Info panel - show selected tower info or selected def info
    for mut text in info_query.iter_mut() {
        let defs = tower_defs();
        let specials = special_weapon_defs();

        if let Some(entity) = game.selected_placed_tower
            && let Ok(tower) = tower_query.get(entity)
        {
            let def = &defs[tower.def_index];
            let st = &def.levels[tower.level];
            let upgrade_line = if tower.can_upgrade(&defs) {
                format!("UPGRADE: ${} -> {}", tower.upgrade_cost(&defs), def.levels[tower.level + 1].name.to_uppercase())
            } else {
                "MAX LEVEL".to_string()
            };
            **text = format!(
                "{} LV{}\n{}\nSELL: ${}\nDMG: {} RNG: {}\nRELOAD: {:.1}s",
                st.name.to_uppercase(), tower.level + 1,
                upgrade_line, tower.sell_value(),
                st.damage, st.range,
                st.reload_time / 1000.0,
            );
            continue;
        }

        if let Some(def_idx) = game.selected_tower_def_index
            && def_idx < defs.len()
        {
            let def = &defs[def_idx];
            let mut info = format!("{}\n{}\n", def.name.to_uppercase(), def.description);
            for (i, lv) in def.levels.iter().enumerate() {
                info.push_str(&format!(
                    "Lv{}: ${}  DMG:{}  RNG:{}\n",
                    i + 1, lv.cost, lv.damage as i32, lv.range as i32,
                ));
            }
            **text = info.trim_end().to_string();
            continue;
        }

        if let Some(sw_idx) = game.selected_special_index
            && sw_idx < specials.len()
        {
            let sw = &specials[sw_idx];
            **text = format!(
                "{}\n{}\n${} | RADIUS: {}",
                sw.name.to_uppercase(), sw.description,
                sw.cost, sw.radius,
            );
            continue;
        }

        **text = "Select a tower\nor weapon to build".to_string();
    }

    // Feature 6: Wave preview — show next 5 upcoming enemy types
    for mut text in preview_query.iter_mut() {
        let mut preview_names = Vec::new();
        let mut intro_idx = game.intro_index;
        let mut repeat_idx = game.repeat_index;
        for _ in 0..5 {
            if intro_idx < game.level_def.intro_waves.len() {
                if let Some(ct) = get_creep_type(game.level_def.intro_waves[intro_idx]) {
                    preview_names.push(ct.name.to_string());
                }
                intro_idx += 1;
            } else if !game.level_def.repeat_waves.is_empty() {
                let ri = repeat_idx % game.level_def.repeat_waves.len();
                let wd = &game.level_def.repeat_waves[ri];
                if let Some(ct) = get_creep_type(wd.creep_type) {
                    preview_names.push(ct.name.to_string());
                }
                repeat_idx += 1;
            }
        }
        if !preview_names.is_empty() {
            **text = format!("Next: {}", preview_names.join(" | "));
        } else {
            **text = String::new();
        }
    }

    // Feature 9: Speed indicator
    for mut text in speed_query.iter_mut() {
        let speed = time.relative_speed();
        if speed == 0.0 {
            **text = "PAUSED".to_string();
        } else if speed > 1.5 {
            **text = ">>".to_string();
        } else {
            **text = String::new();
        }
    }

    // Feature 13: Send button opacity during/between waves
    for (label, mut bg, children) in action_btn_query.iter_mut() {
        if label.0.contains("SEND") {
            let alpha = if game.wave_active { 0.3 } else { 1.0 };
            *bg = BackgroundColor(Color::srgba(0.2, 0.2, 0.2, alpha));
            for child in children.iter() {
                if let Ok(mut text_color) = action_text_query.get_mut(child) {
                    let base = Color::srgb(0.27, 1.0, 0.27);
                    *text_color = TextColor(base.with_alpha(alpha));
                }
            }
        }
    }
}

pub fn game_over_overlay(
    mut commands: Commands,
    game: Res<GameData>,
    existing: Query<Entity, With<GameOverText>>,
) {
    if !game.game_over { return; }
    if !existing.is_empty() { return; }

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
        GlobalZIndex(200),
        GameOverText,
    )).with_children(|parent| {
        parent.spawn((
            Text::new("GAME OVER"),
            TextFont {
                font_size: 40.0,
                ..default()
            },
            TextColor(Color::srgb(1.0, 0.3, 0.3)),
        ));
        parent.spawn((
            Text::new(format!("Wave: {} | Score: {}", game.wave_num, game.score as i32)),
            TextFont {
                font_size: 20.0,
                ..default()
            },
            TextColor(Color::srgb(0.8, 0.8, 0.8)),
        ));
    });
}

pub fn button_interaction_system(
    mut game: ResMut<GameData>,
    mut query: Query<(&Interaction, &ItemButtonData, &mut BackgroundColor, &mut BorderColor), Changed<Interaction>>,
) {
    let defs = tower_defs();
    let specials = special_weapon_defs();
    for (interaction, data, mut bg, mut border) in query.iter_mut() {
        let color = if data.is_special {
            if data.index < specials.len() { specials[data.index].color } else { [0.5; 3] }
        } else {
            if data.index < defs.len() { defs[data.index].color } else { [0.5; 3] }
        };
        let base = Color::srgb(color[0] * 0.3, color[1] * 0.3, color[2] * 0.3);
        let bright = Color::srgb(
            (color[0] * 0.5).min(1.0),
            (color[1] * 0.5).min(1.0),
            (color[2] * 0.5).min(1.0),
        );

        match *interaction {
            Interaction::Pressed => {
                if data.is_special {
                    game.selected_special_index = Some(data.index);
                    game.selected_tower_def_index = None;
                } else {
                    game.selected_tower_def_index = Some(data.index);
                    game.selected_special_index = None;
                }
                game.selected_placed_tower = None;
                *bg = BackgroundColor(bright);
            }
            Interaction::Hovered => {
                *bg = BackgroundColor(bright);
                *border = BorderColor::all(Color::srgb(0.6, 0.6, 0.6));
            }
            Interaction::None => {
                *bg = BackgroundColor(base);
                *border = BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.0));
            }
        }
    }
}

pub fn action_button_interaction_system(
    mut game: ResMut<GameData>,
    query: Query<(&Interaction, &ActionButtonLabel), Changed<Interaction>>,
) {
    for (interaction, label) in query.iter() {
        if *interaction == Interaction::Pressed {
            if label.0.contains("SEND") {
                game.start_wave();
            } else if label.0.contains("SELL") {
                // Sell is handled by the sell system in input.rs via a flag
                // We set a flag that the sell system can check
                game.sell_requested = true;
            } else if label.0.contains("UP") {
                game.upgrade_requested = true;
            }
        }
    }
}

pub fn button_highlight_system(
    game: Res<GameData>,
    mut query: Query<(&ItemButtonData, &mut BorderColor)>,
) {
    for (data, mut border) in query.iter_mut() {
        let selected = if data.is_special {
            game.selected_special_index == Some(data.index)
        } else {
            game.selected_tower_def_index == Some(data.index)
        };
        if selected {
            *border = BorderColor::all(Color::srgb(1.0, 0.9, 0.0));
        }
    }
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), setup_hud)
            .add_systems(Update, (
                update_hud_system,
                game_over_overlay,
                button_interaction_system,
                action_button_interaction_system,
                button_highlight_system.after(button_interaction_system),
            ).run_if(in_state(AppState::InGame)));
    }
}
