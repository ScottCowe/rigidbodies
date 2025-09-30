use std::f32::consts::TAU;

use bevy::{ecs::query, prelude::*};

#[derive(Component)]
#[require(Transform)]
struct RigidBody {
    position: Vec3,
    orientation: Quat,
    linear_momentum: Vec3,
    angular_momentum: Vec3,
    mass: f32,
    bodyspace_intertia_tensor: Mat3,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup_scene)
        .add_systems(Update, (handle_input, update_rigidbodies))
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
        RigidBody {
            position: Vec3::ZERO,
            orientation: Quat::IDENTITY,
            linear_momentum: Vec3::new(0., 0.5, 0.),
            angular_momentum: Vec3::new(0.5, 0., 0.),
            mass: 10.,
            bodyspace_intertia_tensor: (10. / 6.) * Mat3::IDENTITY, // mass * length^2 / 6 * I
        },
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn handle_input(
    mut camera: Single<&mut Transform, With<Camera>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    if keyboard_input.pressed(KeyCode::KeyW) {
        camera.translation.z -= 1. * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        camera.translation.z += 1. * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        camera.translation.x -= 1. * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        camera.translation.x += 1. * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::Space) {
        camera.translation.y += 1. * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::ShiftLeft) {
        camera.translation.y -= 1. * time.delta_secs();
    }
}

fn update_rigidbodies(mut bodies: Query<(&mut Transform, &mut RigidBody)>, time: Res<Time>) {
    for mut body in bodies.iter_mut() {
        let linear_velocity = body.1.linear_momentum / body.1.mass;

        let rotation = Mat3::from_quat(body.1.orientation.normalize());

        let worldspace_intertia_tensor =
            rotation * body.1.bodyspace_intertia_tensor * rotation.transpose();
        let angular_velocity = worldspace_intertia_tensor.inverse() * body.1.angular_momentum;

        let force = Vec3::ZERO;
        let torque = Vec3::ZERO;

        body.1.position += linear_velocity * time.delta_secs();

        let qdotx = Quat::from_rotation_x(angular_velocity.x * time.delta_secs());
        let qdoty = Quat::from_rotation_y(angular_velocity.y * time.delta_secs());
        let qdotz = Quat::from_rotation_z(angular_velocity.z * time.delta_secs());
        let qdot = qdotz * qdoty * qdotx;

        body.1.orientation = qdot * body.1.orientation;

        body.1.linear_momentum += force * time.delta_secs();
        body.1.angular_momentum += torque * time.delta_secs();

        body.0.translation = body.1.position;
        body.0.rotation = body.1.orientation;
    }
}
