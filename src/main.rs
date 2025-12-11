use bevy::input::ButtonInput;
use bevy::render::camera::ScalingMode;
use bevy::{prelude::*, sprite};
mod inspector_plugin;
use inspector_plugin::InspectorPlugin;

const TILE_SIZE_PIXELS: f32 = 32.0;
const TILE_SCALE: Vec3 = Vec3::new(1.0 / TILE_SIZE_PIXELS, 1.0 / TILE_SIZE_PIXELS, 1.0);
const WORLD_TILE_SIZE: f32 = 1.0;

const Z_GROUND: f32 = 0.0;
const Z_PLAYER: f32 = 1.0;
const Z_ENEMY: f32 = 2.0;
const Z_TEXT: f32 = 10.0;

// Common components
#[derive(Component, Default)]
struct GridDirection(Vec3);
#[derive(Component)]
#[require(Transform, GridDirection, Visibility)]
struct Bullet;

// Example of bullet plugin
struct BulletPlugin;
impl Plugin for BulletPlugin {
    fn build(&self, _app: &mut App) {
        return;
    }
}

impl BulletPlugin {
    // TODO: translate it as event
    fn shoot(cmds: &mut Commands, shooter_pos: Vec3, direction: Vec3, font: &FontResource) {
        // Pick direction to shoot at
        let direction = if direction == Vec3::ZERO {
            Vec3::X
        } else {
            direction
        };

        // Spawn at given direction
        let spawn_pos = shooter_pos + direction + Vec3::Z * shooter_pos.z;

        let angle = (-direction).xy().to_angle();

        let (mut sprite, mut sprite_tr) = font.make_char_template(b'~');
        sprite.color = Color::srgba(1.0, 0.0, 0.0, 0.8);
        sprite_tr.translation.y = -0.33;

        let _bullet = cmds
            .spawn((
                Bullet,
                GridDirection(direction),
                Transform::from_translation(spawn_pos).with_rotation(Quat::from_rotation_z(angle)),
            ))
            .with_child((sprite, sprite_tr));
    }
}

//
// Example of player plugin
//
#[derive(Component)]
#[require(Transform, GridDirection, Visibility)]
struct Player;

#[derive(Resource, Default, Clone)]
struct PlayerSpriteSheetResource {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    n_frames: usize,
}

struct PlayerPlugin;
impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, (Self::load_player,))
            .add_systems(Startup, (Self::setup_player,))
            .add_systems(
                Update,
                (
                    Self::player_move,
                    Self::player_shoot.after(Self::player_move),
                ),
            );
    }
}

impl PlayerPlugin {
    /// Load sprite sheet for player character
    fn load_player(
        mut commands: Commands,
        asset_server: Res<AssetServer>,
        mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    ) {
        const N_FRAMES: u32 = 3;
        let image = asset_server.load("padded/SpriteSheet.png");
        let layout = TextureAtlasLayout::from_grid(
            UVec2::splat(32),
            N_FRAMES,
            1,
            Some(UVec2::new(2, 0)),
            None,
        );
        let layout = texture_atlas_layouts.add(layout);
        commands.insert_resource(PlayerSpriteSheetResource {
            image,
            layout,
            n_frames: N_FRAMES as usize,
        });
    }

    /// Create player character
    fn setup_player(mut commands: Commands, player_sheet: Res<PlayerSpriteSheetResource>) {
        commands.spawn((
            Name::new("Player"),
            Player,
            GridDirection::default(),
            Sprite::from_atlas_image(
                player_sheet.image.clone(),
                TextureAtlas {
                    layout: player_sheet.layout.clone(),
                    index: 0,
                },
            ),
            Transform::from_xyz(0.0, 0.0, Z_PLAYER).with_scale(TILE_SCALE),
        ));
    }

    /// Convert input key to -1.0 / +1.0
    fn input_to_f32(input: &ButtonInput<KeyCode>, neg: KeyCode, pos: KeyCode) -> f32 {
        if input.just_pressed(neg) {
            -1.0
        } else if input.just_pressed(pos) {
            1.0
        } else {
            0.0
        }
    }

    /// Move player around the map
    fn player_move(
        mut query: Query<(&mut Transform, &mut Sprite, &mut GridDirection), With<Player>>,
        keyboard: Res<ButtonInput<KeyCode>>,
        player_sprite_sheet: Res<PlayerSpriteSheetResource>,
    ) {
        let direction = Vec3::new(
            Self::input_to_f32(&keyboard, KeyCode::ArrowLeft, KeyCode::ArrowRight),
            Self::input_to_f32(&keyboard, KeyCode::ArrowDown, KeyCode::ArrowUp),
            0.0,
        );

        if direction != Vec3::ZERO {
            let Ok((mut transform, mut sprite, mut grid_dir)) = query.single_mut() else {
                return;
            };
            transform.translation += direction;
            if let Some(texture_atlas) = &mut sprite.texture_atlas {
                texture_atlas.index = (texture_atlas.index + 1) % player_sprite_sheet.n_frames
            }

            grid_dir.0 = direction;
        }
    }

    fn player_shoot(
        mut cmds: Commands,
        q: Query<(&Transform, &GridDirection), With<Player>>,
        keyboard: Res<ButtonInput<KeyCode>>,
        font: Res<FontResource>,
    ) {
        if !keyboard.just_pressed(KeyCode::Space) {
            return;
        }

        let Ok((p_transform, p_direction)) = q.single() else {
            return;
        };

        // Figure out where to spawn the bullet
        BulletPlugin::shoot(&mut cmds, p_transform.translation, p_direction.0, &font);
    }
}

//
// INIT
//
fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: (800.0, 600.0).into(),
                        title: "Title".into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()), // Pixel-art friendly
        )
        .add_plugins((PlayerPlugin, BulletPlugin))
        .add_systems(PreStartup, (load_font,))
        .add_systems(Startup, (setup_grid, setup_camera, setup_hello_world))
        .init_resource::<FontResource>()
        .init_resource::<PlayerSpriteSheetResource>()
        .add_plugins(InspectorPlugin)
        .run();
}

//
// CAMERA
//
fn setup_camera(mut commands: Commands) {
    let projection = OrthographicProjection {
        scaling_mode: ScalingMode::WindowSize,
        scale: TILE_SCALE.x,
        ..OrthographicProjection::default_2d()
    };

    commands.spawn((Camera2d, Projection::Orthographic(projection)));
}

//
// MAP
//
fn setup_grid(mut commands: Commands) {
    let grid_range = 5;

    for x in -grid_range..grid_range {
        for y in -grid_range..grid_range {
            commands.spawn((
                Sprite {
                    color: generate_color(x, y),
                    custom_size: Some(Vec2::splat(WORLD_TILE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(x as f32, y as f32, Z_GROUND),
            ));
        }
    }
}

fn generate_color(x: i32, y: i32) -> Color {
    if x == 0 && y == 0 {
        return Color::srgb(1.0, 1.0, 1.0);
    }
    let factor = 1.0 - 0.5 * ((x.abs() <= 1 && y.abs() <= 1) as i32) as f32;
    // voronoise
    let p = Vec2::new(x as f32, y as f32);
    let x = p.dot(Vec2::new(127.1, 311.7));
    let y = p.dot(Vec2::new(269.5, 183.3));
    let z = p.dot(Vec2::new(419.2, 371.9));
    let rgb = (Vec3::new(x.sin(), y.sin(), z.sin()) * 43758.5453).fract();
    let rgb = rgb.abs() * factor;

    Color::srgb(rgb.x, rgb.y, rgb.z)
}

//
// FONT RENDERING
//

#[derive(Component)]
#[require(Transform, Visibility)]
struct BitmapFontText;

#[derive(Resource, Default, Clone)]
struct FontResource {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

impl FontResource {
    fn make_char_template(&self, ch: u8) -> (Sprite, Transform) {
        (
            Sprite::from_atlas_image(
                self.image.clone(),
                TextureAtlas {
                    layout: self.layout.clone(),
                    index: ch as usize,
                },
            ),
            Transform::from_scale(TILE_SCALE),
        )
    }
}

fn load_font(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let image: Handle<Image> = asset_server.load("padded/moderndos-16x32.png");
    let layout =
        TextureAtlasLayout::from_grid(UVec2::new(16, 32), 32, 8, Some(UVec2::splat(2)), None);
    let layout = texture_atlas_layouts.add(layout);

    commands.insert_resource(FontResource { image, layout });
}

/// Spawn bytes line
/// `commands`: ECS commands
/// `font`: Resource for the font, expected the system have used Res<FontResource>
/// `line`: List of bytes to render on a single line(y=0)
/// `width`: Width of each character in world tiles
///
/// `width`=1.0 will place one character to per one tile,
/// `width`=0.5 for "normal" ratio of the font, as it was 8x16)
///
/// Function will create an entity at (0, 0, 0),
/// First letter is placed at (0,0,0).
/// Letters are aligned per center.
fn spawn_bytes_line(
    commands: &mut Commands,
    font: &FontResource,
    line: &[u8],
    width: f32,
) -> Entity {
    let letters = line.iter().enumerate().map(|(i, &ch)| {
        let (sprite, mut tr) = font.make_char_template(ch);
        tr.translation.x = i as f32 * width;
        (sprite, tr)
    });

    commands
        .spawn((BitmapFontText,))
        .with_children(|parent| {
            for letter in letters {
                parent.spawn(letter);
            }
        })
        .id()
}

fn setup_hello_world(mut commands: Commands, font: Res<FontResource>) {
    let entity = spawn_bytes_line(&mut commands, &font, b"Hello", 0.5);
    commands
        .entity(entity)
        .insert(Transform::from_xyz(0.0, 2.0, Z_TEXT));
}
