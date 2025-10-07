use bevy::prelude::*;

#[derive(Component, Default)]
pub struct Mass(pub f32);

#[derive(Component, Default)]
pub struct IntertiaTensor(pub Mat3);

#[derive(Component, Default)]
#[require(Transform, Mass)]
pub struct LinearMomentum(pub Vec3);

#[derive(Component, Default)]
#[require(Transform, IntertiaTensor, Mass)]
pub struct AngularMomentum(pub Vec3);

#[derive(Component, Default)]
#[require(LinearMomentum)]
pub struct ExternalForces(pub Vec3);

#[derive(Component, Default)]
#[require(AngularMomentum)]
pub struct ExternalTorques(pub Vec3);

#[derive(Component, Default)]
#[require(Transform, Mass)]
pub struct ExternalPointForces(pub Vec<(Vec3, Vec3)>);

pub struct RigidbodyPlugin;

impl Plugin for RigidbodyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                update_linear_momentums,
                update_angular_momentums,
                apply_point_forces,
            ),
        );
    }
}

fn update_linear_momentums(
    mut query: Query<(
        &mut Transform,
        &mut LinearMomentum,
        &Mass,
        Option<&mut ExternalForces>,
    )>,
    time: Res<Time>,
) {
    for (mut transform, mut linear_momentum, mass, mut forces_option) in query.iter_mut() {
        let linear_velocity = linear_momentum.0 / mass.0;
        transform.translation += linear_velocity * time.delta_secs();

        if let Some(forces) = &mut forces_option {
            linear_momentum.0 += forces.0 * time.delta_secs();
            forces.0 = Vec3::ZERO;
        }
    }
}

fn update_angular_momentums(
    mut query: Query<(
        &mut Transform,
        &mut AngularMomentum,
        &IntertiaTensor,
        Option<&mut ExternalTorques>,
    )>,
    time: Res<Time>,
) {
    for (mut transform, mut angular_momentum, bodyspace_intertia_tensor, mut torques_option) in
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

        if let Some(torques) = &mut torques_option {
            angular_momentum.0 += torques.0 * time.delta_secs();
            torques.0 = Vec3::ZERO;
        }
    }
}

fn apply_point_forces(
    mut query: Query<(
        Option<&mut ExternalForces>,
        Option<&mut ExternalTorques>,
        &Transform,
        &mut ExternalPointForces,
    )>,
) {
    for (
        mut external_forces_option,
        mut external_torques_option,
        transform,
        mut external_point_forces,
    ) in query.iter_mut()
    {
        for (body_pos, force) in external_point_forces.0.iter() {
            if let Some(external_forces) = &mut external_forces_option {
                external_forces.0 += force;
            }

            if let Some(external_torques) = &mut external_torques_option {
                external_torques.0 += (body_pos - transform.translation).cross(*force);
            }
        }

        external_point_forces.0 = Vec::new();
    }
}
