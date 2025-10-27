use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

#[derive(Actionlike, PartialEq, Eq, Clone, Copy, Hash, Debug, Reflect)]
pub(super) enum PlayerAction {
    // Movement
    MoveUp,
    Move1Down,
    MoveLeft,
    MoveRight,
    Jump,

    // Gunplay
    Shoot,

    // Switch Guns
    Switch1,
    Switch2,
    Switch3,
    Switch4,
    Switch5,
    Switch6,
    Switch7,
    Switch8,
    Switch9,
    Ability1,
    Ability2,
    Ability3,
    Ability4,
    Ultimate,
}

impl PlayerAction {
    const SWITCHWEAPON: [Self; 9] = [
        PlayerAction::Switch1,
        PlayerAction::Switch2,
        PlayerAction::Switch3,
        PlayerAction::Switch4,
        PlayerAction::Switch5,
        PlayerAction::Switch6,
        PlayerAction::Switch7,
        PlayerAction::Switch8,
        PlayerAction::Switch9,
    ];
}
