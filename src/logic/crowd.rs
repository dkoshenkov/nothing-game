use crate::platform::OPPOSITE_EDGE;
use glam::Vec3;

pub fn rnd(i: usize) -> f32 {
    let mut n = (i as u32).wrapping_mul(2654435761);
    n ^= n >> 16;
    n = n.wrapping_mul(2246822519);
    (n >> 8) as f32 / 16777216.
}

pub struct Passenger {
    pub id: usize,
    pub pos: Vec3,
    pub angle: f32,
    pub start: f32,
}

impl Passenger {
    pub fn present(&self, seconds: f32) -> bool {
        seconds >= self.start
    }

    pub fn position(&self, seconds: f32) -> Vec3 {
        let mut position = self.pos;
        if self.start > 0. && self.pos.z.abs() <= 20. {
            position.x += (7.6 - position.x) * (1. - (seconds - self.start) / 4.).clamp(0., 1.);
        }
        position
    }
}
pub(super) fn passengers() -> Vec<Passenger> {
    let mut all = Vec::new();
    const PER_ROW: usize = 11;
    const ROWS_PER_PLATFORM: usize = 200;
    for id in 0..2 * ROWS_PER_PLATFORM * PER_ROW {
        let row = id / PER_ROW;
        let column = id % PER_ROW;
        let opposite = row >= ROWS_PER_PLATFORM;
        let z = (row % ROWS_PER_PLATFORM) as f32 * 0.733 - 73.2 + rnd(id + 10) * 0.22;
        if z.abs() > 59. || (opposite && column > 4) {
            continue;
        }
        let x = 1.09 + column as f32 * 0.619 + rnd(id + 72) * 0.16;
        if !opposite && (z.abs() < 1.2 && x < 2.65 || (z + 2.).abs() < 1.65 && x < 1.6) {
            continue;
        }
        let x = if opposite { OPPOSITE_EDGE - x } else { x };
        let angle = (if opposite { -1.57 } else { 1.57 }) + (rnd(id + 22) - 0.5) * 2.65;
        let pos = Vec3::new(x, 0., z);
        let start = if opposite || rnd(id + 334) < 0.78 {
            0.
        } else {
            30. * (1. + (rnd(id + 123) * 6.).floor())
        };

        all.push(Passenger {
            id,
            pos,
            angle,
            start,
        });
    }
    all
}

pub fn wave(seconds: f32) -> f32 {
    (1. - (seconds % 30. - 18.).abs() / 1.7).max(0.)
}
