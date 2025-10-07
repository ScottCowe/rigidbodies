use crate::rigidbody::{ExternalForces, ExternalPointForces, ExternalTorques};
use bevy::prelude::*;
use camera::CameraPlugin;
use rigidbody::{AngularMomentum, IntertiaTensor, LinearMomentum, Mass, RigidbodyPlugin};

pub mod camera;
pub mod rigidbody;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(RigidbodyPlugin)
        .add_plugins(CameraPlugin)
        .add_systems(Startup, setup_scene)
        // .add_systems(Update, gravity)
        .run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Transform::from_xyz(0., 0., 0.),
        Mass(100.),
        IntertiaTensor(5. * 3f32.recip() * Mat3::IDENTITY),
        LinearMomentum(Vec3::new(0., 0.5, 0.)),
        AngularMomentum(Vec3::new(0.5, 0., 0.)),
        ExternalForces(Vec3::ZERO),
        ExternalTorques(Vec3::ZERO),
        ExternalPointForces(Vec::new()),
    ));

    commands.spawn((PointLight::default(), Transform::from_xyz(0.0, 8.0, 0.0)));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn gravity(mut query: Query<(&Mass, &mut ExternalForces), With<LinearMomentum>>, time: Res<Time>) {
    for (mass, mut external_forces) in query.iter_mut() {
        external_forces.0 = Vec3::new(0., -9.8, 0.) * mass.0;
    }
}
