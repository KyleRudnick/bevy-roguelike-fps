use bevy::prelude::*;

use super::gunplay::ak47_plugin;
use super::player::*;
use components::ingame::game::GameState;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ak47_plugin::AK47Plugin)
            .add_systems(OnEnter(GameState::Game), init_player)
            .add_systems(Update, respawn);
    }
}
