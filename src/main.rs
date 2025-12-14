use bevy::input::ButtonInput;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::{camera::ScalingMode, window::WindowResized};
use core::f32;
use std::time::Duration;

mod inspector_plugin;
use inspector_plugin::InspectorPlugin;
use rand::{Rng, rng};

#[path = "./tests/test_enemies.rs"]
mod test_enemies;
#[path = "./tests/test_helper.rs"]
mod test_helper;
#[path = "./tests/test_utils.rs"]
mod test_utils;

const WORLD_SIZE: UVec2 = UVec2::new(32, 32);
const PIXELS_PER_UNIT: f32 = 32.0;
const Z_GROUND: f32 = 0.0;
const Z_CREATURES: f32 = 1.0;
const PLR_MOVE_PER_SEC: f32 = 5.0;
const BLT_SPEED_PER_SEC: f32 = 10.0;
const ENM_SPAWN_PER_SEC_START: f32 = 2.0;
const ENM_MOVE_PER_SEC: f32 = 1.50;

///
/// Example of common systems plugin
///
// Common components and systems and tools
#[derive(Component, Default, Debug, Reflect)]
#[require(Visibility, Transform)]
struct Creature;
#[derive(Component, Clone, Copy, Debug, Reflect)]
#[require(Visibility, Transform)]
enum ActiveGameObject {
    Garbage,
    Bullet,
    Enemy,
}

#[derive(Component, Default)]
struct GridDirection(Vec3);

#[derive(Component)]
struct DespawnIn(Timer);

impl DespawnIn {
    fn from_secs_f32(secs: f32) -> Self {
        DespawnIn(Timer::from_seconds(secs, TimerMode::Once))
    }
}

struct CommonUtilsPlugin;
impl Plugin for CommonUtilsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, Self::despawn_scheduled_entities);
    }
}

impl CommonUtilsPlugin {
    fn despawn_scheduled_entities(
        mut commands: Commands,
        q: Query<(Entity, &mut DespawnIn)>,
        time: Res<Time<Virtual>>,
    ) {
        for (e, mut despawn_in) in q {
            despawn_in.0.tick(time.delta());
            if despawn_in.0.just_finished() {
                commands.entity(e).despawn();
            }
        }
    }
}

pub trait SpriteExt {
    fn to_unit(self) -> Self;
}

impl SpriteExt for Sprite {
    fn to_unit(mut self) -> Self {
        self.custom_size = Some(Vec2::ONE);
        self
    }
}

//
// Example of bullet plugin
//

#[derive(Component)]
struct BulletMove {
    direction: Vec3,
    timer: Timer,
}
struct BulletPlugin;
impl Plugin for BulletPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, Self::move_bullet)
            .add_observer(Self::spawn_bullet);
    }
}

#[derive(Event)]
pub struct SpawnBulletEvent {
    pub position: Vec3,
    pub direction: Vec3,
    pub sprite_index: u8,
    pub sprite_color: Color,
    pub sprite_translation: Vec3,
    pub sprite_rotation: f32,
    pub move_delay: Duration,
    pub lifetime: Duration,
}

impl SpawnBulletEvent {
    pub fn new(position: Vec3, direction: Vec3, bullet_sprite: u8) -> Self {
        Self {
            position,
            direction,
            sprite_index: bullet_sprite,
            sprite_color: Color::default(),
            sprite_translation: Vec3::ZERO,
            sprite_rotation: 0.0,
            move_delay: Duration::from_secs_f32(1.0 / BLT_SPEED_PER_SEC),
            lifetime: Duration::from_secs_f32(1.0),
        }
    }
}

impl BulletPlugin {
    //
    // Event that is triggered from other systems to spawn bullet
    //
    fn spawn_bullet(ev: On<SpawnBulletEvent>, mut cmds: Commands, font: Res<FontResource>) {
        // Ensure direction is normal
        let direction = if ev.direction == Vec3::ZERO {
            Vec3::X
        } else {
            ev.direction
        };

        // Calculate first frame position (it always adds direction)
        let spawn_pos = ev.position + direction;

        let angle = (-direction).xy().to_angle() + ev.sprite_rotation;

        let (tr, mut sprite) = font.make_char_template(spawn_pos, ev.sprite_index);
        sprite.color = ev.sprite_color;

        let _bullet = cmds.spawn((
            Name::new("bullet"),
            ActiveGameObject::Bullet,
            DespawnIn::from_secs_f32(ev.lifetime.as_secs_f32()),
            BulletMove {
                direction,
                timer: Timer::new(ev.move_delay, TimerMode::Repeating),
            },
            sprite,
            tr.with_rotation(Quat::from_rotation_z(angle)),
        ));
    }

    fn move_bullet(q: Query<(&mut Transform, &mut BulletMove)>, vtime: Res<Time<Virtual>>) {
        for (mut tr, mut mov) in q {
            mov.timer.tick(vtime.delta());
            if mov.timer.just_finished() {
                tr.translation += mov.direction;
            }
        }
    }
}

//
// Example of enemy plugin
//

#[derive(Component)]
struct EnemySpawner(Timer);
#[derive(Component)]
struct EnemyMovementDelay(Timer);

struct EnemyPlugin;
impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, Self::spawner_setup)
            .add_systems(
                PreUpdate,
                (
                    Self::enemies_spawn,
                    Self::enemies_time_tick,
                    Self::enemies_move,
                    Self::enemies_collide,
                )
                    .chain(),
            );
    }
}

impl EnemyPlugin {
    fn enemies_collide(
        mut cmds: Commands,
        mut param_set: ParamSet<(
            Query<(Entity, &Transform, &ActiveGameObject), Without<Player>>,
            Query<(&mut Sprite, &mut ActiveGameObject)>,
        )>,
    ) {
        fn find_occupants(
            mut q_search: Query<(Entity, &Transform, &ActiveGameObject), Without<Player>>,
        ) -> HashMap<IVec2, Vec<(Entity, ActiveGameObject)>> {
            let mut destroy_me = HashMap::new();
            for (ent, tr, obj) in q_search.iter_mut() {
                let pos = tr.translation.xy().as_ivec2();
                let ents = destroy_me.entry(pos).or_insert_with(|| vec![]);

                ents.push((ent, *obj));
            }
            destroy_me
        }

        fn handle_collision(
            cmds: &mut Commands,
            destroy_me: HashMap<IVec2, Vec<(Entity, ActiveGameObject)>>,
            mut q_edit: Query<(&mut Sprite, &mut ActiveGameObject)>,
        ) {
            let mut rng = rng();
            destroy_me
                .into_iter()
                .map(|(_, v)| v)
                .filter(|v| v.len() > 1)
                .flatten()
                .for_each(|(ent, obj)| match obj {
                    ActiveGameObject::Bullet => {
                        cmds.entity(ent).despawn();
                    }
                    ActiveGameObject::Enemy => {
                        if let Ok((mut sp, mut obj)) = q_edit.get_mut(ent) {
                            if let Some(atlas) = &mut sp.texture_atlas {
                                atlas.index = rng.random_range(b'A'..=b'Z') as usize;
                            }
                            *obj = ActiveGameObject::Garbage;
                        }

                        cmds.entity(ent).remove::<EnemyMovementDelay>();
                    }
                    ActiveGameObject::Garbage => { /*NOP*/ }
                });
        }

        let destroy_me = find_occupants(param_set.p0());
        handle_collision(&mut cmds, destroy_me, param_set.p1());
    }

    fn enemies_move(
        q: Query<(&mut Transform, &EnemyMovementDelay), Without<Player>>,
        p: Query<&Transform, With<Player>>,
    ) {
        let Ok(player_pos) = p.single() else { return };
        let player_pos = player_pos.translation;

        for (mut tr, delay) in q {
            if !delay.0.just_finished() {
                continue;
            }
            let delta = player_pos.as_ivec3() - tr.translation.as_ivec3();
            if delta == IVec3::ZERO {
                // TODO: game over
                continue;
            }

            let delta = delta.signum();
            tr.translation += delta.as_vec3();
        }
    }

    fn enemies_time_tick(q: Query<&mut EnemyMovementDelay>, time: Res<Time<Virtual>>) {
        for mut enm_move in q {
            enm_move.0.tick(time.delta());
        }
    }

    fn spawner_setup(mut cmds: Commands) {
        cmds.spawn((
            Name::new("Spawner"),
            EnemySpawner(Timer::new(
                Duration::from_secs_f32(ENM_SPAWN_PER_SEC_START),
                TimerMode::Repeating,
            )),
        ));
    }

    fn enemies_spawn(
        mut cmds: Commands,
        mut q_spawner: Query<&mut EnemySpawner>,
        q_creatures: Query<&Transform, (With<Creature>, Without<EnemySpawner>)>,
        time: Res<Time<Virtual>>,
        font: Res<FontResource>,
    ) {
        let Ok(mut spawner) = q_spawner.single_mut() else {
            return;
        };
        spawner.0.tick(time.delta());
        if !spawner.0.just_finished() {
            return;
        }

        let mut rng = rng();
        let xy = IVec2::new(
            rng.random_range(0..WORLD_SIZE.x) as i32,
            rng.random_range(0..WORLD_SIZE.y) as i32,
        );

        if q_creatures
            .iter()
            .any(|other| other.translation.xy().as_ivec2() == xy)
        {
            return;
        }

        let sprite_idx = rng.random_range(1..=2);
        let pos = Vec3::new(xy.x as f32, xy.y as f32, Z_CREATURES);

        let (tr, mut sprite) = font.make_char_template(pos, sprite_idx);

        sprite.color = Color::srgb(
            rng.random_range(0.6..1.0),
            rng.random_range(0.6..1.0),
            rng.random_range(0.6..1.0),
        );

        cmds.spawn((
            ActiveGameObject::Enemy,
            tr,
            Name::new("Enemy"),
            EnemyMovementDelay(Timer::from_seconds(
                1.0 / ENM_MOVE_PER_SEC,
                TimerMode::Repeating,
            )),
            sprite,
        ));
    }
}

//
// Example of player plugin
//
#[derive(Component)]
#[require(Transform, GridDirection, Visibility, Creature)]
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
            .add_systems(PreUpdate, Self::player_tick_timers)
            .add_systems(
                Update,
                (
                    Self::player_move,
                    Self::player_shoot.after(Self::player_move),
                ),
            );
    }
}

#[derive(Component)]
struct PlayerMovementDelay(Timer);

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
        let mut timer = Timer::new(
            Duration::from_secs_f32(1.0 / PLR_MOVE_PER_SEC),
            TimerMode::Once,
        );
        timer.finish();

        let player_pos = Vec3::new(
            WORLD_SIZE.x as f32 / 2.0,
            WORLD_SIZE.y as f32 / 2.0,
            Z_CREATURES,
        )
        .floor();

        commands.spawn((
            Name::new("Player"),
            Player,
            GridDirection(Vec3::X),
            PlayerMovementDelay(timer),
            Sprite::from_atlas_image(
                player_sheet.image.clone(),
                TextureAtlas {
                    layout: player_sheet.layout.clone(),
                    index: 0,
                },
            )
            .to_unit(),
            Transform::from_translation(player_pos),
        ));
    }

    /// Convert input key to -1.0 / +1.0
    fn input_to_f32(input: &ButtonInput<KeyCode>, neg: KeyCode, pos: KeyCode) -> f32 {
        if input.pressed(neg) {
            -1.0
        } else if input.pressed(pos) {
            1.0
        } else {
            0.0
        }
    }

    /// Update timers associated with player
    fn player_tick_timers(q: Query<&mut PlayerMovementDelay>, time: Res<Time<Virtual>>) {
        for mut plr_move in q {
            plr_move.0.tick(time.delta());
        }
    }

    /// Move player around the map
    fn player_move(
        mut query: Query<
            (
                &mut Transform,
                &mut Sprite,
                &mut GridDirection,
                &mut PlayerMovementDelay,
            ),
            With<Player>,
        >,
        keyboard: Res<ButtonInput<KeyCode>>,
        player_sprite_sheet: Res<PlayerSpriteSheetResource>,
    ) {
        let direction = Vec3::new(
            Self::input_to_f32(&keyboard, KeyCode::ArrowLeft, KeyCode::ArrowRight),
            Self::input_to_f32(&keyboard, KeyCode::ArrowDown, KeyCode::ArrowUp),
            0.0,
        );
        if direction == Vec3::ZERO {
            return;
        }

        let Ok((mut transform, mut sprite, mut grid_dir, mut delay)) = query.single_mut() else {
            return;
        };

        if !delay.0.is_finished() {
            return;
        }
        delay.0.reset();
        transform.translation += direction;
        if let Some(texture_atlas) = &mut sprite.texture_atlas {
            texture_atlas.index = (texture_atlas.index + 1) % player_sprite_sheet.n_frames
        }

        grid_dir.0 = direction;
    }

    fn player_shoot(
        mut cmds: Commands,
        q: Query<(&Transform, &GridDirection), With<Player>>,
        keyboard: Res<ButtonInput<KeyCode>>,
    ) {
        if !keyboard.just_pressed(KeyCode::Space) {
            return;
        }

        let Ok((p_transform, p_direction)) = q.single() else {
            return;
        };

        cmds.trigger(SpawnBulletEvent {
            sprite_color: Color::srgba(1.0, 0.0, 0.1, 0.9),
            sprite_rotation: f32::consts::FRAC_PI_2,
            ..SpawnBulletEvent::new(p_transform.translation, p_direction.0, b'W')
        });
    }
}

//
// INIT
//
fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins.set(ImagePlugin::default_nearest()), // Pixel-art friendly
        )
        .add_plugins((CommonUtilsPlugin, EnemyPlugin, PlayerPlugin, BulletPlugin))
        .add_systems(PreStartup, (load_font,))
        .add_systems(Startup, (setup_grid, setup_camera))
        .add_systems(Update, (update_camera_scale, update_camera_pos).chain())
        .init_resource::<FontResource>()
        .add_plugins(InspectorPlugin)
        .run();
}

//
// CAMERA
//
fn setup_camera(mut commands: Commands) {
    let pos = Vec3::new(WORLD_SIZE.x as f32 / 2.0, WORLD_SIZE.y as f32 / 2.0, 0.0);
    commands.spawn((
        Name::new("Camera"),
        Camera2d,
        Msaa::Off, // VERY IMPORTANT for 2D
        Projection::Orthographic(OrthographicProjection::default_2d()),
        Transform::from_translation(pos),
    ));
}
fn update_camera_scale(
    windows: Query<&Window>,
    mut projections: Query<&mut Projection, With<Camera2d>>,
    resize_events: MessageReader<WindowResized>,
) {
    if resize_events.is_empty() {
        return;
    }
    let Ok(window) = windows.single() else { return };

    const WORLD_HEIGHT: f32 = WORLD_SIZE.y as f32;
    let target_scale = window.height() / (WORLD_HEIGHT * PIXELS_PER_UNIT);

    let integer_scale = target_scale.floor().max(1.0);

    for mut projection in &mut projections {
        if let Projection::Orthographic(ortho) = &mut *projection {
            ortho.scaling_mode = ScalingMode::WindowSize;
            let pixels_per_tile = PIXELS_PER_UNIT * integer_scale;
            ortho.scale = 1.0 / pixels_per_tile;
        }
    }
}

fn update_camera_pos(
    mut q_cam: Query<&mut Transform, (With<Camera2d>, Without<Player>)>,
    q_plr: Query<&Transform, With<Player>>,
) {
    let Ok(mut tr_cam) = q_cam.single_mut() else {
        return;
    };

    let Ok(tr_plr) = q_plr.single() else {
        return;
    };

    tr_cam.translation.x = tr_plr.translation.x;
    tr_cam.translation.y = tr_plr.translation.y;
}

//
// MAP
//
fn setup_grid(mut commands: Commands, font: Res<FontResource>) {
    const BG_CHAR: u8 = 0xb1; // Background character; `░`; we expect the whole grid be filled
    let bg_line = [BG_CHAR; WORLD_SIZE.x as usize];

    let lines = (0..WORLD_SIZE.y)
        .map(|y| {
            spawn_bytes_line(
                &mut commands,
                &bg_line,
                Vec3::Y * (y as f32) + Vec3::Z * Z_GROUND,
                &font,
                0.3,
            )
        })
        .collect::<Vec<_>>();

    let grid = (0..WORLD_SIZE.y)
        .map(|y| {
            (0..WORLD_SIZE.x)
                .map(|x| {
                    commands
                        .spawn((
                            Transform::from_xyz(x as f32, y as f32, Z_GROUND - 0.5),
                            Sprite {
                                color: generate_color(x, y),
                                ..default()
                            },
                        ))
                        .id()
                })
                .collect::<Vec<_>>()
        })
        .flatten()
        .collect::<Vec<_>>();

    commands
        .spawn((
            Visibility::default(),
            Transform::default(),
            Name::new("GameMap"),
        ))
        .add_children(&lines)
        .add_children(&grid);
}

fn generate_color(x: u32, y: u32) -> Color {
    // voronoise
    let p = Vec2::new(x as f32, y as f32);
    let x = p.dot(Vec2::new(127.1, 311.7));
    let y = p.dot(Vec2::new(269.5, 183.3));
    let z = p.dot(Vec2::new(419.2, 371.9));
    let rgb = (Vec3::new(x.sin(), y.sin(), z.sin()) * 43758.5453).fract();
    let rgb = rgb.abs() * 0.5;

    Color::srgb(rgb.x, rgb.y, rgb.z)
}

//
// FONT RENDERING
//

#[derive(Resource, Default, Clone)]
struct FontResource {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

impl FontResource {
    fn make_char_template(&self, pos: Vec3, ch: u8) -> (Transform, Sprite) {
        let mut sprite = Sprite::from_atlas_image(
            self.image.clone(),
            TextureAtlas {
                layout: self.layout.clone(),
                index: ch as usize,
            },
        );
        sprite.custom_size = Some(Vec2::ONE);

        (Transform::from_translation(pos), sprite)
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
/// `line`: List of bytes to render on a single line(y=0)
/// `pos`: Position of entity that contains all letters(n-th child is at (n,0,0))
/// `font`: Resource for the font, expected the system have used Res<FontResource>
///
/// Function will create an entity at (0, 0, 0),
/// Letters are aligned per center.
fn spawn_bytes_line(
    commands: &mut Commands,
    line: &[u8],
    pos: Vec3,
    font: &FontResource,
    alpha: f32,
) -> Entity {
    let letters = line.iter().enumerate().map(|(i, &ch)| {
        let (tr, mut sp) = font.make_char_template(Vec3::X * (i as f32), ch);
        sp.color = Color::srgba(1.0, 1.0, 1.0, alpha);
        (tr, sp)
    });

    let name = format!("TxtLine: {}", line.escape_ascii());

    commands
        .spawn((
            Name::new(name),
            Transform::from_translation(pos),
            Visibility::default(),
        ))
        .with_children(|parent| {
            for letter in letters {
                parent.spawn(letter);
            }
        })
        .id()
}
