use bevy::prelude::*;

#[derive(Resource)]
pub struct MainScene {
    pub handle: Handle<Gltf>,
    pub is_loaded: bool,
}
