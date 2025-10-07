use crate::rigidbody::ExternalPointForces;
use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, PrimaryWindow},
};
use std::f32::consts::FRAC_PI_2;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_window)
            .add_systems(Update, handle_input);
    }
}

fn setup_window(mut window: Single<&mut Window, With<PrimaryWindow>>) {
    window.cursor_options.visible = false;
    window.cursor_options.grab_mode = CursorGrabMode::Locked;
}

fn handle_input(
    mut camera: Single<&mut Transform, With<Camera>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    mut ray_cast: MeshRayCast,
    mut commands: Commands,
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

    if mouse_buttons.pressed(MouseButton::Left) {
        let dir = -Vec3::new(local_z.x, local_z.y, local_z.z).normalize();
        let ray_dir = Dir3::new_unchecked(dir);
        let ray = Ray3d::new(camera.translation, ray_dir);

        let settings = MeshRayCastSettings::default().always_early_exit();

        let hits = ray_cast.cast_ray(ray, &settings);

        let force = 2. * dir.clone();

        if let Some((entity, ray_mesh_hit)) = hits.first() {
            let body_pos = ray_mesh_hit.point.clone();

            commands
                .entity(*entity)
                .entry::<ExternalPointForces>()
                .and_modify(move |mut point_forces| {
                    point_forces.0.push((body_pos, force));
                });
        }
    }
    if mouse_buttons.pressed(MouseButton::Right) {}
}
