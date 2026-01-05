#![cfg(test)]
#![allow(dead_code)]
#![allow(unused_imports)]
use crate::{
    ActiveGameObject, CommonUtilsPlugin, DespawnIn, EnemyMovementDelay, EnemyPlugin, FontResource,
    Player,
    test_helper::{get_pos, make_default_plugins_for_headless_test, ready_app},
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
    ready_app(&mut app);
    app
}

fn make_enemy(app: &mut App, pos: Vec3, move_timer_secs: f32) -> Entity {
    app.world_mut()
        .spawn((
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

#[test]
fn test_enemy_collide_vert() {
    // Test that collision occurs
    //
    //     ...A
    //     @..B
    //
    // Here A moves diaganoaly
    // Here B moves horizontally
    // Which means they'll collide on next step

    let mut app = make_app(0.125);
    app.update(); // skip startup frame
    let (px, py, pz) = (10., 10., 1.);
    let _player = app
        .world_mut()
        .spawn((Player, Transform::from_xyz(px, py, pz)))
        .id();

    let enemy_a = make_enemy(&mut app, Vec3::new(px + 3.0, py + 1.0, pz), 0.25);
    let enemy_b = make_enemy(&mut app, Vec3::new(px + 3.0, py, pz), 0.25);

    // Wait for movement
    app.update();
    app.update();

    // collision check happens on pre update after movement, so at this same frame it should occur
    let expect_pos = Vec3::new(px + 2., py, pz);

    assert_eq!(get_pos(&app, enemy_a), expect_pos);
    assert_eq!(get_pos(&app, enemy_b), expect_pos);

    let ago_a = app.world().get::<ActiveGameObject>(enemy_a).unwrap();
    let ago_b = app.world().get::<ActiveGameObject>(enemy_b).unwrap();

    assert!(matches!(*ago_a, ActiveGameObject::Garbage));
    assert!(matches!(*ago_b, ActiveGameObject::Garbage));
}
