mod logic;
mod platform;
mod renderer;
mod save;
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use logic::{Controls, Game, Motion};

impl Resource for Game {}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Выхино • Следующий поезд".into(),
                fit_canvas_to_parent: true,
                canvas: Some("#game".into()),
                resolution: (1280_f32, 760_f32).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(Game::new(save::load_time()))
        .add_plugins(renderer::install)
        .add_systems(Update, update.before(renderer::Draw))
        .run();
}

fn update(
    mut game: ResMut<Game>,
    key: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time<Real>>,
) {
    use KeyCode::*;
    let axis = |a, b| key.pressed(a) as i32 as f32 - key.pressed(b) as i32 as f32;
    let drag = if mouse.pressed(MouseButton::Left) {
        motion.delta * 0.004
    } else {
        Vec2::ZERO
    };

    let controls = Controls {
        start: key.just_pressed(Enter)
            || mouse.just_pressed(MouseButton::Left)
            || key.just_pressed(Space),
        back: key.just_pressed(Escape),
        reset: key.just_pressed(KeyR),
        awards: key.just_pressed(KeyH),
        phone: key.just_pressed(Tab) || key.just_pressed(KeyE),
        motion: Motion {
            zoom: mouse.pressed(MouseButton::Right) || key.pressed(KeyF),
            movement: Vec2::new(axis(KeyD, KeyA), axis(KeyS, KeyW)),
            look: Vec2::new(axis(ArrowLeft, ArrowRight), axis(ArrowUp, ArrowDown)),
            drag,
        },
    };
    let previous = game.seconds();
    game.tick(controls, time.delta_secs_f64());
    if previous != game.seconds() {
        save::save(game.seconds());
    }
}
