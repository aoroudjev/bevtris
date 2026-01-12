use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};

const WINDOW_SIZE: (usize, usize) = (500, 600);
const BOARD_WIDTH: usize = 10;
const BOARD_HEIGHT: usize = 20;
const CELL_SIZE: f32 = 20.0;
const HUD_PANEL_W: f32 = 200.0;
const BORDER_THICKNESS: f32 = 5.0;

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
        .add_plugins(BoardPlugin)
        .run();
}

// ========== BOARD ==========
pub struct BoardPlugin;

#[derive(Resource)]
pub struct BoardLayout {
    cell_size: f32,
    origin: Vec2,
    width: usize,
    height: usize,
}

impl BoardLayout {
    pub fn board_pixel_size(&self) -> Vec2 {
        Vec2::new(
            self.width as f32 * self.cell_size,
            self.height as f32 * self.cell_size,
        )
    }

    pub fn cell_center_world(&self, cell_x: usize, cell_y: usize) -> Vec2 {
        Vec2::new(
            self.origin.x + (cell_x as f32 + self.cell_size / 2.0),
            self.origin.y + (cell_y as f32 + self.cell_size / 2.0),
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

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        let board_px = Vec2::new(
            BOARD_WIDTH as f32 * CELL_SIZE as f32,
            BOARD_HEIGHT as f32 * CELL_SIZE as f32,
        );

        // Shift board left for HUD space on right
        let left_offset = -(HUD_PANEL_W as f32 * 0.5);
        let board_center = Vec2::new(left_offset - (board_px.x * 0.5) - 20.0, 0.0);
        let board_origin = board_center - board_px * 0.5;

        app.add_systems(Startup, (setup_camera, setup_board, setup_hud).chain());
        app.insert_resource(BoardLayout {
            cell_size: CELL_SIZE,
            origin: board_origin,
            width: BOARD_WIDTH,
            height: BOARD_HEIGHT,
        });
    }
}

fn setup_board(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    layout: Res<BoardLayout>,
) {
    let board_px = layout.board_pixel_size();
    let board_center = layout.origin + board_px / 2.0;

    let root = commands
        .spawn((BoardRoot, Transform::default(), GlobalTransform::default()))
        .id();

    // Board Background
    commands.entity(root).with_children(|p| {
        p.spawn((
            BoardBackground,
            Mesh2d(meshes.add(Rectangle::new(WINDOW_SIZE.0 as f32, WINDOW_SIZE.1 as f32))),
            MeshMaterial2d(materials.add(Color::srgb(0.2, 0.2, 0.3))),
        ));
    });

    // Border: 4 thin rectangles around the board
    let thickness = BORDER_THICKNESS;
    let half_w = board_px.x * 0.5;
    let half_h = board_px.y * 0.5;

    let border_mat = materials.add(Color::srgb(0.75, 0.75, 0.85));

    commands.entity(root).with_children(|p| {
        // Left
        p.spawn((
            Mesh2d(meshes.add(Rectangle::new(thickness, board_px.y + 2.0 * thickness))),
            MeshMaterial2d(border_mat.clone()),
            Transform::from_translation(Vec3::new(
                board_center.x - half_w - thickness * 0.5,
                board_center.y,
                0.5,
            )),
        ));
        // Right
        p.spawn((
            Mesh2d(meshes.add(Rectangle::new(thickness, board_px.y + 2.0 * thickness))),
            MeshMaterial2d(border_mat.clone()),
            Transform::from_translation(Vec3::new(
                board_center.x + half_w + thickness * 0.5,
                board_center.y,
                0.5,
            )),
        ));
        // Bottom
        p.spawn((
            Mesh2d(meshes.add(Rectangle::new(board_px.x, thickness))),
            MeshMaterial2d(border_mat.clone()),
            Transform::from_translation(Vec3::new(
                board_center.x,
                board_center.y - half_h - thickness * 0.5,
                0.5,
            )),
        ));
        // Top
        p.spawn((
            Mesh2d(meshes.add(Rectangle::new(board_px.x, thickness))),
            MeshMaterial2d(border_mat),
            Transform::from_translation(Vec3::new(
                board_center.x,
                board_center.y + half_h + thickness * 0.5,
                0.5,
            )),
        ));
    });
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn setup_hud(mut commands: Commands) {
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
            BackgroundColor(Color::srgb(0.10, 0.10, 0.12)),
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
                    width: Val::Px(160.0),
                    height: Val::Px(160.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.14, 0.14, 0.18)),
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
