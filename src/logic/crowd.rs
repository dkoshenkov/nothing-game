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
    pub fn present(&self, t: f32) -> bool {
        t >= self.start
    }
    pub fn position(&self, t: f32) -> Vec3 {
        let mut p = self.pos;
        if self.start > 0. && self.pos.z.abs() <= 20. {
            p.x += (7.6 - p.x) * (1. - (t - self.start) / 4.).clamp(0., 1.);
        }
        p
    }
}
pub fn passengers() -> Vec<Passenger> {
    let mut all = Vec::new();
    for id in 0..4400 {
        let row = id / 11;
        let col = id % 11;
        let other = row >= 200;
        let z = (row % 200) as f32 * 0.733 - 73.2 + rnd(id + 10) * 0.22;
        if z.abs() > 59. || (other && col > 4) {
            continue;
        }
        let x = 1.09 + col as f32 * 0.619 + rnd(id + 72) * 0.16;
        if !other && (z.abs() < 1.2 && x < 2.65 || (z + 2.).abs() < 1.65 && x < 1.6) {
            continue;
        }
        let x = if other { -8. - x } else { x };
        let angle = (if other { -1.57 } else { 1.57 }) + (rnd(id + 22) - 0.5) * 2.65;
        let pos = Vec3::new(x, 0., z);
        let start = if other || rnd(id + 334) < 0.78 {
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
pub fn wave(t: f32) -> f32 {
    (1. - (t % 30. - 18.).abs() / 1.7).max(0.)
}
