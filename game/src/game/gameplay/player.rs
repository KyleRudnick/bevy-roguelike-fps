use bevy::prelude::*;

use super::gunplay::ak47;
use components::ingame::game::GameState;
use leafwing_input_manager::prelude::*;
use systems::ingame::gameplay::player::*;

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
pub struct PlayerPlugin;

const SPAWN_POINT: Vec3 = Vec3::new(0.0, 4.0, 0.0);

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ak47::AK47Plugin)
            .add_plugins(InputManagerPlugin::<PlayerAction>::default())
            .add_systems(OnEnter(GameState::Game), init_player)
            .add_systems(Update, respawn);
    }
}
