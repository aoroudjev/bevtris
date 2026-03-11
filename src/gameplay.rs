use bevy::prelude::*;
use crate::game::GameState;
use crate::piece::{ActivePiece, BoardState, Tetromino};
use crate::{BOARD_WIDTH, BOARD_HEIGHT};

// ========== RESOURCES ==========

#[derive(Resource)]
pub struct GravityTimer(pub Timer);

// ========== PLUGIN ==========

pub struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GravityTimer(Timer::from_seconds(1.0, TimerMode::Repeating)));

        app.add_systems(OnEnter(GameState::Playing), spawn_initial_piece);

        app.add_systems(
            Update,
            (
                handle_input,
                tick_gravity,
            ).run_if(in_state(GameState::Playing)),
        );
    }
}

// ========== STARTUP ==========

fn spawn_initial_piece(mut commands: Commands) {
    commands.insert_resource(ActivePiece {
        kind: Tetromino::T,
        rotation: 0,
        pos: IVec2::new(BOARD_WIDTH as i32 / 2, BOARD_HEIGHT as i32 - 1),
    });
}

// ========== HELPERS ==========

/// Returns the 4 world-grid positions of the active piece's blocks.
fn piece_cells(piece: &ActivePiece) -> [(i32, i32); 4] {
    piece.kind.cells(piece.rotation).map(|(dx, dy)| {
        (piece.pos.x + dx, piece.pos.y + dy)
    })
}

/// Returns true if all 4 cells of the piece are within bounds and unoccupied.
fn is_valid_position(cells: [(i32, i32); 4], board: &BoardState) -> bool {
    for (x, y) in cells {
        if x < 0 || x >= BOARD_WIDTH as i32 || y < 0 || y >= BOARD_HEIGHT as i32 {
            return false;
        }
        if board.cells[y as usize][x as usize].is_some() {
            return false;
        }
    }
    true
}

/// Writes the active piece into BoardState and marks it dirty.
fn lock_piece(piece: &ActivePiece, board: &mut BoardState) {
    for (x, y) in piece_cells(piece) {
        board.cells[y as usize][x as usize] = Some(piece.kind.color());
    }
    board.dirty = true;
}

/// Clears any complete rows, shifts everything above down, returns number cleared.
fn clear_lines(board: &mut BoardState) -> usize {
    let mut cleared = 0;
    let mut y = 0;
    while y < BOARD_HEIGHT {
        if board.cells[y].iter().all(|c| c.is_some()) {
            for row in y..BOARD_HEIGHT - 1 {
                board.cells[row] = board.cells[row + 1];
            }
            board.cells[BOARD_HEIGHT - 1] = [None; BOARD_WIDTH];
            board.dirty = true;
            cleared += 1;
        } else {
            y += 1;
        }
    }
    cleared
}

// ========== SYSTEMS ==========

fn handle_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut piece: ResMut<ActivePiece>,
    mut board: ResMut<BoardState>,
) {
    if keys.just_pressed(KeyCode::ArrowLeft) {
        let moved = IVec2::new(piece.pos.x - 1, piece.pos.y);
        let cells = piece.kind.cells(piece.rotation).map(|(dx, dy)| (moved.x + dx, moved.y + dy));
        if is_valid_position(cells, &board) {
            piece.pos = moved;
        }
    }

    if keys.just_pressed(KeyCode::ArrowRight) {
        let moved = IVec2::new(piece.pos.x + 1, piece.pos.y);
        let cells = piece.kind.cells(piece.rotation).map(|(dx, dy)| (moved.x + dx, moved.y + dy));
        if is_valid_position(cells, &board) {
            piece.pos = moved;
        }
    }

    if keys.just_pressed(KeyCode::ArrowUp) {
        let new_rot = (piece.rotation + 1) % 4;
        let cells = piece.kind.cells(new_rot).map(|(dx, dy)| (piece.pos.x + dx, piece.pos.y + dy));
        if is_valid_position(cells, &board) {
            piece.rotation = new_rot;
        }
    }

    if keys.just_pressed(KeyCode::ArrowDown) {
        let moved = IVec2::new(piece.pos.x, piece.pos.y - 1);
        let cells = piece.kind.cells(piece.rotation).map(|(dx, dy)| (moved.x + dx, moved.y + dy));
        if is_valid_position(cells, &board) {
            piece.pos = moved;
        }
    }

    if keys.just_pressed(KeyCode::Space) {
        let mut moved = IVec2::new(piece.pos.x, piece.pos.y - 1);
        let mut cells = piece.kind.cells(piece.rotation).map(|(dx, dy)| (moved.x + dx, moved.y + dy));
        while is_valid_position(cells, &board) {
            piece.pos = moved;
            moved = IVec2::new(piece.pos.x, piece.pos.y - 1);
            cells = piece.kind.cells(piece.rotation).map(|(dx, dy)| (moved.x + dx, moved.y + dy));
        }
        lock_piece(&piece, &mut board);
    }
}

fn tick_gravity(
    time: Res<Time>,
    mut timer: ResMut<GravityTimer>,
    mut piece: ResMut<ActivePiece>,
    mut board: ResMut<BoardState>,
    mut commands: Commands,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }

    let moved = IVec2::new(piece.pos.x, piece.pos.y - 1);
    let cells = piece.kind.cells(piece.rotation).map(|(dx, dy)| (moved.x + dx, moved.y + dy));

    if is_valid_position(cells, &board) {
        piece.pos = moved;
    } else {
        // Lock the piece
        lock_piece(&piece, &mut board);
        clear_lines(&mut board);

        // Spawn next piece at the top
        commands.insert_resource(ActivePiece {
            kind: Tetromino::T,
            rotation: 0,
            pos: IVec2::new(BOARD_WIDTH as i32 / 2, BOARD_HEIGHT as i32 - 1),
        });
    }
}
