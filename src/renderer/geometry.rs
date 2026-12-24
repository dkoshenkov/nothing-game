//! Собираем один Mesh из простых фигур. Снаружи все координаты в метрах.
//! Только здесь переводим точки Vec3 в формат буферов Bevy.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::mesh::{Indices, PrimitiveTopology},
};

#[derive(Default)]
pub(super) struct Model {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Model {
    // Четыре угла в порядке обхода. Диагональ 0—2 делит грань на два треугольника.
    pub(super) fn face(&mut self, corners: [Vec3; 4], rgb: u32, brightness: f32) {
        self.lit_face(corners, rgb, [brightness; 4]);
    }

    pub(super) fn lit_face(&mut self, corners: [Vec3; 4], rgb: u32, light: [f32; 4]) {
        let first = self.positions.len() as u32;
        let [_, red, green, blue] = rgb.to_be_bytes();
        let base = Color::srgb_u8(red, green, blue).to_linear();
        self.positions.extend(corners.map(|point| point.to_array()));
        self.colors
            .extend(light.map(|k| [base.red * k, base.green * k, base.blue * k, 1.]));
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|index| first + index));
    }

    /// Прямоугольный блок. Размеры по X, Y, Z — ширина, высота, глубина.
    pub(super) fn block(&mut self, center: Vec3, size: Vec3, color: u32) {
        let half = size / 2.;
        let Vec3 {
            x: left,
            y: bottom,
            z: back,
        } = center - half;
        let Vec3 {
            x: right,
            y: top,
            z: front,
        } = center + half;

        let front_left = vec3(left, bottom, front);
        let front_right = vec3(right, bottom, front);
        let back_left = vec3(left, bottom, back);
        let back_right = vec3(right, bottom, back);
        let upper = |corner: Vec3| corner.with_y(top);

        // Яркость каждой стороны задаёт постоянное освещение без источников света.
        let mut side = |a, b, light| self.face([a, b, upper(b), upper(a)], color, light);
        side(front_left, front_right, 0.86);
        side(back_right, back_left, 0.64);
        side(back_left, front_left, 1.14);
        side(front_right, back_right, 0.58);
        self.face(
            [front_left, front_right, back_right, back_left].map(upper),
            color,
            1.45,
        );
        self.face(
            [back_left, back_right, front_right, front_left],
            color,
            0.48,
        );
    }

    /// Восьмигранная фигура. radii задаёт радиусы основания по X и Z.
    /// При top_scale < 1 верх уже основания, например у основания светильника.
    pub(super) fn column(
        &mut self,
        base: Vec3,
        radii: Vec2,
        height: f32,
        top_scale: f32,
        color: u32,
    ) {
        const LIGHT: [f32; 8] = [0.58, 0.72, 0.95, 1.13, 0.92, 0.67, 0.59, 0.48];
        let top = base + Vec3::Y * height;
        let rim = |index: usize, center: Vec3, scale: f32| {
            let angle = (index as f32 + 0.5) * std::f32::consts::FRAC_PI_4;
            center
                + vec3(
                    angle.cos() * radii.x * scale,
                    0.,
                    angle.sin() * radii.y * scale,
                )
        };
        for (index, light) in LIGHT.into_iter().enumerate() {
            let lower = rim(index, base, 1.);
            let lower_next = rim(index + 1, base, 1.);
            let upper = rim(index, top, top_scale);
            let upper_next = rim(index + 1, top, top_scale);
            self.face([lower, lower_next, upper_next, upper], color, light);
            // Замыкаем верх треугольником, повторив его центральную точку.
            self.face([top, upper, upper_next, top], color, 1.25);
        }
    }

    pub(super) fn mesh(self) -> Mesh {
        let count = self.positions.len();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y.to_array(); count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

#[test]
fn block_uses_center_and_full_dimensions() {
    let mut model = Model::default();
    model.block(vec3(5., 6., 7.), vec3(2., 4., 6.), 0xffffff);
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for point in &model.positions {
        min = min.min(Vec3::from(*point));
        max = max.max(Vec3::from(*point));
    }
    assert_eq!(min, vec3(4., 4., 4.));
    assert_eq!(max, vec3(6., 8., 10.));
    assert_eq!(model.positions.len(), 6 * 4);
    assert_eq!(model.indices.len(), 6 * 2 * 3);
}
