use super::*;
use glam::{Vec2, Vec3};

fn playing(seconds: f64) -> Game {
    let mut g = Game::new(seconds);
    g.tick(
        Controls {
            start: true,
            ..Default::default()
        },
        0.,
    );
    g
}

#[test]
fn menu_pauses_and_reset_clears_achievements() {
    let mut g = playing(59.);
    g.tick(Controls::default(), 1.);
    assert_eq!(g.achievements().filter(|a| a.2).count(), 3);
    g.tick(
        Controls {
            back: true,
            ..Default::default()
        },
        1.,
    );
    g.tick(Controls::default(), 10.);
    assert_eq!(g.seconds(), 60);
    g.tick(
        Controls {
            reset: true,
            ..Default::default()
        },
        0.,
    );
    assert_eq!(g.achievements().filter(|a| a.2).count(), 0);
}

#[test]
fn phone_blocks_movement_but_time_continues() {
    let mut g = playing(0.);
    let pos = g.player.position;
    g.tick(
        Controls {
            phone: true,
            motion: Motion {
                movement: Vec2::Y,
                ..Default::default()
            },
            ..Default::default()
        },
        2.,
    );
    assert_eq!(g.player.position, pos);
    assert_eq!(g.seconds(), 2);
    g.tick(
        Controls {
            back: true,
            ..Default::default()
        },
        0.,
    );
    assert!(g.active && g.panel.is_none());
}

#[test]
fn arrivals_do_not_block_the_player_before_reaching_them() {
    let mut g = playing(29.);
    let pos = g.player.position;
    g.passengers = vec![Passenger {
        id: 1,
        pos: pos + Vec3::X * 0.2,
        angle: 0.,
        start: 30.,
    }];
    for delta in [0., 1., 4.] {
        g.tick(Controls::default(), delta);
        if g.seconds() < 34 {
            assert_eq!(g.player.position, pos);
        } else {
            assert!(g.player.position.x < pos.x);
        }
    }
}

#[test]
fn platform_has_a_safe_edge() {
    let mut g = playing(0.);
    g.tick(
        Controls {
            motion: Motion {
                movement: Vec2::NEG_X,
                ..Default::default()
            },
            ..Default::default()
        },
        0.08,
    );
    assert_eq!(g.player.position.x, 0.78);
}

#[test]
fn false_alarm_repeats() {
    let mut g = playing(18.);
    assert_eq!(g.message(), "ЕДЕТ!");
    assert_eq!(wave(18.), 1.);
    g.tick(Controls::default(), 2.);
    assert_eq!(g.message(), "…Показалось.");
    g.tick(Controls::default(), 28.);
    assert_eq!(g.message(), "ЕДЕТ!");
}

#[test]
fn turning_left_changes_forward_but_looking_up_keeps_feet_on_ground() {
    let mut game = playing(0.);
    game.passengers.clear();
    game.player.position = Vec3::new(4., 0., 0.);
    game.player.yaw = std::f32::consts::FRAC_PI_2;
    game.player.pitch = 1.;
    game.tick(
        Controls {
            motion: Motion {
                movement: Vec2::NEG_Y,
                ..Default::default()
            },
            ..Default::default()
        },
        0.05,
    );
    let pos = game.player.position;
    assert!(pos.x < 4.);
    assert_eq!(pos.y, 0.);
    assert!(pos.z.abs() < 1e-6);
}

#[test]
fn posts_block_both_rows_on_either_side_of_spawn() {
    use crate::platform;
    for x in platform::POST_ROWS {
        for index in [-2, 0, 2] {
            let post = Vec3::new(x, 0., platform::post_z(index));
            let mut pos = post + Vec3::Z * 0.1;
            platform::keep_on_platform(&mut pos);
            assert!((pos.distance(post) - 0.46).abs() < 1e-5);
        }
    }
}

#[test]
fn awards_replace_the_phone_and_back_returns_to_play() {
    let mut game = playing(0.);
    game.tick(
        Controls {
            phone: true,
            ..Default::default()
        },
        0.,
    );
    assert_eq!(game.panel(), Some(Panel::Phone));
    game.tick(
        Controls {
            awards: true,
            ..Default::default()
        },
        0.,
    );
    assert_eq!(game.panel(), Some(Panel::Awards));
    game.tick(
        Controls {
            back: true,
            ..Default::default()
        },
        0.,
    );
    assert_eq!(game.panel(), None);
    assert!(game.active());
}
