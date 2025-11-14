pub struct ConfigPlugin;
use super::input_map;
use bevy::prelude::*;

impl Plugin for ConfigPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, input_map::setup_input_map);
    }
}
