mod crowd;
use crowd::Passenger;
pub use crowd::{rnd, wave};
use glam::{Quat, Vec2, Vec3};
#[derive(Default)]
pub struct Controls {
    pub start: bool,
    pub back: bool,
    pub reset: bool,
    pub phone: bool,
    pub awards: bool,
    pub zoom: bool,
    pub movement: Vec2,
    pub look: Vec2,
    pub drag: Vec2,
}
#[derive(Default)]
pub struct Game {
    pub elapsed: f64,
    pub active: bool,
    pub phone: bool,
    pub awards: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: bool,
    pub steps: f32,

    pub pos: Vec3,
    pub passengers: Vec<Passenger>,
    pub walking: bool,
}
impl Game {
    pub fn new(elapsed: f64) -> Self {
        Self {
            elapsed,
            passengers: crowd::passengers(),
            ..Self::default()
        }
    }
    pub fn seconds(&self) -> u32 {
        self.elapsed as u32
    }
    pub fn tick(&mut self, c: Controls, delta: f64) {
        let dt = delta.min(0.08) as f32;
        if c.back {
            if self.phone || self.awards {
                self.phone = false;
                self.awards = false;
            } else {
                self.active = false;
            }
        }
        if c.awards {
            self.awards = !self.awards;
            self.phone = false;
        }
        if !self.active {
            if c.reset {
                self.elapsed = 0.;
            }
            if c.start {
                self.active = true;
                self.awards = false;
                self.pos = Vec3::new(0.88, 0., 0.);
                self.yaw = 0.055;
                self.pitch = 0.062;
                self.zoom = false;
                self.walking = false;
            }
            return;
        }
        self.elapsed += delta;
        if c.phone {
            self.phone = !self.phone;
            self.awards = false;
        }
        if self.phone || self.awards {
            self.walking = false;
            return;
        }
        self.yaw += c.look.x * dt * 1.6 - c.drag.x;
        self.pitch = (self.pitch + c.look.y * dt * 1.6 - c.drag.y).clamp(-1.28, 1.18);
        self.zoom = c.zoom;
        let walk = Quat::from_rotation_y(self.yaw)
            * Vec3::new(c.movement.x, 0., c.movement.y).normalize_or_zero();
        self.walking = walk != Vec3::ZERO;
        let sec = self.elapsed as f32;
        let mut pos = self.pos;
        pos += walk * dt * 2.15 / (1. + sec / 85.);
        if wave(sec) > 0. {
            pos.x -= wave(sec) * dt * 0.32;
        }

        for a in &self.passengers {
            if !a.present(sec) || (a.pos.z - pos.z).abs() > 1. {
                continue;
            }
            let diff = pos - a.position(sec);
            let d = diff.length();
            if d < 0.435 {
                pos += diff.normalize_or_zero() * (0.435 - d) * 0.64;
            }
        }
        pos.x = pos.x.clamp(0.78, 7.53);
        pos.z = pos.z.clamp(-16., 16.);
        for x in [2.95, 6.85] {
            let d = Vec2::new(pos.x - x, (pos.z - 1. + 3.).rem_euclid(6.) - 3.);
            if d.length() < 0.46 {
                let a = d.normalize_or_zero() * (0.46 - d.length());
                pos.x += a.x;
                pos.z += a.y;
            }
        }

        self.steps += self.pos.distance(pos);
        self.pos = pos;
    }
    pub fn message(&self) -> &'static str {
        let s = self.seconds();
        match s % 30 {
            0..=4 if s >= 30 => "От турникетов ещё толпа идёт. Подвиньтесь, пожалуйста.",
            5..=10 => [
                "Сегодня ещё свободно.",
                "Извините, а метро давно не было?",
                "Я уже в метро. Через пятнадцать минут буду.",
                "Рюкзак снимите!",
                "На Рязанке вообще никто не войдёт.",
                "Надо было через Котельники ехать.",
            ][(s as usize / 30) % 6],
            16..=19 => "ЕДЕТ!",
            20..=23 => "…Показалось.",
            25..=29 => [
                "Следующий пустой будет, я отвечаю.",
                "Для вашего удобства интервал движения увеличен.",
                "Уважаемые пассажиры! Не теряйте надежду.",
            ][(s as usize / 30) % 3],
            _ => "",
        }
    }
    pub fn chat(&self) -> &'static str {
        match self.seconds() {
            0..=30 => "Начальник   Ты где?",
            31..=120 => "Вы   Уже в метро!",
            121..=300 => "Начальник   Ты всё ещё там?",
            _ => "Начальник   Ты же на удалёнке.",
        }
    }
    pub fn population(&self) -> u64 {
        1847 + u64::from(self.seconds() / 30) * 251
    }
    pub fn space(&self) -> u64 {
        1200 / (u64::from(self.seconds()) + 1)
    }
    pub fn time_of_day(&self) -> u32 {
        (29820 + self.seconds() % 86400) % 86400
    }
    pub fn achievements(&self) -> impl Iterator<Item = (u32, &'static str, bool)> {
        [
            (1, "Москвич"),
            (18, "А вдруг?"),
            (60, "Сегодня свободно"),
            (180, "Свой среди чужих"),
            (600, "Я уже в метро"),
            (3600, "Местный житель"),
        ]
        .into_iter()
        .map(|(n, title)| (n, title, self.seconds() >= n))
    }
}
#[cfg(test)]
mod tests;
