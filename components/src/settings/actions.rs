use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum Action {
    MoveForward,
    MoveBackward,
    MoveLeft,
    MoveRight,
    Jump,
    Sprint,
    Fire,
    SwitchWeapon1,
    SwitchWeapon2,
    SwitchWeapon3,
}
