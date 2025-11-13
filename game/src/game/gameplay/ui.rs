use bevy::prelude::*;
use bevy::time::common_conditions;
use components::ingame::game::GameState;
use std::time::Duration;
use systems::ingame::ui::{crosshair, fps};
pub struct UIPlugin;

/// UiPlugin which initializes all plugin systems
impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::Game),
            (crosshair::spawn_crosshair, fps::setup_fps_counter),
        )
        .add_systems(
            Update,
            fps::fps_text_update_system
                .run_if(common_conditions::on_timer(Duration::from_millis(300)))
                .run_if(in_state(GameState::Game)), //,fps::fps_counter_showhide),
        );
    }
}
