mod camera;
mod geometry;
mod hud;
mod person;
mod station;

use crate::logic::{Game, rnd, wave};
use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Draw;

pub fn install(app: &mut App) {
    app.insert_resource(ClearColor(camera::SKY))
        .add_systems(Startup, (setup, camera::spawn, hud::spawn))
        .add_systems(Update, (camera::update, crowd, hud::update).in_set(Draw));
}

#[derive(Component)]
struct PassengerIndex(usize);
fn setup(
    game: Res<Game>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(station::station())),
        MeshMaterial3d(material.clone()),
    ));
    let models: Vec<_> = (0..48)
        .map(|i| meshes.add(person::person(i, i >= 32)))
        .collect();

    for (index, passenger) in game.passengers().iter().enumerate() {
        let id = passenger.id;
        let model = if passenger.pos.x < 0. || passenger.pos.z.abs() > 19. {
            32 + id % 16
        } else {
            (rnd(id + 25) * 32.) as usize
        };
        commands.spawn((
            Mesh3d(models[model].clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(passenger.pos)
                .with_rotation(Quat::from_rotation_y(passenger.angle))
                .with_scale(Vec3::new(0.94, 0.87 + rnd(id + 41) * 0.19, 0.94)),
            PassengerIndex(index),
            if !passenger.present(game.elapsed()) {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        ));
    }
}

fn crowd(
    game: Res<Game>,
    time: Res<Time<Real>>,
    mut crowd_query: Query<(&PassengerIndex, &mut Transform, &mut Visibility)>,
) {
    let seconds = game.elapsed();
    let clock = time.elapsed_secs();

    for (id, mut transform, mut visibility) in &mut crowd_query {
        let passenger = &game.passengers()[id.0];
        if !passenger.present(seconds) {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            continue;
        }
        if *visibility == Visibility::Hidden {
            *visibility = Visibility::Inherited
        }
        if passenger.pos.x < 0. || passenger.pos.z.abs() > 20. {
            continue;
        }
        let phase = passenger.id as f32 * 7.31;
        let surge = wave(seconds - passenger.pos.z * 0.067);

        transform.translation = passenger.position(seconds);
        transform.translation.x += 0.029 * (clock * 1.8 + phase).sin() - 0.15 * surge;
        transform.translation.z = passenger.pos.z + 0.035 * (clock + phase).sin();
        transform.rotation = Quat::from_rotation_y(
            passenger.angle * (1. - surge) + 0.12 * (clock * 0.68 + phase).sin(),
        );
    }
}
