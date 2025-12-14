#![cfg(test)]
#![allow(dead_code)]
#![allow(unused_imports)]
use bevy::{
    app::PluginGroupBuilder,
    audio::AudioPlugin,
    log::{Level, LogPlugin},
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    time::TimeUpdateStrategy,
    winit::{WakeUp, WinitPlugin},
};
use std::time::Duration;

use crate::{CommonUtilsPlugin, DespawnIn};

fn make_default_plugins_for_headless_test() -> PluginGroupBuilder {
    const DISABLE_NOISE_LOGS: bool = true;
    // #[tests] are run in separate threads which winit doesn't like
    let mut winit = WinitPlugin::<WakeUp>::default();
    winit.run_on_any_thread = true;
    // MinimalPlugins are too small
    let plugs = DefaultPlugins
        .set(RenderPlugin {
            render_creation: WgpuSettings {
                backends: None,
                ..default()
            }
            .into(),
            ..default()
        })
        .set(winit)
        .disable::<AudioPlugin>();

    if DISABLE_NOISE_LOGS {
        plugs.set(LogPlugin {
            filter: "info,wgpu=error,bevy_render=off,bevy_gizmos=off".into(),
            level: Level::INFO,
            ..default()
        })
    } else {
        plugs
    }
}

fn make_app(frame_delay: f32) -> App {
    let mut app = App::new();
    app.add_plugins((make_default_plugins_for_headless_test(), CommonUtilsPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            frame_delay,
        )));
    app
}

#[test]
fn test_should_always_suceed() {
    // This test should never fail,
    // it simply ensures that bevy is setup correctly
    let _unused_app = make_app(33.);
    assert_eq!(1, 1);
}

#[test]
fn test_despawn_in() {
    // entity with DespawnIn must be alive while timer is ticking
    // and disappear when time has passed
    let mut app = make_app(0.07);
    app.update(); // skip startup frame
    let ent = app.world_mut().spawn(DespawnIn::from_secs_f32(0.52)).id();

    // Makes a time step and returns true if entity WAS alive BEFORE time step
    let mut advance = || {
        let alive = app.world().get_entity(ent).is_ok();
        app.update();
        alive
    };

    assert!(advance(), "expect: active at 0.00");
    assert!(advance(), "expect: active at 0.07");
    assert!(advance(), "expect: active at 0.14");
    assert!(advance(), "expect: active at 0.21");
    assert!(advance(), "expect: active at 0.28");
    assert!(advance(), "expect: active at 0.35");
    assert!(advance(), "expect: active at 0.42");
    assert!(advance(), "expect: active at 0.49");
    assert!(!advance(), "expect: despawned at 0.56");
}
