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

pub struct RigidbodyPlugin;

impl Plugin for RigidbodyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (update_linear_momentums, update_angular_momentums));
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
