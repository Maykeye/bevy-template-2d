use bevy::prelude::*;
mod inspector_plugin;
use inspector_plugin::InspectorPlugin;

//#[path = "./tests/test_utils.rs"]
//mod test_utils;

fn main() {
    let mut app = App::new();
    app.add_plugins((DefaultPlugins, InspectorPlugin));
    app.run();
}
