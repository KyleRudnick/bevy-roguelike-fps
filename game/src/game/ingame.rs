use avian3d::prelude::*;
use bevy::prelude::*;

use super::gameplay::movement::movement;
use super::gameplay::player;
use super::gameplay::ui;
use components::ingame::game::GameState;
use systems::ingame::start::*;

pub struct IngamePlugin;
impl Plugin for IngamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AmbientLight {
            color: Color::WHITE,
            brightness: 10000.0,
            affects_lightmapped_meshes: true,
        })
        .add_plugins(PhysicsPlugins::default())
        .add_plugins(player::PlayerPlugin)
        .add_plugins(movement::FpsControllerPlugin)
        .add_systems(OnEnter(GameState::Game), start_game)
        .add_systems(
            Update,
            (
                manage_cursor,
                scene_colliders.run_if(in_state(GameState::Game)), //display_text, respawn),
            ),
        )
        .add_plugins(ui::UIPlugin);
    }
}
