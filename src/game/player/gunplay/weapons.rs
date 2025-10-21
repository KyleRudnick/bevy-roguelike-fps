use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum WeaponType {
    AK47,
    Knife,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WeaponConfigRaw {
    pub damage: f32,
    pub fire_rate: f32,
    pub projectile_speed: f32,
    pub ammo_capacity: u32,
    pub weapon_model: String,
}

#[derive(Clone)]
pub struct WeaponConfig {
    pub damage: f32,
    pub fire_rate: f32,
    pub projectile_speed: f32,
    pub ammo_capacity: u32,
    pub weapon_model: Handle<Scene>,
}

#[derive(Resource)]
pub struct WeaponLibrary {
    configs: HashMap<WeaponType, WeaponConfig>,
}

impl WeaponLibrary {
    pub fn get(&self, kind: WeaponType) -> &WeaponConfig {
        self.configs
            .get(&kind)
            .expect("Weapon type missing in library")
    }
}

#[derive(Component)]
pub struct Weapon {
    pub kind: WeaponType,
    pub cooldown: f32,
    pub current_ammo: u32,
}

#[derive(Bundle)]
pub struct WeaponBundle {
    pub weapon: Weapon,
    pub transform: Transform,
    pub global_transform: GlobalTransform,
}

#[derive(Component)]
pub struct Projectile {
    pub speed: f32,
    pub damage: f32,
}

#[derive(Component)]
pub struct PlayerWeapon;
