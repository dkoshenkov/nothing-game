//! Расстояния в метрах. Ступени под ногами едут вместе с наблюдателем.
//! Смещение от ходьбы прибавляется к каждой ленте и к тоннелю.
mod walk;
use glam::Vec2;
use walk::Walk;

const SPEED: f64 = 0.75;
pub const SLOPE: f64 = std::f64::consts::FRAC_PI_6;
pub const TREAD: f64 = 0.4;
pub const STEPS_PER_SECTION: i32 = 12;
pub const PASSENGER_SECTIONS: i32 = 16;

pub fn section_length() -> f64 {
    TREAD * f64::from(STEPS_PER_SECTION) / SLOPE.cos()
}

#[derive(Default)]
pub struct Descent {
    elapsed: f64,
    pub look: Vec2,
    pub walk: Walk,
}

impl Descent {
    pub fn advance(&mut self, dt: f64, turn: Vec2) {
        self.elapsed += dt;
        self.look.x = (self.look.x + turn.x).rem_euclid(std::f32::consts::TAU);
        self.look.y = (self.look.y + turn.y).clamp(-0.88, 1.42);
    }

    pub fn turn_around(&mut self) {
        self.look.x = (self.look.x + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU);
        self.look.y = 0.;
    }

    pub fn walk(&mut self, dt: f64, movement: Vec2, ask: bool) {
        if ask {
            self.walk.ask(self.elapsed, self.look.x.cos());
        }
        let direction = if self.look.x.cos() < 0. { -1. } else { 1. };
        // Даже на низкой частоте кадров проверяем столкновения небольшими шагами.
        let mut remaining = dt.min(0.5);
        while remaining > 0. {
            let frame = remaining.min(0.05);
            remaining -= frame;
            self.walk
                .advance(self.elapsed - remaining, frame as f32, movement * direction);
        }
    }

    pub fn message(&self) -> &'static str {
        self.walk.message(self.elapsed)
    }

    pub fn center_view(&mut self) {
        self.look = Vec2::ZERO;
    }

    pub fn seconds(&self) -> u64 {
        self.elapsed as u64
    }

    pub fn depth(&self) -> f64 {
        (self.elapsed * SPEED + self.walk.distance) * SLOPE.sin()
    }

    // Остаток вычисляем в f64 до перевода в координаты Bevy. Даже через
    // несколько дней все модели будут находиться рядом с началом координат.
    pub fn step_offset(&self) -> f32 {
        self.walk.distance.rem_euclid(section_length()) as f32
    }

    pub fn tunnel_offset(&self) -> f32 {
        (self.elapsed * SPEED + self.walk.distance).rem_euclid(section_length()) as f32
    }

    // Люди повторяются только через полный круг из 16 секций.
    // Это не даёт одежде и лицам меняться при замыкании отдельной ленты.
    pub fn passengers_offset(&self) -> f32 {
        (self.elapsed * SPEED * 2. + self.walk.distance)
            .rem_euclid(section_length() * f64::from(PASSENGER_SECTIONS)) as f32
    }

    pub fn returning_offset(&self) -> f32 {
        (self.elapsed * SPEED * 2. + self.walk.distance).rem_euclid(section_length()) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn depth_measures_vertical_travel() {
        let mut ride = Descent::default();
        ride.advance(60., Vec2::ZERO);
        assert_eq!(ride.seconds(), 60);
        assert!((ride.depth() - 22.5).abs() < 1e-8);
    }
    #[test]
    fn sections_repeat_without_resetting_distance() {
        let mut ride = Descent::default();
        let period = section_length() / SPEED;
        ride.advance(0.25, Vec2::ZERO);
        let phase = ride.tunnel_offset();
        ride.advance(period * 100000., Vec2::ZERO);
        assert!((ride.tunnel_offset() - phase).abs() < 1e-5);
        assert!((ride.returning_offset() - 2. * phase).abs() < 1e-5);
        assert!(ride.depth() > 200000.);
    }
    #[test]
    fn looking_around_does_not_change_the_ride() {
        let mut ride = Descent::default();
        ride.advance(10., Vec2::splat(30.));
        ride.center_view();
        assert_eq!(ride.look, Vec2::ZERO);
        assert_eq!(ride.seconds(), 10);
    }
}

#[test]
fn full_turn_and_walking_change_the_view_and_depth() {
    let mut ride = Descent::default();
    ride.turn_around();
    assert!(ride.look.x.cos() < -0.999);
    ride.advance(0.05, Vec2::ZERO);
    ride.walk(0.05, Vec2::Y, false);
    assert!(ride.walk.distance < 0.);
    assert!(ride.depth() < 0.);
    ride.turn_around();
    assert!(ride.look.x.cos() > 0.999);
    ride.advance(0., Vec2::new(9. * std::f32::consts::PI, 0.));
    assert!(ride.look.x.cos() < -0.999);
}

#[test]
fn walking_backwards_and_turning_then_walking_forward_both_gain_height() {
    let mut backward = Descent::default();
    let mut uphill = Descent::default();
    uphill.turn_around();
    for _ in 0..10 {
        backward.advance(0.2, Vec2::ZERO);
        backward.walk(0.2, Vec2::NEG_Y, false);
        uphill.advance(0.2, Vec2::ZERO);
        uphill.walk(0.2, Vec2::Y, false);
    }
    assert!(uphill.depth() < -0.3);
    assert_eq!(uphill.depth(), backward.depth());
    assert!(uphill.look.x.cos() < -0.999);
}
