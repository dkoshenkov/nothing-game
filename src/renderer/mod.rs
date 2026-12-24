mod geometry;
mod hud;
pub use hud::Action;
mod person;
mod tunnel;

use crate::logic::{Descent, SLOPE, section_length};
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*};

const HAZE: Color = Color::srgb(0.095, 0.154, 0.183);

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Draw;

pub fn install(app: &mut App) {
    app.insert_resource(ClearColor(HAZE))
        .add_systems(Startup, (setup, hud::spawn))
        .add_systems(
            Update,
            (animate, camera, person::ride, hud::update, hud::feedback).in_set(Draw),
        );
}

#[derive(Component, Clone, Copy)]
enum Section {
    Tunnel,
    Down,
    Up,
}

#[derive(Component)]
struct Origin(f32);

fn setup(
    ride: Res<Descent>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    // Повторяем одни и те же три сетки. Дальний стык скрыт за туманом.
    for (layer, mesh) in [
        (Section::Tunnel, tunnel::shell()),
        (Section::Down, tunnel::stairs(false)),
        (Section::Up, tunnel::stairs(true)),
    ] {
        let mesh = meshes.add(mesh);
        for n in -11..=11 {
            let origin = n as f32 * section_length() as f32;
            commands.spawn((
                layer,
                Origin(origin),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(tunnel::uphill(origin)),
            ));
        }
    }
    person::spawn(&mut commands, &mut meshes, material, &ride);
    commands.spawn((
        Camera3d::default(),
        Tonemapping::None,
        Projection::Perspective(PerspectiveProjection {
            fov: 1.28,
            near: 0.035,
            far: 65.,
            ..default()
        }),
        DistanceFog {
            color: HAZE,
            falloff: FogFalloff::Linear {
                start: 2.4,
                end: 49.,
            },
            ..default()
        },
        Transform::from_xyz(0., 1.62, 0.),
    ));
}

fn animate(ride: Res<Descent>, mut sections: Query<(&Section, &Origin, &mut Transform)>) {
    for (layer, origin, mut transform) in &mut sections {
        let offset = match layer {
            Section::Down => ride.step_offset(),
            Section::Tunnel => ride.tunnel_offset(),
            Section::Up => ride.returning_offset(),
        };
        transform.translation = tunnel::uphill(origin.0 + offset);
    }
}

fn camera(ride: Res<Descent>, mut camera: Single<&mut Transform, With<Camera3d>>) {
    let yaw = Quat::from_rotation_y(ride.look.x);
    // При взгляде назад следим за подъёмом тоннеля, по бокам смотрим горизонтально.
    let slope = SLOPE as f32 * ride.look.x.cos();
    let pitch = Quat::from_rotation_x((ride.look.y - slope - 0.085).clamp(-1.5, 1.5));
    camera.translation.x = ride.walk.x;
    camera.translation.y = 1.62
        + 0.022
            * (ride.step_offset() * std::f32::consts::TAU * 12. / section_length() as f32).sin();
    camera.rotation = yaw * pitch;
}
