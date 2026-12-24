//! X поперёк лент, Y вверх, Z назад. Расстояния вдоль наклона — в метрах.
//! Ступени и светильники стоят вертикально, свод перпендикулярен ленте.
use super::geometry::Model;
use crate::logic::{SLOPE, STEPS_PER_SECTION, TREAD, section_length};
use bevy::prelude::*;
use std::f32::consts::PI;

const BRASS: u32 = 0xc18a46;
const ENAMEL: u32 = 0x154448;
const STEEL: u32 = 0x9ca5a6;
pub(super) const LANE: f32 = 1.68;
const RADIUS: f32 = 3.12;

pub fn uphill(distance: f32) -> Vec3 {
    vec3(0., SLOPE.sin() as f32, SLOPE.cos() as f32) * distance
}

fn half_length() -> f32 {
    section_length() as f32 / 2.
}

pub fn shell() -> Mesh {
    let mut model = Model::default();
    vault(&mut model);
    for side in [-1., 1.] {
        wall(&mut model, side);
        divider(&mut model, side * LANE / 2.);
        divider(&mut model, side * 1.5 * LANE);
        lamp(&mut model, side * LANE / 2.);
    }
    model.mesh()
}

// Воображаемый циркуль вращается в плоскости сечения тоннеля.
fn arch(angle: f32, radius: f32) -> Vec3 {
    let up = vec3(0., SLOPE.cos() as f32, -SLOPE.sin() as f32);
    Vec3::Y * 1.24 + Vec3::X * (radius * angle.cos()) + up * (radius * angle.sin())
}

fn vault(model: &mut Model) {
    const PANELS: usize = 40;
    let half = half_length();
    for i in 0..PANELS {
        let angle = |i: usize| PI * i as f32 / PANELS as f32;
        let from = angle(i);
        let to = angle(i + 1);
        let a = arch(from, RADIUS);
        let b = arch(to, RADIUS);
        let finish = arch(to - 0.0025, RADIUS);
        // Пластины свода светлее рядом с лампой и темнее у стыка секций.
        let brightness = |t: f32| 0.56 + 0.32 * t.sin();
        for j in -5..5 {
            let at = |j: i32| uphill(half * j as f32 / 5.);
            let light = |j: i32| 0.4 + 0.66 * (-0.09 * (j * j) as f32).exp();
            let start = at(j);
            let end = at(j + 1);
            let color = if i % 4 == 0 { 0xead8b9 } else { 0xe0cdb0 };
            model.lit_face(
                [a + start, finish + start, finish + end, a + end],
                color,
                [
                    brightness(from) * light(j),
                    brightness(to) * light(j),
                    brightness(to) * light(j + 1),
                    brightness(from) * light(j + 1),
                ],
            );
        }
        let span = uphill(half);
        model.face(
            [finish - span, b - span, b + span, finish + span],
            0x655f57,
            0.65,
        );
        for (z, width, radius, color, light) in [
            (-half, 0.17, 3.085, 0x353c3a, 0.8),
            (-half + 0.085, 0.067, 3.073, BRASS, 0.9),
            (0., 0.035, 3.105, 0x8e7960, 0.8),
            (half - 0.08, 0.08, 3.07, 0x877254, 0.75),
        ] {
            let lo = uphill(z);
            let hi = uphill(z + width);
            let p = arch(from, radius);
            let q = arch(to, radius);
            model.face([p + lo, q + lo, q + hi, p + hi], color, light);
            model.face([p + hi, q + hi, b + hi, a + hi], color, light * 0.55);
        }
    }
}

// Продольная полоса. Пара точек задаёт её профиль на поперечном срезе.
fn strip(model: &mut Model, a: Vec3, b: Vec3, color: u32, brightness: f32) {
    let span = uphill(half_length());
    model.face([a - span, b - span, b + span, a + span], color, brightness);
}

fn wall(model: &mut Model, side: f32) {
    let point = |x, y| vec3(side * x, y, 0.);
    strip(model, point(2.33, -0.2), point(RADIUS, -0.2), 0x212e34, 1.);
    strip(
        model,
        point(RADIUS, -0.2),
        point(RADIUS, 1.24),
        0x162e34,
        1.,
    );
    // Керамическая плитка с тонкими светлыми швами.
    for row in 0..6 {
        let bottom = row as f32 * 0.2;
        for i in -6_i32..6 {
            let width = half_length() / 6.;
            let a = uphill(i as f32 * width);
            let b = uphill((i + 1) as f32 * width - 0.009);
            let lower = point(3.11, bottom);
            let upper = point(3.11, bottom + 0.19);
            model.face(
                [lower + a, lower + b, upper + b, upper + a],
                ENAMEL,
                0.83 + (i + row).rem_euclid(3) as f32 * 0.085,
            );
        }
    }
    for (lo, hi, x, color) in [
        (0.92, 0.96, 3.095, BRASS),
        (1.15, 1.26, 3.07, 0x5c3628),
        (1.26, 1.29, 3.07, BRASS),
    ] {
        strip(model, point(x, lo), point(x, hi), color, 1.);
    }
}

fn divider(model: &mut Model, x: f32) {
    let point = |dx, y| vec3(x + dx, y, 0.);
    strip(model, point(-0.233, 0.83), point(0.233, 0.83), 0x82533b, 1.);
    strip(
        model,
        point(-0.102, 0.837),
        point(0.102, 0.837),
        0xb1784f,
        1.,
    );
    for side in [-1., 1.] {
        let panel = |y| point(side * 0.23, y);
        for (low, high, color, shade) in [
            (-0.4, 0.17, 0x202c31, 1.),
            (0.17, 0.21, STEEL, 0.9),
            (0.21, 0.3, 0x523127, 0.95),
            (0.3, 0.76, 0x844732, 0.82),
            (0.76, 0.81, BRASS, 1.),
            (0.81, 0.83, 0x4c3029, 1.),
        ] {
            strip(model, panel(low), panel(high), color, shade);
        }
        let rail = x + side * 0.188;
        let at = |dx, y| vec3(rail + side * dx, y, 0.);
        strip(model, at(0.025, 0.828), at(0.025, 0.93), STEEL, 0.67);
        strip(model, at(-0.025, 0.828), at(-0.025, 0.93), STEEL, 0.95);
        // Скруглённый профиль резинового поручня с узким бликом.
        let profile = [
            (-0.061, 0.916),
            (-0.061, 0.973),
            (-0.041, 0.995),
            (0.035, 0.995),
            (0.055, 0.985),
            (0.061, 0.972),
            (0.061, 0.916),
        ];
        for (edge, color) in profile
            .windows(2)
            .zip([0x17181c, 0x303338, 0x25272a, 0x515258, 0x353641, 0x141519])
        {
            strip(
                model,
                at(edge[0].0, edge[0].1),
                at(edge[1].0, edge[1].1),
                color,
                1.,
            );
        }
        for i in -2..2 {
            let seam = uphill(half_length() * i as f32 / 2.);
            let a = point(side * 0.232, 0.3) + seam;
            let b = point(side * 0.232, 0.76) + seam;
            model.face([a, b, b + uphill(0.012), a + uphill(0.012)], 0x44291f, 1.);
        }
    }
}

fn lamp(model: &mut Model, x: f32) {
    let mut collar = |y, radius, height, scale, color| {
        model.column(vec3(x, y, 0.), Vec2::splat(radius), height, scale, color);
    };
    collar(0.775, 0.125, 0.13, 0.88, 0x44332c);
    collar(0.905, 0.113, 0.025, 1., BRASS);
    collar(0.93, 0.095, 0.08, 0.52, 0x654836);
    collar(1.01, 0.05, 0.33, 1., 0x926236);
    collar(1.34, 0.062, 0.1, 2.1, BRASS);
    collar(1.44, 0.146, 0.047, 1., 0x3e3531);
    collar(1.487, 0.148, 0.03, 1., 0xfbb559);
    // Матовый плафон. Яркость задаётся на вершинах от тёплого края к центру.
    let rings = [
        (1.517, 0.123, 0.94),
        (1.568, 0.174, 1.5),
        (1.64, 0.19, 1.78),
        (1.91, 0.19, 1.78),
        (1.99, 0.17, 1.5),
        (2.055, 0.112, 1.25),
        (2.084, 0., 1.05),
    ];
    for i in 0..16 {
        let point = |i: i32, y: f32, r: f32| {
            let a = PI * i as f32 / 8.;
            vec3(x + a.cos() * r, y, a.sin() * r)
        };
        for pair in rings.windows(2) {
            let (y, r, l) = pair[0];
            let (top, r2, l2) = pair[1];
            model.lit_face(
                [
                    point(i, y, r),
                    point(i + 1, y, r),
                    point(i + 1, top, r2),
                    point(i, top, r2),
                ],
                0xffd999,
                [l, l, l2, l2],
            );
        }
    }
}

pub fn stairs(returning: bool) -> Mesh {
    let mut model = Model::default();
    let run = TREAD as f32;
    let rise = (TREAD * SLOPE.tan()) as f32;
    for n in -STEPS_PER_SECTION / 2..STEPS_PER_SECTION / 2 {
        let step = vec3(0., n as f32 * rise, n as f32 * run);
        for lane in -1..=1 {
            if (lane != 0) != returning {
                continue;
            }
            let center = step + Vec3::X * lane as f32 * LANE;
            model.block(
                center - Vec3::Y * (rise / 2.),
                vec3(1.24, rise, run),
                0x333e47,
            );
            let tread = |x, z| center + vec3(x, 0.002, z);
            for groove in 0..42 {
                let x = groove as f32 * 0.029 - 0.609;
                model.face(
                    [
                        tread(x, -0.2),
                        tread(x + 0.017, -0.2),
                        tread(x + 0.017, 0.2),
                        tread(x, 0.2),
                    ],
                    0x727c80,
                    1.,
                );
            }
            model.block(
                center + vec3(0., 0.004, -0.186),
                vec3(1.215, 0.007, 0.024),
                0xe6a13a,
            );
            for side in [-1., 1.] {
                model.block(
                    center + vec3(side * 0.589, 0.004, 0.),
                    vec3(0.019, 0.008, run),
                    0xe6a13a,
                );
            }
        }
    }
    model.mesh()
}
