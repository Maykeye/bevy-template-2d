#![cfg(test)]
#![allow(dead_code)]
#![allow(unused_imports)]
use bevy::{
    app::PluginGroupBuilder,
    audio::AudioPlugin,
    log::{Level, LogPlugin},
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    winit::{WakeUp, WinitPlugin},
};

pub fn make_default_plugins_for_headless_test() -> PluginGroupBuilder {
    make_default_plugins_for_headless_test_impl(false)
}
pub fn make_default_plugins_for_headless_test_noisy() -> PluginGroupBuilder {
    make_default_plugins_for_headless_test_impl(true)
}
fn make_default_plugins_for_headless_test_impl(enable_noise: bool) -> PluginGroupBuilder {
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

    if enable_noise {
        plugs
    } else {
        plugs.set(LogPlugin {
            filter: "info,wgpu=error,bevy_render=off,bevy_gizmos=off".into(),
            level: Level::INFO,
            ..default()
        })
    }
}

pub fn get_pos(app: &App, ent: Entity) -> Vec3 {
    app.world().get::<Transform>(ent).unwrap().translation
}
