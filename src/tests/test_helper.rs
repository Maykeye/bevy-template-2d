#![cfg(test)]
#![allow(dead_code)]
#![allow(unused_imports)]
use bevy::{
    app::{PluginGroupBuilder, PluginsState},
    audio::AudioPlugin,
    log::{Level, LogPlugin},
    prelude::*,
    render::{RenderPlugin, settings::WgpuSettings},
    winit::{WakeUp, WinitPlugin},
};

#[derive(Resource)]
struct AppFullyInitialized(bool);

/// Plugin that check test app was fully  constructed.
/// See `ready_app` below for explanation
struct AppFinishCheckerForUpdateLoop;

impl Plugin for AppFinishCheckerForUpdateLoop {
    fn build(&self, app: &mut App) {
        app.insert_resource(AppFullyInitialized(false));
        app.add_systems(PreStartup, check_app_was_fully_initialized);
    }
}
fn check_app_was_fully_initialized(r: Res<AppFullyInitialized>) {
    assert!(
        r.0,
        "*** TEST SETUP INCOMPLETE ERROR: Bevy custom initialization requires special instructions before run. Call ready_app()"
    );
}

/// Ready the app for calling app.update() over and over:
/// in bevy for starting the main loop, app building must be finished for some systems
/// by calling app.finish() and app.cleanup(),
/// see [custom runner example](https://github.com/bevyengine/bevy/blob/main/examples/app/custom_loop.rs)
/// See implementation of ScheduleRunnerPlugin that hsa the actual runner which checks for
/// PluginsState::Adding.
///
/// This is not required for simple tests, but absolutely necessary for loading with AssetServer
/// See https://github.com/bevyengine/bevy/discussions/22246:
/// Without finishing/cleaning both `asset_serer.load_state(&handle)` and
/// `images/*Res<Assets<Image>>*/.get(&handle).is_some();` will report
/// that image is not loaded.
///
pub fn ready_app(app: &mut App) {
    let do_initialization = true; // TODO: one day move to arg here or into make_def_plugins
    if do_initialization {
        if app.plugins_state() != PluginsState::Cleaned {
            while app.plugins_state() == PluginsState::Adding {
                bevy::tasks::tick_global_task_pools_on_main_thread();
            }
            app.finish();
            app.cleanup();
        }
    }
    res_mut::<AppFullyInitialized>(app).0 = true;
}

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

    let plugs = plugs.add(AppFinishCheckerForUpdateLoop);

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

/// Get the (unwrapped) resource, assuming it was inited already
pub fn res_mut<R: Resource>(app: &mut App) -> Mut<'_, R> {
    app.world_mut().get_resource_mut::<R>().unwrap()
}
