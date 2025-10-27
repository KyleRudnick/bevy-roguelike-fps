use super::weapons::*;
use bevy::prelude::*;
pub fn weapon_fire_system(
    time: Res<Time>,
    input: Res<ButtonInput<MouseButton>>,
    library: Res<WeaponLibrary>,
    mut commands: Commands,
    mut query: Query<&mut Weapon, With<PlayerWeapon>>,
) {
    for mut weapon in &mut query {
        let config = library.get(weapon.kind);
        weapon.cooldown -= time.delta_secs();

        if input.pressed(MouseButton::Left) && weapon.cooldown <= 0.0 && weapon.current_ammo > 0 {
            // Spawn projectile using data from config
            commands.spawn((
                // SceneBundle {
                //     scene: config.projectile_scene.clone(),
                //     transform: Transform::from_xyz(0.0, 0.0, 0.0),
                //     ..default()
                // },
                Projectile {
                    speed: config.projectile_speed,
                    damage: config.damage,
                },
            ));

            info!(
                "🔫 Fired {:?}! Ammo left: {}",
                weapon.kind,
                weapon.current_ammo - 1
            );

            weapon.current_ammo -= 1;
            weapon.cooldown = config.fire_rate;
        }
    }
}
