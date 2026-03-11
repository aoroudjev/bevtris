use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::{BOARD_WIDTH, BOARD_HEIGHT, CELL_SIZE, WINDOW_SIZE};
use crate::hud::setup_hud;
use crate::piece::{ActivePiece, BoardState, LockedBlock};

// ========== COMPONENTS ==========

#[derive(Component)]
pub struct BoardBackground;

#[derive(Component)]
pub struct BoardRoot;

#[derive(Component)]
pub struct CellIndexLabel;

// ========== RESOURCES ==========

#[derive(Resource)]
pub struct BoardLayout {
    pub cell_size: f32,
    pub origin: Vec3,
    pub width: usize,
    pub height: usize,
}

impl BoardLayout {
    pub fn board_pixel_size(&self) -> Vec3 {
        Vec3::new(
            self.width as f32 * self.cell_size,
            self.height as f32 * self.cell_size,
            0.0,
        )
    }

    /// Cell location (center of cell) in world
    pub fn cell_center_world(&self, cell_x: usize, cell_y: usize) -> Vec3 {
        Vec3::new(
            self.origin.x + (cell_x as f32 + 0.5) * self.cell_size,
            self.origin.y + (cell_y as f32 + 0.5) * self.cell_size,
            1.0,
        )
    }
}

// ========== PLUGIN ==========

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BoardLayout {
            cell_size: CELL_SIZE,
            origin: Vec3::ZERO,
            width: BOARD_WIDTH,
            height: BOARD_HEIGHT,
        });

        app.insert_resource(BoardState {
            cells: [[None; BOARD_WIDTH]; BOARD_HEIGHT],
            dirty: false,
        });

        app.add_systems(
            Startup,
            (
                setup_camera,
                setup_board,
                setup_hud,
                update_board_layout_from_window,
            )
                .chain(),
        );

        app.add_systems(
            Update,
            (
                clear_stale_cell_labels,
                update_board_layout_from_window,
                draw_locked_blocks,
                draw_active_piece,
                draw_board_grid,
                spawn_cell_index_labels,
            ),
        );
    }
}

// ========== STARTUP SYSTEMS ==========

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn setup_board(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let root = commands
        .spawn((
            BoardRoot,
            Transform::default(),
            GlobalTransform::default(),
            InheritedVisibility::default(),
        ))
        .id();

    commands.entity(root).with_children(|p| {
        p.spawn((
            BoardBackground,
            Mesh2d(meshes.add(Rectangle::new(WINDOW_SIZE.0 as f32, WINDOW_SIZE.1 as f32))),
            MeshMaterial2d(materials.add(Color::srgb(0.0, 0.0, 0.0))),
        ));

        for y in 0..BOARD_HEIGHT {
            for x in 0..BOARD_WIDTH {
                p.spawn((
                    LockedBlock { x, y },
                    Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
                    MeshMaterial2d(materials.add(Color::srgba(0.0, 0.0, 0.0, 0.0))),
                    Transform::default(),
                    Visibility::Hidden,
                ));
            }
        }
    });
}

// ========== UPDATE SYSTEMS ==========

pub fn update_board_layout_from_window(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut layout: ResMut<BoardLayout>,
) {
    let window = windows.single().expect("Window not found");

    let win_w = window.resolution.width();
    let win_h = window.resolution.height();

    let hud_w = win_w / 3.0;

    let pad = 20.0;
    let play_w = (win_w - hud_w - pad * 2.0).max(1.0);
    let play_h = (win_h - pad * 2.0).max(1.0);

    let base_board_w = BOARD_WIDTH as f32 * CELL_SIZE;
    let base_board_h = BOARD_HEIGHT as f32 * CELL_SIZE;

    let scale = (play_w / base_board_w).min(play_h / base_board_h).min(1.0);

    layout.cell_size = (CELL_SIZE * scale).max(10.0);

    let board_w = BOARD_WIDTH as f32 * layout.cell_size;
    let board_h = BOARD_HEIGHT as f32 * layout.cell_size;

    let left_edge = -win_w * 0.5;
    let play_center_x = left_edge + play_w * 0.5 + pad;
    let play_center = Vec3::new(play_center_x, 0.0, 0.0);

    layout.origin = play_center - Vec3::new(board_w * 0.5, board_h * 0.5, 0.0);
}

fn draw_board_grid(mut gizmos: Gizmos, layout: Res<BoardLayout>) {
    let spacing = Vec2::splat(layout.cell_size);

    let board_size = Vec2::new(
        layout.width as f32 * layout.cell_size,
        layout.height as f32 * layout.cell_size,
    );

    let board_origin = Vec2::new(layout.origin.x, layout.origin.y);
    let grid_center = board_origin + board_size * 0.5;

    let isometry = Isometry2d::new(grid_center, Rot2::default());

    gizmos.grid_2d(
        isometry,
        UVec2::new(layout.width as u32, layout.height as u32),
        spacing,
        Color::srgba(1.0, 1.0, 1.0, 0.1),
    );

    gizmos.rect_2d(isometry, board_size, Color::srgba(1.0, 1.0, 1.0, 0.1))
}

fn spawn_cell_index_labels(mut commands: Commands, layout: Res<BoardLayout>) {
    for y in 0..layout.height {
        for x in 0..layout.width {
            let pos = layout.cell_center_world(x, y);

            commands.spawn((
                Text2d::new(format!("{},{}", x, y)),
                TextFont {
                    font_size: layout.cell_size * 0.35,
                    ..default()
                },
                TextColor(Color::WHITE),
                Transform::from_translation(pos + Vec3::Z * 2.0),
                CellIndexLabel,
            ));
        }
    }
}

fn clear_stale_cell_labels(mut commands: Commands, query: Query<Entity, With<CellIndexLabel>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

fn draw_locked_blocks(
    mut board: ResMut<BoardState>,
    layout: Res<BoardLayout>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut query: Query<(&LockedBlock, &mut Transform, &mut Visibility, &MeshMaterial2d<ColorMaterial>)>,
) {
    if board.dirty {
        for (block, mut transform, mut visibility, mat_handle) in query.iter_mut() {
            match board.cells[block.y][block.x] {
                Some(color) => {
                    transform.translation = layout.cell_center_world(block.x, block.y);
                    transform.scale = Vec3::splat(layout.cell_size);
                    *visibility = Visibility::Visible;
                    if let Some(mat) = materials.get_mut(&mat_handle.0) {
                        mat.color = color;
                    }
                }
                None => {
                    *visibility = Visibility::Hidden;
                }
            }
        }
        board.dirty = false;
    }
}

fn draw_active_piece(
    piece: Option<Res<ActivePiece>>,
    layout: Res<BoardLayout>,
    mut gizmos: Gizmos,
) {
    let Some(piece) = piece else { return };
    let color = piece.kind.color();
    let size = Vec2::splat(layout.cell_size);

    for (dx, dy) in piece.kind.cells(piece.rotation) {
        let x = piece.pos.x + dx;
        let y = piece.pos.y + dy;
        if x >= 0 && y >= 0 {
            let pos = layout.cell_center_world(x as usize, y as usize);
            let iso = Isometry2d::new(pos.truncate(), Rot2::default());
            gizmos.rect_2d(iso, size, color);
        }
    }
}
