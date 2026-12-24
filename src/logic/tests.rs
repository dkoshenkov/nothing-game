use super::*;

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
    let pos = g.pos;
    g.tick(
        Controls {
            phone: true,
            movement: Vec2::Y,
            ..Default::default()
        },
        2.,
    );
    assert_eq!(g.pos, pos);
    assert_eq!(g.seconds(), 2);
    g.tick(
        Controls {
            back: true,
            ..Default::default()
        },
        0.,
    );
    assert!(g.active && !g.phone);
}
#[test]
fn arrivals_do_not_block_the_player_before_reaching_them() {
    let mut g = playing(29.);
    let pos = g.pos;
    g.passengers = vec![Passenger {
        id: 1,
        pos: pos + Vec3::X * 0.2,
        angle: 0.,
        start: 30.,
    }];
    for delta in [0., 1., 4.] {
        g.tick(Controls::default(), delta);
        if g.seconds() < 34 {
            assert_eq!(g.pos, pos);
        } else {
            assert!(g.pos.x < pos.x);
        }
    }
}
#[test]
fn platform_has_a_safe_edge() {
    let mut g = playing(0.);
    g.tick(
        Controls {
            movement: Vec2::NEG_X,
            ..Default::default()
        },
        0.08,
    );
    assert_eq!(g.pos.x, 0.78);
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
