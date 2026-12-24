use super::geometry::Model;
use bevy::prelude::*;
pub(super) fn person(i: usize, far: bool) -> Mesh {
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
    // Дальние силуэты состоят из четырёх блоков.
    if far {
        model.block(vec3(0., 0.35, 0.), vec3(0.34, 0.7, 0.21), dark);
        model.block(vec3(0., 1.05, 0.), vec3(0.59, 0.8, 0.42), coat);
        model.block(vec3(0., 1.56, 0.), vec3(0.27, 0.24, 0.28), skin);
        model.block(vec3(0., 1.75, 0.), vec3(0.31, 0.18, 0.32), hat);
        return model.mesh();
    }
    // Тень, ноги и обувь.
    model.column(vec3(0., 0.033, 0.), vec2(0.33, 0.28), 0.002, 1., 0x525364);
    for x in [-0.108, 0.108] {
        model.block(vec3(x, 0.405, 0.), vec3(0.157, 0.71, 0.18), dark);
        model.block(vec3(x, 0.095, -0.032), vec3(0.177, 0.119, 0.29), 0x171b28);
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
    model.block(vec3(0., 1.607, 0.091), vec3(0.239, 0.221, 0.146), 0x422f2c);
    for x in [-0.062, 0.062] {
        model.block(vec3(x, 1.616, -0.145), vec3(0.031, 0.023, 0.017), dark);
    }
    model.block(vec3(0., 1.579, -0.15), vec3(0.043, 0.06, 0.04), skin);
    model.column(vec3(0., 1.665, 0.), vec2(0.184, 0.186), 0.081, 1., hat);
    if i.is_multiple_of(4) {
        model.column(vec3(0., 1.84, 0.), vec2(0.065, 0.065), 0.077, 0.84, hat);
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
