use std::cell::Cell;
use std::thread::spawn;
use bevy::prelude::*;
use bevy::window::{PresentMode, PrimaryWindow, WindowResolution};

const WINDOW_SIZE: (usize, usize) = (1000, 1200);
const BOARD_WIDTH: usize = 10;
const BOARD_HEIGHT: usize = 20;
const CELL_SIZE: f32 = 40.0;
const HUD_PANEL_W: f32 = WINDOW_SIZE.0 as f32 / 3.0;
const BORDER_THICKNESS: f32 = 5.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevtris".into(),
                resolution: WindowResolution::new(WINDOW_SIZE.0 as u32, WINDOW_SIZE.1 as u32),
                present_mode: PresentMode::AutoVsync,
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(BoardPlugin)
        .run();
}

// ========== BOARD ==========
pub struct BoardPlugin;

#[derive(Resource)]
pub struct BoardLayout {
    cell_size: f32,
    origin: Vec3,
    width: usize,
    height: usize,
}

impl BoardLayout {
    pub fn board_pixel_size(&self) -> Vec3 {
        Vec3::new(
            self.width as f32 * self.cell_size,
            self.height as f32 * self.cell_size,
            0.0
        )
    }

    pub fn cell_center_world(&self, cell_x: usize, cell_y: usize) -> Vec3 {
        Vec3::new(
            self.origin.x + (cell_x as f32 + 0.5) * self.cell_size,
            self.origin.y + (cell_y as f32 + 0.5) * self.cell_size,
            0.0
        )
    }
}

#[derive(Component)]
struct BoardBackground;

#[derive(Component)]
struct BoardRoot;

#[derive(Component)]
struct HudRoot;

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct LinesText;

#[derive(Component)]
struct CellIndexLabel;

impl Plugin for BoardPlugin {

    fn build(&self, app: &mut App) {
        app.insert_resource(BoardLayout {
            cell_size: CELL_SIZE,
            origin: Vec3::ZERO,
            width: BOARD_WIDTH,
            height: BOARD_HEIGHT,
        });

        app.add_systems(
            Startup,
            (
                setup_camera,
                setup_board,
                setup_hud,
                update_board_layout_from_window,
                spawn_cell_index_labels,
            ).chain(),
        );

        app.add_systems(
            Update,
            (
                update_board_layout_from_window,
                draw_board_grid,
            ),
        );
    }
}

fn update_board_layout_from_window(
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

fn setup_board(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    layout: Res<BoardLayout>,
) {
    let board_px = layout.board_pixel_size();
    let board_center = layout.origin + board_px / 2.0;
    println!("Board Center: {}", board_center);
    println!("Board Origin: {}", layout.origin);

    let root = commands
        .spawn((
            BoardRoot,
            Transform::default(),
            GlobalTransform::default(),
            InheritedVisibility::default(),
        ))
        .id();

    // Board Background
    commands.entity(root).with_children(|p| {
        p.spawn((
            BoardBackground,
            Mesh2d(meshes.add(Rectangle::new(WINDOW_SIZE.0 as f32, WINDOW_SIZE.1 as f32))),
            MeshMaterial2d(materials.add(Color::srgb(0.0, 0.0, 0.0))),
        ));
    });
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn setup_hud(mut commands: Commands) {
    let hud_margin = 5.0;

    commands
        .spawn((
            HudRoot,
            Node {
                width: Val::Px(HUD_PANEL_W),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                padding: UiRect::all(Val::Px(14.0)),
                row_gap: Val::Px(10.0),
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
                    width: Val::Px(HUD_PANEL_W - hud_margin),
                    height: Val::Px(HUD_PANEL_W - hud_margin),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.0, 0.0, 0.0, )),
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

fn draw_board_grid(
    mut gizmos: Gizmos,
    layout: Res<BoardLayout>,
) {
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
        Color::srgba(1.0,1.0,1.0, 0.1),
    );

    gizmos.rect_2d(isometry, board_size, Color::srgba(1.0,1.0,1.0, 0.1),)
}
fn spawn_cell_index_labels(
    mut commands: Commands,
    layout: Res<BoardLayout>,
) {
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

// ========== BLOCK ==========
// TODO: Parent? Color?
#[derive(Component)]
struct BlockColor(Color);

#[derive(Component)]
struct Family(Shape); //TODO: I don't think this will work as I want

// ========== SHAPE ==========
#[derive(Component)]
struct Shape(Color);

// ========== ???? ==========
