use bevy::prelude::*;
use crate::{BOARD_WIDTH, BOARD_HEIGHT};

// ========== PIECE TYPES ==========
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tetromino {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl Tetromino {
    pub fn color(&self) -> Color {
        match self {
            Tetromino::I => Color::srgb(0.0, 1.0, 1.0),
            Tetromino::O => Color::srgb(1.0, 1.0, 0.0),
            Tetromino::T => Color::srgb(0.63, 0.13, 0.94),
            Tetromino::S => Color::srgb(0.0, 1.0, 0.0),
            Tetromino::Z => Color::srgb(1.0, 0.0, 0.0),
            Tetromino::J => Color::srgb(0.0, 0.0, 1.0),
            Tetromino::L => Color::srgb(1.0, 0.5, 0.0),
        }
    }

    pub fn cells(&self, rotation: u8) -> [(i32, i32); 4] {
        match self {
            Tetromino::I => match rotation % 4 {
                0 | 2 => [(-1, 0), (0, 0), (1, 0), (2, 0)],
                _     => [(0, -1), (0, 0), (0, 1), (0, 2)],
            },
            Tetromino::O => [(0, 0), (1, 0), (0, 1), (1, 1)],
            Tetromino::T => match rotation % 4 {
                0 => [(-1, 0), (0, 0), (1, 0), ( 0, 1)],
                1 => [( 0, 1), (0, 0), (0,-1), ( 1, 0)],
                2 => [(-1, 0), (0, 0), (1, 0), ( 0,-1)],
                _ => [( 0, 1), (0, 0), (0,-1), (-1, 0)],
            },
            Tetromino::S => match rotation % 4 {
                0 | 2 => [(-1, 0), (0, 0), (0, 1), (1, 1)],
                _     => [( 0, 1), (0, 0), (1, 0), (1,-1)],
            },
            Tetromino::Z => match rotation % 4 {
                0 | 2 => [(-1, 1), (0, 1), (0, 0), (1, 0)],
                _     => [( 0,-1), (0, 0), (1, 0), (1, 1)],
            },
            Tetromino::J => match rotation % 4 {
                0 => [(-1, 1), (-1, 0), (0, 0), ( 1, 0)],
                1 => [( 0,-1), ( 0, 0), (0, 1), ( 1, 1)],
                2 => [(-1, 0), ( 0, 0), (1, 0), ( 1,-1)],
                _ => [(-1,-1), ( 0,-1), (0, 0), ( 0, 1)],
            },
            Tetromino::L => match rotation % 4 {
                0 => [(-1, 0), (0, 0), (1, 0), ( 1, 1)],
                1 => [( 0, 1), (0, 0), (0,-1), ( 1,-1)],
                2 => [(-1,-1), (-1, 0), (0, 0), ( 1, 0)],
                _ => [(-1, 1), ( 0, 1), (0, 0), ( 0,-1)],
            },
        }
    }
}

// ========== ACTIVE PIECE (Resource — there's only one) ==========
#[derive(Resource)]
pub struct ActivePiece {
    pub kind: Tetromino,
    pub rotation: u8,   // 0..3
    pub pos: IVec2,     // grid position of pivot
}

// ========== LOCKED BOARD STATE (Resource) ==========
#[derive(Resource)]
pub struct BoardState {
    pub cells: [[Option<Color>; BOARD_WIDTH]; BOARD_HEIGHT],
    pub dirty: bool,
}

// ========== INDIVIDUAL BLOCK (visual entity) ==========
#[derive(Component)]
pub struct LockedBlock {
    pub(crate) x: usize,
    pub(crate) y: usize,
}
