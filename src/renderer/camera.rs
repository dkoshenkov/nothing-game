use crate::logic::Game;
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*};
pub const SKY: Color = Color::srgb(0.79, 0.806, 0.875);

const NORMAL_FOV: f32 = 1.13;
pub(super) fn spawn(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Tonemapping::None,
        Projection::Perspective(PerspectiveProjection {
            fov: NORMAL_FOV,
            ..default()
        }),
        DistanceFog {
            color: SKY,
            falloff: FogFalloff::Linear {
                start: 3.,
                end: 64.,
            },
            ..default()
        },
        Transform::from_xyz(1.05, 1.71, 0.),
    ));
}
pub(super) fn update(
    game: Res<Game>,
    time: Res<Time<Real>>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    let player = game.player();
    let (mut transform, mut projection) = camera.into_inner();
    if let Projection::Perspective(perspective) = &mut *projection {
        perspective.fov = if game.active() && player.zoom {
            0.62
        } else {
            NORMAL_FOV
        };
    }
    if !game.active() {
        transform.translation = Vec3::new(0.88, 1.72, 0.);
        transform.rotation =
            Quat::from_rotation_y(0.055 + 0.018 * (time.elapsed_secs() * 0.22).sin())
                * Quat::from_rotation_x(0.062);

        return;
    }
    transform.translation = player.position;
    transform.translation.y = 1.69 + 0.015 * (game.elapsed() * 2.).sin();
    if player.walking {
        transform.translation.y += 0.033 * (player.distance * 9.).sin();
    }
    // Поворот вокруг мировой Y задаёт направление взгляда, наклон вокруг
    // локальной X позволяет посмотреть вверх или вниз без крена.
    let heading = Quat::from_rotation_y(player.yaw);
    let tilt = Quat::from_rotation_x(player.pitch);
    transform.rotation = heading * tilt;
}
