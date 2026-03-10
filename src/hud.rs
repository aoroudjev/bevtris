use bevy::prelude::*;

// ========== HUD ==========

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct LinesText;

pub fn setup_hud(mut commands: Commands) {
    commands
        .spawn((
            HudRoot,
            Node {
                width: Val::Percent(33.3),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                padding: UiRect::all(Val::Percent(2.0)),
                row_gap: Val::Percent(1.5),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(255.0, 255.0, 255.0, 0.02)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("NEXT"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // TODO: Render mini cell system for easy shape placement
            p.spawn((
                Node {
                    width: Val::Percent(100.0),
                    aspect_ratio: Some(1.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.0, 0.0, 0.0)),
            ));

            p.spawn((
                Text::new("Score: 0"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                ScoreText,
            ));

            p.spawn((
                Text::new("Lines: 0"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                LinesText,
            ));
        });
}
