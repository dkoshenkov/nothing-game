use super::geometry::Model;
use crate::{logic::rnd, platform};
use bevy::prelude::*;

const STEEL: u32 = 0x456367;
const ICE: u32 = 0xe6e5ec;

pub(super) fn station() -> Mesh {
    let mut model = Model::default();
    city(&mut model);
    tracks(&mut model);
    platform_side(&mut model, 0., 1.);
    platform_side(&mut model, platform::OPPOSITE_EDGE, -1.);
    signs(&mut model);
    model.mesh()
}

fn city(model: &mut Model) {
    model.block(vec3(0., -1.42, 0.), vec3(250., 0.4, 400.), ICE);
    for i in 0..32 {
        let x = if i < 16 { -50. } else { 46. };
        let z = (i % 16) as f32 * 19. - 143.;
        let h = 14. + rnd(i) * 32.;
        model.block(
            vec3(x, h / 2. - 2., z),
            vec3(12., h, 17.),
            [0x85879b, 0x9393a0, 0xab9393][i % 3],
        );
        for f in 0..(h / 2.9) as usize {
            for j in 0..7 {
                let c = if rnd(171 * i + 9 * f + j) > 0.76 {
                    0xffcf89
                } else {
                    0x434d67
                };
                model.block(
                    vec3(x - x.signum() * 6., f as f32 * 2.9, z - 7. + 2.3 * j as f32),
                    vec3(0.2, 1.55, 1.28),
                    c,
                );
            }
        }
        model.block(vec3(x, h - 2., z), vec3(12.4, 0.4, 17.4), ICE);
    }
}

fn tracks(model: &mut Model) {
    for x in [-23., -18., -6., -2., 10., 15.] {
        model.block(vec3(x, -1.15, 0.), vec3(3.7, 0.25, 310.), 0x4c4853);
        for j in -120..120 {
            model.block(
                vec3(x, -1., j as f32 * 0.76),
                vec3(2.7, 0.14, 0.23),
                0x292a36,
            );
        }
        for a in [-0.76, 0.76] {
            model.block(vec3(x + a, -0.87, 0.), vec3(0.11, 0.18, 310.), 0x463d41);
            model.block(vec3(x + a, -0.77, 0.), vec3(0.12, 0.03, 310.), 0xa7a0a2);
        }
    }
    for j in -6..7 {
        let z = j as f32 * 15.;
        for x in [-26., 19.] {
            model.block(vec3(x, 3., z), vec3(0.25, 9., 0.24), STEEL);
            model.block(vec3(x, 6., z), vec3(12., 0.18, 0.18), STEEL);
        }
        for x in [-22., 14.] {
            model.block(vec3(x, 5.75, z), vec3(0.044, 0.04, 15.), 0x303443);
        }
    }
}

fn platform_side(model: &mut Model, edge: f32, side: f32) {
    // Отсчитываем расстояния от края обеих платформ в сторону ограды.
    let at = |x: f32| edge + x * side;
    model.block(
        vec3(at(platform::WIDTH / 2.), -0.58, 0.),
        vec3(platform::WIDTH, 1.16, 150.),
        0x777884,
    );
    for j in -75..75 {
        let z = j as f32;
        model.block(
            vec3(at(platform::WIDTH / 2.), 0., z),
            vec3(7.99, 0.018, 0.985),
            if j % 3 == 0 { 0x898891 } else { 0x81838b },
        );
        model.block(vec3(at(0.13), 0.015, z), vec3(0.25, 0.02, 0.98), ICE);
    }
    model.block(
        vec3(at(platform::SAFETY_LINE), 0.019, 0.),
        vec3(0.13, 0.02, 150.),
        0xfbb740,
    );
    for x in 1..8 {
        model.block(
            vec3(at(x as f32), 0.011, 0.),
            vec3(0.012, 0.004, 150.),
            0x54505b,
        );
    }
    model.block(
        vec3(at(platform::WIDTH / 2.), 4.48, 0.),
        vec3(8.46, 0.2, 150.),
        0x779096,
    );
    model.block(
        vec3(at(platform::WIDTH / 2.), 4.63, 0.),
        vec3(8.5, 0.13, 150.),
        ICE,
    );
    model.block(vec3(at(-0.2), 4.34, 0.), vec3(0.14, 0.4, 150.), STEEL);
    for x in 0..24 {
        model.block(
            vec3(at(x as f32 / 3.), 4.36, 0.),
            vec3(0.05, 0.07, 150.),
            0x43555a,
        );
    }
    for j in -12..=12 {
        let z = platform::post_z(j);
        model.block(
            vec3(at(platform::WIDTH / 2.), 4.21, z),
            vec3(8.35, 0.24, 0.18),
            STEEL,
        );
        for x in platform::POST_ROWS {
            model.block(vec3(at(x), 2.04, z), vec3(0.27, 4.2, 0.29), STEEL);
            model.block(vec3(at(x), 0.34, z), vec3(0.43, 0.68, 0.45), 0x344452);
            model.block(vec3(at(x), 3.93, z), vec3(0.68, 0.36, 0.35), STEEL);
            model.block(vec3(at(x), 1.53, z), vec3(0.29, 0.12, 0.31), 0xb5c6c2);
        }
        for x in [1.32, 5.1] {
            model.block(vec3(at(x), 4.09, z), vec3(0.25, 0.12, 4.4), 0x32424b);
            model.block(vec3(at(x), 4.01, z), vec3(0.19, 0.05, 4.28), 0xfff4cc);
        }
        model.block(
            vec3(at(platform::FENCE), 1.08, z),
            vec3(0.12, 2.2, 0.11),
            STEEL,
        );
        for k in 0..24 {
            model.block(
                vec3(at(platform::FENCE), 0.68, z + k as f32 * 0.25),
                vec3(0.04, 1.32, 0.04),
                STEEL,
            );
        }
    }
    model.block(
        vec3(at(platform::FENCE), 1.36, 0.),
        vec3(0.09, 0.09, 150.),
        STEEL,
    );
}

// Каждая строка содержит семь символов шириной по 5 пикселей.
// Слева направо читается «7 ВЫХИНО». Решётка — светящийся пиксель.
const SIGN: [&str; 7] = [
    "##### ####. #...# #...# #...# #...# .###.",
    "....# #...# #...# #...# #..## #...# #...#",
    "...#. #...# #...# .#.#. #..## #...# #...#",
    "..#.. ####. ###.# ..#.. #.#.# ##### #...#",
    ".#... #...# #.#.# .#.#. ##..# #...# #...#",
    ".#... #...# #.#.# #...# ##..# #...# #...#",
    ".#... ####. ###.# #...# #...# #...# .###.",
];

fn signs(model: &mut Model) {
    for j in -3..=3 {
        let z = j as f32 * 18. - 4.;
        for x in [1., 3.45] {
            model.block(vec3(x, 3.96, z), vec3(0.045, 0.86, 0.05), 0x202534);
        }
        model.block(vec3(2.22, 3.22, z), vec3(3.34, 0.81, 0.11), 0x192132);
        model.block(
            vec3(2.22, 2.86, z + 0.061),
            vec3(3.34, 0.085, 0.02),
            0xb052d7,
        );
        model.block(vec3(0.98, 3.26, z + 0.06), vec3(0.53, 0.54, 0.02), 0x9c41be);

        for letter in 0..7 {
            let origin_x = if letter == 0 {
                0.87
            } else {
                1.42 + (letter - 1) as f32 * 0.38
            };
            for (row, line) in SIGN.iter().enumerate() {
                let start = letter * 6;
                for (col, pixel) in line.as_bytes()[start..start + 5].iter().enumerate() {
                    if *pixel == b'#' {
                        let center = vec3(
                            origin_x + col as f32 * 0.058,
                            3.44 - row as f32 * 0.06,
                            z + 0.08,
                        );
                        model.block(center, vec3(0.059, 0.061, 0.02), 0xffffff);
                    }
                }
            }
        }
    }
}

#[test]
fn sign_has_seven_readable_five_pixel_letters() {
    for line in SIGN {
        assert_eq!(line.split(' ').count(), 7);
        for letter in line.split(' ') {
            assert_eq!(letter.len(), 5);
            assert!(letter.bytes().all(|pixel| matches!(pixel, b'.' | b'#')));
        }
    }
}
