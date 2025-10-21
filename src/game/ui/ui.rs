use super::{crosshair, fps};
use bevy::prelude::*;
use bevy::time::common_conditions;
use std::time::Duration;
pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, crosshair::spawn_crosshair);
        app.add_systems(Startup, fps::setup_fps_counter)
            .add_systems(
                Update,
                fps::fps_text_update_system
                    .run_if(common_conditions::on_timer(Duration::from_millis(300))), //,fps::fps_counter_showhide),
            );
    }
}
