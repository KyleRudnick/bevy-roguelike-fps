use bevy::{diagnostic::FrameTimeDiagnosticsPlugin, prelude::*};
use components::ingame::game::GameState;

use super::config::config_plugin;
use super::ingame::ingame_plugin;
use super::menu::menu_plugin;

// use super::ingame::ingame;
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::linear_rgb(0.83, 0.96, 0.96)))
            .add_plugins(config_plugin::ConfigPlugin)
            .add_plugins(menu_plugin::MenuPlugin)
            .add_plugins(ingame_plugin::IngamePlugin)
            .add_plugins(FrameTimeDiagnosticsPlugin::default())
            .init_state::<GameState>();
    }
}
