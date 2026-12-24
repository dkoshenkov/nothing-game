use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::mesh::{Indices, PrimitiveTopology},
};
#[derive(Default)]
struct Model {
    p: Vec<[f32; 3]>,
    c: Vec<[f32; 4]>,
    i: Vec<u32>,
}
impl Model {
    fn face(&mut self, v: [[f32; 3]; 4], c: u32, k: f32) {
        let a = self.p.len() as u32;
        let [_, r, g, b] = c.to_be_bytes();
        let mut col = Color::srgb_u8(r, g, b).to_linear().to_f32_array();
        for x in &mut col[..3] {
            *x *= k
        }
        self.p.extend(v);
        self.c.extend([col; 4]);
        self.i.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
    }
    fn block(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
        let (a, b, l, r, u, v) = (
            x - w / 2.,
            x + w / 2.,
            y - h / 2.,
            y + h / 2.,
            z - d / 2.,
            z + d / 2.,
        );
        self.face([[a, l, v], [b, l, v], [b, r, v], [a, r, v]], c, 0.86);
        self.face([[b, l, u], [a, l, u], [a, r, u], [b, r, u]], c, 0.64);
        self.face([[a, l, u], [a, l, v], [a, r, v], [a, r, u]], c, 1.14);
        self.face([[b, l, v], [b, l, u], [b, r, u], [b, r, v]], c, 0.58);
        self.face([[a, r, v], [b, r, v], [b, r, u], [a, r, u]], c, 1.45);
        self.face([[a, l, u], [b, l, u], [b, l, v], [a, l, v]], c, 0.48);
    }
    fn ring(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32, h: f32, t: f32, c: u32) {
        let pt = |i: usize, s: f32, b: f32| {
            let a = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_4;
            [x + a.cos() * w * s, b, z + a.sin() * d * s]
        };
        for i in 0..8 {
            self.face(
                [
                    pt(i, 1., y),
                    pt(i + 1, 1., y),
                    pt(i + 1, t, y + h),
                    pt(i, t, y + h),
                ],
                c,
                [0.58, 0.72, 0.95, 1.13, 0.92, 0.67, 0.59, 0.48][i],
            );
            self.face(
                [
                    [x, y + h, z],
                    pt(i, t, y + h),
                    pt(i + 1, t, y + h),
                    [x, y + h, z],
                ],
                c,
                1.25,
            );
        }
    }
    fn mesh(self) -> Mesh {
        let n = self.p.len();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; n])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.c)
        .with_inserted_indices(Indices::U32(self.i))
    }
}
pub fn rnd(i: usize) -> f32 {
    let mut n = (i as u32).wrapping_mul(2654435761);
    n ^= n >> 16;
    n = n.wrapping_mul(2246822519);
    (n >> 8) as f32 / 16777216.
}
pub fn station() -> Mesh {
    let mut m = Model::default();
    let steel = 0x456367;
    let ice = 0xe6e5ec;
    m.block(0., -1.42, 0., 250., 0.4, 400., ice);
    for i in 0..32 {
        let x = if i < 16 { -50. } else { 46. };
        let z = (i % 16) as f32 * 19. - 143.;
        let h = 14. + rnd(i) * 32.;
        m.block(
            x,
            h / 2. - 2.,
            z,
            12.,
            h,
            17.,
            [0x85879b, 0x9393a0, 0xab9393][i % 3],
        );
        for f in 0..(h / 2.9) as usize {
            for j in 0..7 {
                let c = if rnd(171 * i + 9 * f + j) > 0.76 {
                    0xffcf89
                } else {
                    0x434d67
                };
                m.block(
                    x - x.signum() * 6.,
                    f as f32 * 2.9,
                    z - 7. + 2.3 * j as f32,
                    0.2,
                    1.55,
                    1.28,
                    c,
                );
            }
        }
        m.block(x, h - 2., z, 12.4, 0.4, 17.4, ice);
    }
    for x in [-23., -18., -6., -2., 10., 15.] {
        m.block(x, -1.15, 0., 3.7, 0.25, 310., 0x4c4853);
        for j in -120..120 {
            m.block(x, -1., j as f32 * 0.76, 2.7, 0.14, 0.23, 0x292a36);
        }
        for a in [-0.76, 0.76] {
            m.block(x + a, -0.87, 0., 0.11, 0.18, 310., 0x463d41);
            m.block(x + a, -0.77, 0., 0.12, 0.03, 310., 0xa7a0a2);
        }
    }
    for j in -6..7 {
        let z = j as f32 * 15.;
        for x in [-26., 19.] {
            m.block(x, 3., z, 0.25, 9., 0.24, steel);
            m.block(x, 6., z, 12., 0.18, 0.18, steel);
        }
        for x in [-22., 14.] {
            m.block(x, 5.75, z, 0.044, 0.04, 15., 0x303443);
        }
    }
    for side in [1., -1.] {
        let edge = if side > 0. { 0. } else { -8. };
        let at = |x: f32| edge + x * side;
        m.block(at(4.), -0.58, 0., 8., 1.16, 150., 0x777884);
        for j in -75..75 {
            let z = j as f32;
            m.block(
                at(4.),
                0.,
                z,
                7.99,
                0.018,
                0.985,
                if j % 3 == 0 { 0x898891 } else { 0x81838b },
            );
            m.block(at(0.13), 0.015, z, 0.25, 0.02, 0.98, ice);
        }
        m.block(at(0.59), 0.019, 0., 0.13, 0.02, 150., 0xfbb740);
        for x in 1..8 {
            m.block(at(x as f32), 0.011, 0., 0.012, 0.004, 150., 0x54505b);
        }
        m.block(at(4.), 4.48, 0., 8.46, 0.2, 150., 0x779096);
        m.block(at(4.), 4.63, 0., 8.5, 0.13, 150., ice);
        m.block(at(-0.2), 4.34, 0., 0.14, 0.4, 150., steel);
        for x in 0..24 {
            m.block(at(x as f32 / 3.), 4.36, 0., 0.05, 0.07, 150., 0x43555a);
        }
        for j in -12..=12 {
            let z = j as f32 * 6. + 1.;
            m.block(at(4.), 4.21, z, 8.35, 0.24, 0.18, steel);
            for x in [2.95, 6.85] {
                m.block(at(x), 2.04, z, 0.27, 4.2, 0.29, steel);
                m.block(at(x), 0.34, z, 0.43, 0.68, 0.45, 0x344452);
                m.block(at(x), 3.93, z, 0.68, 0.36, 0.35, steel);
                m.block(at(x), 1.53, z, 0.29, 0.12, 0.31, 0xb5c6c2);
            }
            for x in [1.32, 5.1] {
                m.block(at(x), 4.09, z, 0.25, 0.12, 4.4, 0x32424b);
                m.block(at(x), 4.01, z, 0.19, 0.05, 4.28, 0xfff4cc);
            }
            m.block(at(7.88), 1.08, z, 0.12, 2.2, 0.11, steel);
            for k in 0..24 {
                m.block(at(7.88), 0.68, z + k as f32 * 0.25, 0.04, 1.32, 0.04, steel);
            }
        }
        m.block(at(7.88), 1.36, 0., 0.09, 0.09, 150., steel);
    }
    for j in -3..=3 {
        let z = j as f32 * 18. - 4.;
        for x in [1., 3.45] {
            m.block(x, 3.96, z, 0.045, 0.86, 0.05, 0x202534);
        }
        m.block(2.22, 3.22, z, 3.34, 0.81, 0.11, 0x192132);
        m.block(2.22, 2.86, z + 0.061, 3.34, 0.085, 0.02, 0xb052d7);
        m.block(0.98, 3.26, z + 0.06, 0.53, 0.54, 0.02, 0x9c41be);
        let glyphs = [
            [31, 1, 2, 4, 8, 8, 8],
            [30, 17, 17, 30, 17, 17, 30],
            [17, 17, 17, 29, 21, 21, 29],
            [17, 17, 10, 4, 10, 17, 17],
            [17, 19, 19, 21, 25, 25, 17],
            [17, 17, 17, 31, 17, 17, 17],
            [14, 17, 17, 17, 17, 17, 14],
        ];
        for (n, g) in glyphs.iter().enumerate() {
            for (r, row) in g.iter().enumerate() {
                for k in 0..5 {
                    if row & (16 >> k) != 0 {
                        m.block(
                            if n == 0 {
                                0.87
                            } else {
                                1.42 + (n - 1) as f32 * 0.38
                            } + k as f32 * 0.058,
                            3.44 - r as f32 * 0.06,
                            z + 0.08,
                            0.059,
                            0.061,
                            0.02,
                            0xffffff,
                        );
                    }
                }
            }
        }
    }
    m.mesh()
}
pub fn person(i: usize, far: bool) -> Mesh {
    let mut m = Model::default();
    let coat = [
        0x243551, 0x964336, 0x2a303f, 0x434456, 0xd18d35, 0x435f63, 0x242739, 0x772d41, 0x454764,
        0xb2a69a, 0x33394c, 0x516552, 0x276593, 0x202436, 0x5b4554, 0x37534d,
    ][i % 16];
    let hat = [
        0xffb33f, 0x282b3a, 0x9d293e, 0x586579, 0xd1c4ad, 0x303542, 0x42786b,
    ][i % 7];
    let skin = [0xc48b68, 0x976048, 0xefbc99, 0xd99b7c][i % 4];
    let dark = 0x202534;
    if far {
        m.block(0., 0.35, 0., 0.34, 0.7, 0.21, dark);
        m.block(0., 1.05, 0., 0.59, 0.8, 0.42, coat);
        m.block(0., 1.56, 0., 0.27, 0.24, 0.28, skin);
        m.block(0., 1.75, 0., 0.31, 0.18, 0.32, hat);
        return m.mesh();
    }
    m.ring(0., 0.033, 0., 0.33, 0.28, 0.002, 1., 0x525364);
    for x in [-0.108, 0.108] {
        m.block(x, 0.405, 0., 0.157, 0.71, 0.18, dark);
        m.block(x, 0.095, -0.032, 0.177, 0.119, 0.29, 0x171b28);
    }
    m.ring(0., 0.68, 0., 0.296, 0.212, 0.68, 0.98, coat);
    m.ring(0., 1.36, 0., 0.29, 0.21, 0.12, 0.54, coat);
    m.ring(0., 1.45, 0., 0.153, 0.155, 0.31, 1., skin);
    m.ring(0., 1.68, 0., 0.171, 0.172, 0.16, 0.78, hat);

    for x in [-0.28, 0.28] {
        m.ring(x, 0.85, 0., 0.096, 0.121, 0.55, 1.05, coat);
        m.ring(x, 0.75, -0.016, 0.078, 0.097, 0.11, 1., dark);
    }
    for j in 0..4 {
        m.ring(
            0.,
            0.71 + j as f32 * 0.16,
            0.,
            0.303,
            0.222,
            0.139,
            1.014,
            coat,
        );
    }
    m.block(0., 1.075, -0.213, 0.017, 0.71, 0.014, dark);
    m.ring(
        0.,
        1.39,
        0.,
        0.217,
        0.227,
        0.125,
        0.95,
        if i % 3 == 0 { hat } else { dark },
    );
    m.block(0., 1.607, 0.091, 0.239, 0.221, 0.146, 0x422f2c);
    for x in [-0.062, 0.062] {
        m.block(x, 1.616, -0.145, 0.031, 0.023, 0.017, dark);
    }
    m.block(0., 1.579, -0.15, 0.043, 0.06, 0.04, skin);
    m.ring(0., 1.665, 0., 0.184, 0.186, 0.081, 1., hat);
    if i % 4 == 0 {
        m.ring(0., 1.84, 0., 0.065, 0.065, 0.077, 0.84, hat);
    }
    if i % 3 != 1 {
        m.ring(0., 0.794, 0.248, 0.235, 0.133, 0.5, 0.9, dark);
        m.block(0., 0.971, 0.362, 0.304, 0.212, 0.072, 0x39435a);
        m.block(0., 1.064, 0.405, 0.29, 0.015, 0.012, 0x151925);
        m.block(0., 1.186, 0.366, 0.073, 0.047, 0.012, hat);
    } else {
        m.block(0.268, 1.11, -0.22, 0.107, 0.186, 0.026, dark);
        m.block(0.268, 1.11, -0.201, 0.089, 0.161, 0.01, 0x9ccade);
    }
    m.mesh()
}
