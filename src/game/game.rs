use bevy::{diagnostic::FrameTimeDiagnosticsPlugin, prelude::*};

use super::config::config;
use super::menu::menu;

use super::ingame::ingame;
pub struct GamePlugin;

// Enum that will be used as a global state for the game
#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum GameState {
    #[default]
    Menu,
    Game,
}

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::linear_rgb(0.83, 0.96, 0.96)))
            // Add plugins
            // .add_plugins(PhysicsDebugPlugin::default())
            // Add systems
            .add_plugins(config::ConfigPlugin)
            .add_plugins(menu::MenuPlugin)
            .add_plugins(ingame::IngamePlugin)
            .add_plugins(FrameTimeDiagnosticsPlugin::default())
            .init_state::<GameState>();
    }
}

// fn display_text(
//     mut controller_query: Query<(&Transform, &LinearVelocity), With<LogicalPlayer>>,
//     mut text_query: Query<&mut Text>,
// ) {
//     for (transform, velocity) in &mut controller_query {
//         for mut text in &mut text_query {
//             text.0 = format!(
//                 "vel: {:.2}, {:.2}, {:.2}\npos: {:.2}, {:.2}, {:.2}\nspd: {:.2}",
//                 velocity.0.x,
//                 velocity.0.y,
//                 velocity.0.z,
//                 transform.translation.x,
//                 transform.translation.y,
//                 transform.translation.z,
//                 velocity.0.xz().length()
//             );
//         }
//     }
// }
