use bevy::prelude::*;

#[derive(Component)]
pub struct Weapon {
    pub cooldown: f32,
    pub current_ammo: u32,
}
