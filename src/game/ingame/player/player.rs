use super::gunplay::ak47::ak74::AK47Plugin;
use super::movement_controller::*;
use super::player_action::*;
use crate::game::game::GameState;
use avian3d::prelude::*;
use bevy::camera::Exposure;
use bevy::prelude::*;
use leafwing_input_manager::prelude::*;
use std::f32::consts::TAU;

pub struct PlayerPlugin;

const SPAWN_POINT: Vec3 = Vec3::new(0.0, 4.0, 0.0);

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(AK47Plugin)
            .add_plugins(InputManagerPlugin::<PlayerAction>::default())
            .add_systems(OnEnter(GameState::Game), init_player)
            .add_systems(Update, respawn);
    }
}

#[derive(Component)]
struct PlayerCamera;

#[derive(Component)]
pub struct HandRight;

#[derive(Component)]
pub struct HandLeft;

#[derive(Component)]
pub struct Player {
    pub velocity: Vec3,
    pub gravity: f32,
    pub speed: f32,
}
pub fn init_player(mut commands: Commands, _asset_server: Res<AssetServer>) {
    let height = 3.0;
    let logical_player = commands
        .spawn((
            Collider::cylinder(0.5, height),
            // A capsule can be used but is NOT recommended
            // If you use it, you have to make sure each segment point is
            // equidistant from the translation of the player transform
            // Collider::capsule(0.5, height),
            Friction {
                dynamic_coefficient: 0.0,
                static_coefficient: 0.0,
                combine_rule: CoefficientCombine::Min,
            },
            Restitution {
                coefficient: 0.0,
                combine_rule: CoefficientCombine::Min,
            },
            LinearVelocity::ZERO,
            RigidBody::Dynamic,
            //Sleeping,
            LockedAxes::ROTATION_LOCKED,
            Mass(1.0),
            GravityScale(0.0),
            Transform::from_translation(SPAWN_POINT),
            LogicalPlayer,
            FpsControllerInput {
                pitch: -TAU / 12.0,
                yaw: TAU * 5.0 / 8.0,
                ..default()
            },
            FpsController {
                air_acceleration: 80.0,
                ..default()
            },
        ))
        .insert(CameraConfig {
            height_offset: -0.5,
        })
        .id();

    let camera_pos = commands
        .spawn((
            Camera3d::default(),
            Projection::Perspective(PerspectiveProjection {
                fov: TAU / 5.0,
                ..default()
            }),
            Exposure::SUNLIGHT,
            RenderPlayer {
                logical_entity: logical_player,
            },
            PlayerCamera,
        ))
        .id();
    commands
        .spawn((
            Transform::from_xyz(0.5, 0.0, 0.0),
            Visibility::default(),
            HandRight,
        ))
        .insert(ChildOf(camera_pos));
    commands
        .spawn((
            Transform::from_xyz(0.5, 0.0, 0.0),
            Visibility::default(),
            HandLeft,
        ))
        .insert(ChildOf(camera_pos));
}

fn respawn(mut query: Query<(&mut Transform, &mut LinearVelocity)>) {
    for (mut transform, mut velocity) in &mut query {
        if transform.translation.y > -50.0 {
            continue;
        }

        velocity.0 = Vec3::ZERO;
        transform.translation = SPAWN_POINT;
    }
}
