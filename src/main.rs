use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

#[derive(Component, Default)]
struct Mass(f32);

#[derive(Component, Default)]
struct IntertiaTensor(Mat3);

#[derive(Component, Default)]
#[require(Transform, Mass)]
struct LinearMomentum(Vec3);

#[derive(Component, Default)]
#[require(Transform, IntertiaTensor, Mass)]
struct AngularMomentum(Vec3);

#[derive(Component, Default)]
#[require(LinearMomentum)]
struct ExternalForces(Vec3);

#[derive(Component, Default)]
#[require(AngularMomentum)]
struct ExternalTorques(Vec3);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (setup_scene, setup_window))
        .add_systems(
            Update,
            (
                handle_input,
                update_linear_momentums,
                update_angular_momentums,
            ),
        )
        .run();
}

fn setup_window(mut window: Single<&mut Window, With<PrimaryWindow>>) {
    window.cursor_options.visible = false;
    window.cursor_options.grab_mode = CursorGrabMode::Locked;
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
        Mass(10.),
        IntertiaTensor(5. * 3f32.recip() * Mat3::IDENTITY),
        LinearMomentum(Vec3::new(0., 0.5, 0.)),
        AngularMomentum(Vec3::new(0.5, 0., 0.)),
    ));

    commands.spawn((PointLight::default(), Transform::from_xyz(0.0, 8.0, 0.0)));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn handle_input(
    mut camera: Single<&mut Transform, With<Camera>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
) {
    let (yaw, pitch, roll) = camera.rotation.to_euler(EulerRot::YXZ);

    let delta_pitch = -mouse_motion.delta.y * 0.003;
    let delta_yaw = -mouse_motion.delta.x * 0.004;

    let new_pitch = (pitch + delta_pitch).clamp(-FRAC_PI_2, FRAC_PI_2);
    let new_yaw = yaw + delta_yaw;

    camera.rotation = Quat::from_euler(EulerRot::YXZ, new_yaw, new_pitch, roll);

    let movement_speed = Vec3::new(10., 7., 10.);

    let local_z = camera.local_z();
    let forward = -Vec3::new(local_z.x, 0., local_z.z);
    let right = Vec3::new(local_z.z, 0., -local_z.x);

    if keyboard_input.pressed(KeyCode::KeyW) {
        camera.translation.x += forward.x * movement_speed.x * time.delta_secs();
        camera.translation.z += forward.z * movement_speed.z * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        camera.translation.x -= forward.x * movement_speed.x * time.delta_secs();
        camera.translation.z -= forward.z * movement_speed.z * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        camera.translation.x += right.x * movement_speed.x * time.delta_secs();
        camera.translation.z += right.z * movement_speed.z * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        camera.translation.x -= right.x * movement_speed.x * time.delta_secs();
        camera.translation.z -= right.z * movement_speed.z * time.delta_secs();
    }

    if keyboard_input.pressed(KeyCode::Space) {
        camera.translation.y += movement_speed.y * time.delta_secs();
    }
    if keyboard_input.pressed(KeyCode::ShiftLeft) {
        camera.translation.y -= movement_speed.y * time.delta_secs();
    }
}

fn update_linear_momentums(
    mut query: Query<(
        &mut Transform,
        &mut LinearMomentum,
        &Mass,
        Option<&ExternalForces>,
    )>,
    time: Res<Time>,
) {
    for (mut transform, mut linear_momentum, mass, forces_option) in query.iter_mut() {
        let linear_velocity = linear_momentum.0 / mass.0;
        transform.translation += linear_velocity * time.delta_secs();

        let forces: Vec3 = match forces_option {
            Some(forces) => forces.0,
            None => Vec3::ZERO,
        };

        linear_momentum.0 += forces * time.delta_secs();
    }
}

fn update_angular_momentums(
    mut query: Query<(
        &mut Transform,
        &mut AngularMomentum,
        &IntertiaTensor,
        Option<&ExternalTorques>,
    )>,
    time: Res<Time>,
) {
    for (mut transform, mut angular_momentum, bodyspace_intertia_tensor, torques_option) in
        query.iter_mut()
    {
        let rotation = Mat3::from_quat(transform.rotation.normalize());
        let worldspace_intertia_tensor =
            rotation * bodyspace_intertia_tensor.0 * rotation.transpose();
        let angular_velocity = worldspace_intertia_tensor.inverse() * angular_momentum.0;

        let rotation_delta = Quat::from_rotation_z(angular_velocity.z * time.delta_secs())
            * Quat::from_rotation_y(angular_velocity.y * time.delta_secs())
            * Quat::from_rotation_x(angular_velocity.x * time.delta_secs());

        transform.rotation = rotation_delta * transform.rotation;

        let torques: Vec3 = match torques_option {
            Some(torques) => torques.0,
            None => Vec3::ZERO,
        };

        angular_momentum.0 += torques * time.delta_secs();
    }
}
