mod logic;
mod renderer;

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use logic::Descent;

impl Resource for Descent {}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Бесконечный спуск".into(),
                fit_canvas_to_parent: true,
                canvas: Some("#game".into()),
                resolution: (1280_f32, 760_f32).into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<Descent>()
        .add_plugins(renderer::install)
        .add_systems(Update, update.before(renderer::Draw))
        .run();
}

fn update(
    mut ride: ResMut<Descent>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time<Real>>,
    buttons: Query<(&renderer::Action, Ref<Interaction>)>,
) {
    use KeyCode::*;
    let axis = |a, b| keys.pressed(a) as i32 as f32 - keys.pressed(b) as i32 as f32;
    let arrows = Vec2::new(axis(ArrowLeft, ArrowRight), axis(ArrowUp, ArrowDown));
    let mut movement = Vec2::new(axis(KeyD, KeyA), axis(KeyW, KeyS));
    let mut ask = keys.just_pressed(KeyE);
    let mut turn = keys.just_pressed(KeyQ);
    let mut pressed = false;
    for (action, interaction) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        pressed = true;
        match action {
            renderer::Action::Go => movement.y = 1.,
            renderer::Action::Back => movement.y = -1.,
            renderer::Action::Turn => turn |= interaction.is_changed(),
            renderer::Action::Ask => ask |= interaction.is_changed(),
        }
    }
    let drag = if mouse.pressed(MouseButton::Left) && !pressed {
        motion.delta * 0.004
    } else {
        Vec2::ZERO
    };
    ride.advance(
        time.delta_secs_f64(),
        arrows * time.delta_secs().min(0.08) - drag,
    );
    if turn {
        ride.turn_around();
    }
    if keys.just_pressed(Space) || mouse.just_pressed(MouseButton::Right) {
        ride.center_view();
    }
    ride.walk(time.delta_secs_f64(), movement, ask);
}
