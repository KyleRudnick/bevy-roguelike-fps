use bevy::{diagnostic::FrameTimeDiagnosticsPlugin, prelude::*};
use components::ingame::game::GameState;

// use super::config::config;
use super::menu;

// use super::ingame::ingame;
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::linear_rgb(0.83, 0.96, 0.96)))
            // Add plugins
            // .add_plugins(PhysicsDebugPlugin::default())
            // Add systems
            // .add_plugins(config::ConfigPlugin)
            .add_plugins(menu::MenuPlugin)
            // .add_plugins(ingame::IngamePlugin)
            // .add_plugins(FrameTimeDiagnosticsPlugin::default())
            .init_state::<GameState>();
    }
}
