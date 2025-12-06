use bevy::prelude::*;
mod camera_plugin;
mod inspector_plugin;
use camera_plugin::CameraPlugin;
use inspector_plugin::InspectorPlugin;

//#[path = "./tests/test_utils.rs"]
//mod test_utils;

fn main() {
    let mut app = App::new();
    app.add_plugins((DefaultPlugins, CameraPlugin, InspectorPlugin));
    app.run();
}
