#![cfg(test)]
#![allow(dead_code)]
#![allow(unused_imports)]
use crate::{
    ActiveGameObject, CommonUtilsPlugin, DespawnIn, Enemy, EnemyMovementDelay, EnemyPlugin,
    FontResource, Player,
    test_helper::{get_pos, make_default_plugins_for_headless_test},
};
use bevy::{
    app::PluginGroupBuilder,
    audio::AudioPlugin,
    log::{Level, LogPlugin},
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::{WakeUp, WinitPlugin},
};
use rstest::*;
use std::time::Duration;

fn make_app(frame_delay: f32) -> App {
    assert!(frame_delay < 0.25, "bevy limits vtime");
    let mut app = App::new();
    app.add_plugins((
        make_default_plugins_for_headless_test(),
        EnemyPlugin,
        CommonUtilsPlugin,
    ))
    .init_resource::<FontResource>()
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
        frame_delay,
    )));
    app
}

fn make_enemy(app: &mut App, pos: Vec3, move_timer_secs: f32) -> Entity {
    app.world_mut()
        .spawn((
            Enemy,
            ActiveGameObject::Enemy,
            Transform::from_translation(pos),
            EnemyMovementDelay(Timer::from_seconds(move_timer_secs, TimerMode::Repeating)),
            Sprite {
                custom_size: Some(Vec2::ONE),
                ..Default::default()
            },
        ))
        .id()
}
#[rstest]
#[case::north(0.0, 1.0)]
#[case::south(0.0, -1.0)]
#[case::west(-1.0, 0.0)]
#[case::east(1.0, 0.0)]
#[case::north_west(-1.0, 1.0)]
#[case::north_east(1.0, 1.0)]
#[case::south_west(-1.0, -1.0)]
#[case::south_east(1.0, -1.0)]
fn test_enemy_moves_towards_player(#[case] dx: f32, #[case] dy: f32) {
    // each step enemies move towards player.
    let mut app = make_app(0.125);
    app.update(); // skip startup frame
    let (px, py, pz) = (15., 13., 1.);
    let _player = app
        .world_mut()
        .spawn((Player, Transform::from_xyz(px, py, pz)))
        .id();

    const STEPS: i32 = 10;

    let pos_at = |step| Vec3::new(px + dx * (step as f32), py + dy * (step as f32), pz);

    let enm = make_enemy(&mut app, pos_at(STEPS), 0.25);
    for step in (0..=STEPS).rev() {
        // Get position at beginning of the frame
        assert_eq!(
            get_pos(&app, enm).as_ivec3(),
            pos_at(step).as_ivec3(),
            "pure distance:  {step} (done: {})",
            STEPS - step
        );
        app.update();

        // Advance frame. FPS is high, at this point position should be the same
        assert_eq!(
            get_pos(&app, enm).as_ivec3(),
            pos_at(step).as_ivec3(),
            "pure distance (no movement due to fps):  {step} (done: {})",
            STEPS - step
        );
        app.update();
    }
}
