use avian3d::prelude::*;
use bevy::prelude::*;

use super::gameplay::movement::movement_plugin;
use super::gameplay::player_plugin;
use super::start::*;
use super::ui::ui_plugin;
use components::ingame::game::GameState;

pub struct IngamePlugin;
impl Plugin for IngamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AmbientLight {
            color: Color::WHITE,
            brightness: 10000.0,
            affects_lightmapped_meshes: true,
        })
        .add_plugins(PhysicsPlugins::default())
        .add_plugins(player_plugin::PlayerPlugin)
        .add_plugins(movement_plugin::FpsControllerPlugin)
        .add_systems(OnEnter(GameState::Game), start_game)
        .add_systems(
            Update,
            (
                manage_cursor,
                scene_colliders.run_if(in_state(GameState::Game)), //display_text, respawn),
            ),
        )
        .add_plugins(ui_plugin::UIPlugin);
    }
}
