mod board;
mod game;
mod hud;
mod piece;
mod gameplay;

use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};
use board::BoardPlugin;
use game::GamePlugin;
use gameplay::GameplayPlugin;

pub const WINDOW_SIZE: (usize, usize) = (1000, 1200);
pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 20;
pub const CELL_SIZE: f32 = 40.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevtris".into(),
                resolution: WindowResolution::new(WINDOW_SIZE.0 as u32, WINDOW_SIZE.1 as u32),
                present_mode: PresentMode::AutoVsync,
                resizable: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GamePlugin)
        .add_plugins(BoardPlugin)
        .add_plugins(GameplayPlugin)
        .run();
}
