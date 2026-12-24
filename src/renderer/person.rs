use super::geometry::Model;
use bevy::prelude::*;
fn person(i: usize) -> Mesh {
    let mut model = Model::default();
    let coat = [
        0x243551, 0x964336, 0x2a303f, 0x434456, 0xd18d35, 0x435f63, 0x242739, 0x772d41, 0x454764,
        0xb2a69a, 0x33394c, 0x516552, 0x276593, 0x202436, 0x5b4554, 0x37534d,
    ][i % 16];
    let hat = [
        0xffb33f, 0x282b3a, 0x9d293e, 0x586579, 0xd1c4ad, 0x303542, 0x42786b,
    ][i % 7];
    let skin = [0xc48b68, 0x976048, 0xefbc99, 0xd99b7c][i % 4];
    let dark = 0x202534;
    // Ноги стоят на одной ступени. Тень ограничена глубиной проступи.
    model.column(vec3(0., 0.004, 0.), vec2(0.30, 0.173), 0.002, 1., 0x252a32);
    for x in [-0.108, 0.108] {
        model.block(vec3(x, 0.405, 0.), vec3(0.157, 0.71, 0.18), dark);
        model.block(vec3(x, 0.062, -0.02), vec3(0.177, 0.119, 0.29), 0x171b28);
    }
    // Пуховик, голова и шапка.
    model.column(vec3(0., 0.68, 0.), vec2(0.296, 0.212), 0.68, 0.98, coat);
    model.column(vec3(0., 1.36, 0.), vec2(0.29, 0.21), 0.12, 0.54, coat);
    model.column(vec3(0., 1.45, 0.), vec2(0.153, 0.155), 0.31, 1., skin);
    model.column(vec3(0., 1.68, 0.), vec2(0.171, 0.172), 0.16, 0.78, hat);

    for x in [-0.28, 0.28] {
        model.column(vec3(x, 0.85, 0.), vec2(0.096, 0.121), 0.55, 1.05, coat);
        model.column(vec3(x, 0.75, -0.016), vec2(0.078, 0.097), 0.11, 1., dark);
    }
    for j in 0..4 {
        model.column(
            vec3(0., 0.71 + j as f32 * 0.16, 0.),
            vec2(0.303, 0.222),
            0.139,
            1.014,
            coat,
        );
    }
    model.block(vec3(0., 1.075, -0.213), vec3(0.017, 0.71, 0.014), dark);
    model.column(
        vec3(0., 1.39, 0.),
        vec2(0.217, 0.227),
        0.125,
        0.95,
        if i.is_multiple_of(3) { hat } else { dark },
    );
    model.block(
        vec3(0., 1.607, 0.091),
        vec3(0.239, 0.221, 0.146),
        [0x422f2c, 0x291e1f, 0x916345, 0x574339][i % 4],
    );
    for x in [-0.062, 0.062] {
        model.block(vec3(x, 1.616, -0.145), vec3(0.031, 0.023, 0.017), dark);
    }
    model.block(vec3(0., 1.579, -0.15), vec3(0.043, 0.06, 0.04), skin);
    model.column(vec3(0., 1.665, 0.), vec2(0.184, 0.186), 0.081, 1., hat);
    if i.is_multiple_of(4) {
        model.column(vec3(0., 1.84, 0.), vec2(0.065, 0.065), 0.077, 0.84, hat);
    }
    if i % 5 == 1 {
        for x in [-0.064, 0.064] {
            model.block(vec3(x, 1.617, -0.151), vec3(0.102, 0.052, 0.015), 0x212731);
        }
        model.block(vec3(0., 1.62, -0.16), vec3(0.044, 0.012, 0.012), 0x212731);
    }
    // Рюкзак или телефон.
    if i % 3 != 1 {
        model.column(vec3(0., 0.794, 0.248), vec2(0.235, 0.133), 0.5, 0.9, dark);
        model.block(vec3(0., 0.971, 0.362), vec3(0.304, 0.212, 0.072), 0x39435a);
        model.block(vec3(0., 1.064, 0.405), vec3(0.29, 0.015, 0.012), 0x151925);
        model.block(vec3(0., 1.186, 0.366), vec3(0.073, 0.047, 0.012), hat);
    } else {
        model.block(vec3(0.268, 1.11, -0.22), vec3(0.107, 0.186, 0.026), dark);
        model.block(
            vec3(0.268, 1.11, -0.201),
            vec3(0.089, 0.161, 0.01),
            0x9ccade,
        );
    }
    model.mesh()
}

use super::tunnel::{LANE, uphill};
use crate::logic::{Descent, PASSENGER_SECTIONS, STEPS_PER_SECTION, section_length};

#[derive(Component)]
pub(super) struct Rider {
    origin: f32,
    x: f32,
    neighbor: Option<usize>,
    heading: f32,
    phase: f32,
}

fn sample(id: u32) -> f32 {
    let n = id.wrapping_mul(2654435761);
    let mixed = (n ^ (n >> 16)).wrapping_mul(2246822519);
    (mixed >> 8) as f32 / 16777216.
}

const FIRST_STEP: i32 = -8 * STEPS_PER_SECTION;
const TOTAL_STEPS: i32 = PASSENGER_SECTIONS * STEPS_PER_SECTION;

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: Handle<StandardMaterial>,
    ride: &Descent,
) {
    let models: Vec<_> = (0..48).map(|id| meshes.add(person(id))).collect();
    let mut add = |id: u32, x: f32, origin: f32, neighbor: Option<usize>, pair: bool| {
        let heading = if neighbor.is_none() {
            std::f32::consts::PI
        } else {
            0.
        } + (sample(id + 70) - 0.5) * 0.28;
        let variant = (sample(id + 33) * models.len() as f32) as usize;
        let width = if pair {
            0.72
        } else {
            0.79 + sample(id + 310) * 0.10
        };
        let height = 0.855 + 0.169 * sample(id + 98);
        commands.spawn((
            Mesh3d(models[variant].clone()),
            MeshMaterial3d(material.clone()),
            Rider {
                x,
                origin,
                neighbor,
                heading,
                phase: sample(id + 88) * std::f32::consts::TAU,
            },
            Transform::from_scale(vec3(width, height, 0.85)),
        ));
    };
    for (index, person) in ride.walk.neighbors.iter().enumerate() {
        let id = ((TOTAL_STEPS - person.step + 11 * STEPS_PER_SECTION) * 2) as u32
            + u32::from(person.x < 0.);
        add(id, person.x, 0., Some(index), true);
    }
    let spacing = section_length() as f32 / STEPS_PER_SECTION as f32;
    for lane in [-1, 1] {
        for step in (FIRST_STEP..FIRST_STEP + TOTAL_STEPS).step_by(2) {
            let row = ((lane + 1) * TOTAL_STEPS + step - FIRST_STEP) as u32;
            let pair = row == 0 || sample(row + 572) < 0.58;
            for seat in 0..=u32::from(pair) {
                let id = row * 2 + seat;
                let x = LANE * lane as f32
                    + if pair {
                        if seat == 0 { -0.278 } else { 0.278 }
                    } else {
                        (sample(id + 20) - 0.5) * 0.46
                    };
                add(id, x, step as f32 * spacing, None, pair);
            }
        }
    }
}

fn belt_position(origin: f32, offset: f32) -> f32 {
    let start = FIRST_STEP as f32 * section_length() as f32 / STEPS_PER_SECTION as f32;
    let length = PASSENGER_SECTIONS as f32 * section_length() as f32;
    start + (origin - start + offset).rem_euclid(length)
}

pub(super) fn ride(
    ride: Res<Descent>,
    time: Res<Time<Real>>,
    mut passengers: Query<(&Rider, &mut Transform)>,
) {
    let offset = ride.passengers_offset();
    for (rider, mut transform) in &mut passengers {
        let (distance, x) = if let Some(index) = rider.neighbor {
            let person = &ride.walk.neighbors[index];
            (-ride.walk.relative(person), person.x)
        } else {
            (belt_position(rider.origin, offset), rider.x)
        };
        transform.translation = uphill(distance) + vec3(x, 0.005, 0.);
        let glance = 0.072 * (time.elapsed_secs() * 0.72 + rider.phase).sin();
        transform.rotation = Quat::from_rotation_y(rider.heading + glance);
    }
}

#[test]
fn riders_stay_on_steps_at_section_boundaries() {
    let section = section_length() as f32;
    for n in 0..PASSENGER_SECTIONS {
        let distance = belt_position(-2. * section, n as f32 * section + 0.123);
        let step = (distance - 0.123) / section * STEPS_PER_SECTION as f32;
        assert!((step - step.round()).abs() < 0.0001);
    }
}
