use super::actions::Action;
use bevy::prelude::*;
use serde::Deserialize;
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
