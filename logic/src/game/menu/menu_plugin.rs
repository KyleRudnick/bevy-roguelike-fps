use super::main_menu::*;
use bevy::prelude::*;
use components::ingame::game::GameState;
use components::menu::menu::MenuState;
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<MenuState>()
            .add_systems(OnEnter(GameState::Menu), menu_setup)
            .add_systems(OnEnter(MenuState::Main), main_menu_setup)
            .add_systems(OnEnter(MenuState::Settings), settings_menu_setup)
            .add_systems(OnExit(GameState::Menu), exit_menu)
            .add_systems(OnEnter(GameState::Menu), init_menu_camera)
            .add_systems(
                Update,
                (menu_action, button_system).run_if(in_state(GameState::Menu)),
            );
    }
}
