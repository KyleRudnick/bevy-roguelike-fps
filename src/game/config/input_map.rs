use super::actions::Action;
use crate::game::player::player_action::PlayerAction;
use bevy::prelude::*;
use serde::Deserialize;
use std::fs;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum InputSource {
    Key(KeyCode),
    Mouse(MouseButton),
}

#[derive(Resource, Deserialize)]
pub struct InputMap {
    pub bindings: std::collections::HashMap<Action, Vec<InputSource>>,
}
impl InputMap {
    pub fn pressed(
        &self,
        action: Action,
        keys: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
    ) -> bool {
        if let Some(inputs) = self.bindings.get(&action) {
            for input in inputs {
                match input {
                    InputSource::Key(code) if keys.pressed(*code) => return true,
                    InputSource::Mouse(button) if mouse.pressed(*button) => return true,
                    _ => {}
                }
            }
        }
        false
    }

    pub fn just_pressed(
        &self,
        action: Action,
        keys: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
    ) -> bool {
        if let Some(inputs) = self.bindings.get(&action) {
            for input in inputs {
                match input {
                    InputSource::Key(code) if keys.just_pressed(*code) => return true,
                    InputSource::Mouse(button) if mouse.just_pressed(*button) => return true,
                    _ => {}
                }
            }
        }
        false
    }
}

pub fn setup_input_map(mut commands: Commands) {
    let input_map = load_input_map_from_file("assets/config/input_bindings.ron");
    commands.insert_resource(input_map);
    info!("InputMap loaded");
}

pub fn load_input_map_from_file(path: &str) -> InputMap {
    let data = fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("Failed to read input map file: {}", path));

    ron::from_str::<InputMap>(&data)
        .unwrap_or_else(|e| panic!("Failed to parse input map RON file {}: {}", path, e))
}
