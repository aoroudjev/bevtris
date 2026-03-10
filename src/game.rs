use bevy::prelude::*;

// ========== GAME STATE ==========
#[derive(States, Default, Clone, Eq, PartialEq, Hash, Debug)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
}

#[derive(Component)]
struct MenuOverlay;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.add_systems(OnEnter(GameState::Menu), spawn_menu);
        app.add_systems(OnExit(GameState::Menu), despawn_menu);
        app.add_systems(
            Update,
            handle_menu_input.run_if(in_state(GameState::Menu)),
        );
    }
}

fn spawn_menu(mut commands: Commands) {
    commands
        .spawn((
            MenuOverlay,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(20.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85)),
            ZIndex(100),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("BEVTRIS"),
                TextFont {
                    font_size: 72.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            p.spawn((
                Text::new("Press Enter to Play"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgba(1.0, 1.0, 1.0, 0.6)),
            ));
        });
}

fn despawn_menu(mut commands: Commands, query: Query<Entity, With<MenuOverlay>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

fn handle_menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut next: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::Enter) {
        next.set(GameState::Playing);
    }
}
