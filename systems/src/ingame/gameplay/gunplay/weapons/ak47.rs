use bevy::prelude::*;
use components::ingame::gameplay::entity::HandRight;
use components::settings::input_map::InputMap;

use components::ingame::gameplay::combat::weapons::ak74::*;
use components::settings::actions::Action;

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
