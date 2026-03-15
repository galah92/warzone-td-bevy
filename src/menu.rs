use bevy::prelude::*;
use crate::config::*;
use crate::game::GameData;
use crate::AppState;

/// Resource to store the selected level index
#[derive(Resource, Default)]
pub struct SelectedLevel {
    pub index: usize,
}

#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
pub struct MapButton {
    pub index: usize,
}

pub fn setup_menu(mut commands: Commands) {
    let levels = level_defs();

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.08, 0.08, 0.12)),
        GlobalZIndex(300),
        MenuRoot,
    )).with_children(|parent| {
        // Title
        parent.spawn((
            Text::new("WARZONE TOWER DEFENSE"),
            TextFont { font_size: 36.0, ..default() },
            TextColor(Color::srgb(1.0, 0.8, 0.0)),
        ));

        parent.spawn((
            Text::new("Select a Map"),
            TextFont { font_size: 20.0, ..default() },
            TextColor(Color::srgb(0.7, 0.7, 0.7)),
            Node {
                margin: UiRect::vertical(Val::Px(20.0)),
                ..default()
            },
        ));

        // Map buttons in a grid
        parent.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            width: Val::Px(600.0),
            ..default()
        }).with_children(|grid| {
            for (i, level) in levels.iter().enumerate() {
                grid.spawn((
                    Node {
                        width: Val::Px(250.0),
                        height: Val::Px(60.0),
                        margin: UiRect::all(Val::Px(8.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.15, 0.2)),
                    BorderColor::all(Color::srgb(0.3, 0.3, 0.4)),
                    Interaction::default(),
                    MapButton { index: i },
                )).with_child((
                    Text::new(format!("{}. {}", i + 1, level.name)),
                    TextFont { font_size: 16.0, ..default() },
                    TextColor(Color::srgb(0.9, 0.9, 0.9)),
                ));
            }
        });
    });
}

pub fn menu_button_system(
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
    mut selected: ResMut<SelectedLevel>,
    query: Query<(&Interaction, &MapButton, &mut BackgroundColor), Changed<Interaction>>,
    menu_query: Query<Entity, With<MenuRoot>>,
) {
    for (interaction, button, _bg) in query.iter() {
        if *interaction == Interaction::Pressed {
            selected.index = button.index;

            // Initialize game data with selected level
            let levels = level_defs();
            let modes = game_modes();
            let level = levels.into_iter().nth(selected.index).unwrap();
            let mode = modes.into_iter().next().unwrap();
            commands.insert_resource(GameData::new(level, mode));

            // Clean up menu
            for entity in menu_query.iter() {
                commands.entity(entity).despawn();
            }

            next_state.set(AppState::InGame);
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn menu_button_hover_system(
    mut query: Query<(&Interaction, &mut BackgroundColor, &mut BorderColor), (With<MapButton>, Changed<Interaction>)>,
) {
    for (interaction, mut bg, mut border) in query.iter_mut() {
        match *interaction {
            Interaction::Hovered => {
                *bg = BackgroundColor(Color::srgb(0.25, 0.25, 0.35));
                *border = BorderColor::all(Color::srgb(0.6, 0.6, 0.8));
            }
            Interaction::None => {
                *bg = BackgroundColor(Color::srgb(0.15, 0.15, 0.2));
                *border = BorderColor::all(Color::srgb(0.3, 0.3, 0.4));
            }
            Interaction::Pressed => {
                *bg = BackgroundColor(Color::srgb(0.3, 0.3, 0.5));
            }
        }
    }
}

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedLevel>()
            .add_systems(OnEnter(AppState::Menu), setup_menu)
            .add_systems(Update, (
                menu_button_system,
                menu_button_hover_system,
            ).run_if(in_state(AppState::Menu)));
    }
}
