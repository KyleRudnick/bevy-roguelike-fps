use bevy::prelude::*;
use systems::ingame::gameplay::gunplay::weapons::ak47::*;

pub struct AK47Plugin;
#[derive(Component)]
pub struct Ak47;

impl Plugin for AK47Plugin {
    fn build(&self, app: &mut App) {
        app // Re-add later with initial weapon .add_systems(Startup, init_ak.after(init_player))
            .add_systems(Update, init_ak);
    }
}
