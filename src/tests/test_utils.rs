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

fn make_app(fps: f32) -> App {
    let mut app = App::new();
    app.add_plugins((make_default_plugins_for_headless_test(), CommonUtilsPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            fps,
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
fn test_despawn() {
    let mut app = make_app(15.0);

    fn spawn_dier(mut cmds: Commands) {
        cmds.spawn(DespawnIn(Timer::from_seconds(1.0, TimerMode::Once)));
    }

    app.add_systems(Startup, spawn_dier);

    unimplemented!()
}
