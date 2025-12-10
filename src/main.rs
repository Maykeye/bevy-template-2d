use bevy::prelude::*;
use bevy::render::camera::ScalingMode;
mod inspector_plugin;
use inspector_plugin::InspectorPlugin;

const TILE_SIZE_PIXELS: f32 = 32.0;
const WORLD_TILE_SIZE: f32 = 1.0;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: (800.0, 600.0).into(),
                        title: "Bevy Tiled Camera".into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins(InspectorPlugin)
        .add_systems(Startup, (setup, setup_player))
        .run();
}

fn setup_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let zoom_scale = 1.0 / TILE_SIZE_PIXELS;
    let texture = asset_server.load("padded/SpriteSheet_padded.png");
    let layout =
        TextureAtlasLayout::from_grid(UVec2::splat(32), 3, 1, Some(UVec2::new(2, 0)), None);
    let texture_atlas_layout = texture_atlas_layouts.add(layout);

    commands.spawn((
        Sprite::from_atlas_image(
            texture,
            TextureAtlas {
                layout: texture_atlas_layout,
                index: 0,
            },
        ),
        Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(zoom_scale, zoom_scale, 1.0)),
        //animation_indices,
        //AnimationTimer(Timer::from_seconds(0.1, TimerMode::Repeating)),
    ));
}

fn setup(mut commands: Commands) {
    let zoom_scale = 1.0 / TILE_SIZE_PIXELS;
    let projection = OrthographicProjection {
        scaling_mode: ScalingMode::WindowSize,
        scale: zoom_scale,
        ..OrthographicProjection::default_2d()
    };

    commands.spawn((Camera2d, Projection::Orthographic(projection)));

    let grid_range = 50;

    for x in -grid_range..grid_range {
        for y in -grid_range..grid_range {
            commands.spawn((
                Sprite {
                    color: generate_color(x, y),
                    custom_size: Some(Vec2::splat(WORLD_TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(x as f32, y as f32, 0.0),
            ));
        }
    }
}

fn generate_color(x: i32, y: i32) -> Color {
    if x == 0 && y == 0 {
        return Color::srgb(1.0, 1.0, 1.0);
    }
    let factor = if x.abs() <= 1 && y.abs() <= 1 {
        0.5
    } else {
        1.0
    };
    // voronoise
    let p = Vec2::new(x as f32, y as f32);
    let x = p.dot(Vec2::new(127.1, 311.7));
    let y = p.dot(Vec2::new(269.5, 183.3));
    let z = p.dot(Vec2::new(419.2, 371.9));
    let rgb = (Vec3::new(x.sin(), y.sin(), z.sin()) * 43758.5453).fract();
    let rgb = rgb.abs() * factor;

    Color::srgb(rgb.x, rgb.y, rgb.z)
}
