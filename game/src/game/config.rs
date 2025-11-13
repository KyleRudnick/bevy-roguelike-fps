pub struct ConfigPlugin;
use bevy::prelude::*;
use systems::config::input_map;

impl Plugin for ConfigPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, input_map::setup_input_map);
    }
}
