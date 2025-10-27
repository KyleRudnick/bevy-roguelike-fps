use super::tracer;
use crate::game::config::{actions::Action, input_map::*};

use crate::game::ingame::player::player::HandRight;
use bevy::prelude::*;

pub struct AK47Plugin;
#[derive(Component)]
pub struct Ak47;

impl Plugin for AK47Plugin {
    fn build(&self, app: &mut App) {
        app // Re-add later with initial weapon .add_systems(Startup, init_ak.after(init_player))
            .add_systems(Update, (init_ak, tracer::update_tracers));
    }
}
pub fn init_ak(
    mut commands: Commands,
    kb_input: Res<ButtonInput<KeyCode>>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    input_map: Res<InputMap>,
    asset_server: Res<AssetServer>,
    righthand_query: Query<Entity, With<HandRight>>,
    ak47_query: Query<&mut Visibility, With<Ak47>>,
) {
    if input_map.just_pressed(Action::SwitchWeapon2, &kb_input, &mouse_input) {
        if let Ok(ak47) = ak47_query.single() {}
        if let Ok(righthand) = righthand_query.single() {
            let gun_model_scene = asset_server.load("models/ak47.glb#Scene0");
            let gun_entity = commands
                .spawn((SceneRoot(gun_model_scene), Transform::IDENTITY))
                .insert(ChildOf(righthand))
                .id();
            commands
                .spawn((
                    Transform::from_xyz(0.0, 0.0, 0.0),
                    Visibility::default(),
                    Ak47,
                    //TracerSpawnSpot,
                ))
                .insert(ChildOf(gun_entity));
        } else {
            panic!("No righthand exists!");
        }
    }
}
