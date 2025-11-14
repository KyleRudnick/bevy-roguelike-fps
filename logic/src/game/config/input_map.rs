use bevy::prelude::*;
use components::settings::input_map::InputMap;
use std::fs;

pub fn setup_input_map(mut commands: Commands) {
    let input_map = load_input_map_from_file("assets/config/input_bindings.ron");
    commands.insert_resource(input_map);
    info!("InputMap loaded");
}

fn load_input_map_from_file(path: &str) -> InputMap {
    let data = fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("Failed to read input map file: {}", path));

    ron::from_str::<InputMap>(&data)
        .unwrap_or_else(|e| panic!("Failed to parse input map RON file {}: {}", path, e))
}
