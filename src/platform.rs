//! Метры. X идёт от путей к ограде, Y вверх, Z вдоль платформы.
//! У нашей платформы край на X = 0, у встречной — на X = -8.
use glam::Vec3;

pub const OPPOSITE_EDGE: f32 = -8.;
pub const WIDTH: f32 = 8.;
pub const SAFETY_LINE: f32 = 0.59;
pub const FENCE: f32 = 7.88;
pub const POST_ROWS: [f32; 2] = [2.95, 6.85];

const FIRST_POST_Z: f32 = 1.;
const POST_SPACING: f32 = 6.;

pub fn post_z(index: i32) -> f32 {
    FIRST_POST_Z + POST_SPACING * index as f32
}

pub fn keep_on_platform(pos: &mut Vec3) {
    // Игрок может ходить по центральной части платформы.
    pos.x = pos.x.clamp(SAFETY_LINE + 0.19, FENCE - 0.35);
    pos.z = pos.z.clamp(-16., 16.);
    // Опоры повторяются через 6 м. Найдём ближайшую поперечную балку.
    let nearest = ((pos.z - FIRST_POST_Z) / POST_SPACING).round() as i32;
    for x in POST_ROWS {
        let offset = *pos - Vec3::new(x, 0., post_z(nearest));
        const CLEARANCE: f32 = 0.46;
        if offset.length() < CLEARANCE {
            *pos += offset.normalize_or_zero() * (CLEARANCE - offset.length());
        }
    }
}
