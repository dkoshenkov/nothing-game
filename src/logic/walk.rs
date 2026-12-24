//! Координаты относительно центральной ленты. Положительное расстояние — вниз.
//! Позиции для столкновений и отрисовки берутся из одного списка.
use super::{PASSENGER_SECTIONS, STEPS_PER_SECTION, section_length};
use glam::Vec2;
use std::hash::{BuildHasher, RandomState};

const SIDE: f32 = 0.30;
const WIDTH: f32 = 0.54;
const CLEARANCE: f32 = 0.76;
const REACH: f32 = 3.0;
const CYCLE: i32 = PASSENGER_SECTIONS * STEPS_PER_SECTION;

pub struct Neighbor {
    pub step: i32,
    pub x: f32,
    target: f32,
    retry_after: f64,
    // В паре один человек иногда сам проходит вперёд на две свободные ступени.
    move_at: Option<f64>,
    extra: f32,
}

impl Neighbor {
    fn new(step: i32, x: f32) -> Self {
        Self {
            step,
            x,
            target: x,
            retry_after: 0.,
            move_at: None,
            extra: 0.,
        }
    }
    fn update(&mut self, now: f64, dt: f32) {
        self.x += (self.target - self.x).clamp(-dt, dt);
        if self.move_at.is_some_and(|start| now >= start) {
            self.extra = (self.extra + dt * 0.92).min(2. * spacing());
        }
    }
}

fn spacing() -> f32 {
    (section_length() / f64::from(STEPS_PER_SECTION)) as f32
}

pub struct Walk {
    pub neighbors: Vec<Neighbor>,
    pub x: f32,
    pub distance: f64,
    notice: &'static str,
    until: f64,
    blocked: bool,
}

impl Default for Walk {
    fn default() -> Self {
        let mut neighbors = Vec::new();
        for step in (-CYCLE / 2..CYCLE / 2).step_by(2) {
            if (-2..=4).contains(&step) {
                continue;
            }
            // У игрока за спиной оставляем левую сторону для первых шагов вверх.
            if step == -4 || step == -6 {
                neighbors.push(Neighbor::new(step, SIDE));
                continue;
            }
            match step.rem_euclid(16) {
                12 => {
                    neighbors.push(Neighbor::new(step, -SIDE));
                    neighbors.push(Neighbor::new(step, SIDE));
                }
                14 => {} // свободное место перед парой
                6 | 10 => neighbors.push(Neighbor::new(step, 0.04)),
                _ => neighbors.push(Neighbor::new(step, SIDE)),
            }
        }
        Self {
            neighbors,
            x: 0.,
            distance: 0.,
            notice: "",
            until: 0.,
            blocked: false,
        }
    }
}

impl Walk {
    pub fn relative(&self, person: &Neighbor) -> f32 {
        let length = section_length() * f64::from(PASSENGER_SECTIONS);
        let location = f64::from(person.step) * section_length() / f64::from(STEPS_PER_SECTION)
            + f64::from(person.extra);
        ((location - self.distance + length / 2.).rem_euclid(length) - length / 2.) as f32
    }

    pub fn message(&self, now: f64) -> &'static str {
        if now < self.until {
            self.notice
        } else if self.blocked {
            "Проход занят. Можно попросить уступить."
        } else {
            ""
        }
    }

    pub fn ask(&mut self, now: f64, facing: f32) {
        // Выбор заново для каждой просьбы, без привязки к ступени.
        let roll = RandomState::new().hash_one(now.to_bits());
        self.respond(now, facing, roll.is_multiple_of(3));
    }

    fn respond(&mut self, now: f64, facing: f32, decline: bool) {
        self.until = now + 2.6;
        if facing.abs() < 0.45 {
            self.notice = "Посмотрите вдоль своей ленты.";
            return;
        }
        let direction = facing.signum();
        // Ближайший человек, мешающий пройти в выбранном направлении.
        let target = self
            .neighbors
            .iter()
            .enumerate()
            .map(|(i, p)| (i, self.relative(p) * direction))
            .filter(|&(i, d)| d > 0.3 && d <= REACH && (self.neighbors[i].x - self.x).abs() < WIDTH)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((index, d)) = target else {
            self.notice = "Впереди свободно.";
            return;
        };
        let person = &self.neighbors[index];
        let side = if person.x.abs() > 0.22 {
            -person.x.signum() * SIDE
        } else if self.x > 0.12 {
            -SIDE
        } else {
            SIDE
        };
        // Учитываем и занятые места, и тех, кто уже начал перестраиваться.
        let occupied = self.neighbors.iter().enumerate().any(|(i, other)| {
            i != index
                && (self.relative(other) * direction - d).abs() < CLEARANCE
                && ((other.x - side).abs() < WIDTH || (other.target - side).abs() < WIDTH)
        });
        let person = &mut self.neighbors[index];
        if occupied {
            self.notice = "«Здесь некуда отойти»";
        } else if person.x.abs() >= 0.28 && self.x.abs() < 0.13 {
            self.notice = if person.x * direction > 0. {
                "Можно пройти слева."
            } else {
                "Можно пройти справа."
            };
        } else if person.retry_after > now {
            self.notice = "«Я пока постою здесь»";
        } else if (person.target - person.x).abs() > 0.01 {
            self.notice = "Пассажир отходит…";
        } else if decline {
            person.retry_after = now + 6.;
            self.notice = "«Нет, извините»";
        } else {
            person.target = side;
            self.notice = if side * direction > 0. {
                "«Конечно, проходите слева»"
            } else {
                "«Проходите справа»"
            };
        }
    }

    pub fn advance(&mut self, now: f64, dt: f32, input: Vec2) {
        // Решение пройти дальше не зависит от кнопки просьбы.
        for i in 0..self.neighbors.len() {
            let p = &self.neighbors[i];
            if p.step.rem_euclid(16) == 12 && p.x < 0. && p.move_at.is_none() {
                let d = self.relative(p);
                if (0.7..1.7).contains(&d) || (-2.8..-0.7).contains(&d) {
                    self.neighbors[i].move_at = Some(now + 6.);
                }
            }
        }
        for i in 0..self.neighbors.len() {
            let p = &self.neighbors[i];
            if p.move_at.is_some_and(|t| t <= now) && p.extra < 2. * spacing() {
                let next = self.relative(p) + (2. * spacing() - p.extra).min(dt * 0.92);
                let player_in_way = next.abs() < CLEARANCE && (p.x - self.x).abs() < WIDTH;
                let neighbor_in_way = self.neighbors.iter().enumerate().any(|(j, other)| {
                    i != j
                        && (self.relative(other) - next).abs() < CLEARANCE
                        && (other.x - p.x).abs() < WIDTH
                });
                if player_in_way || neighbor_in_way {
                    continue;
                }
            }
            self.neighbors[i].update(now, dt);
        }
        let mut x = (self.x + input.x * dt * 1.1).clamp(-SIDE, SIDE);
        let speed = if input.y > 0. { 1.25 } else { 1.1 };
        let mut travel = input.y * speed * dt;
        self.blocked = false;
        for p in &self.neighbors {
            let d = self.relative(p);
            if d.abs() < CLEARANCE - 0.0001 && (p.x - x).abs() < WIDTH {
                x = self.x;
            }
        }
        // При прямом ходе держимся свободной стороны, если она есть.
        if travel != 0. && input.x == 0. {
            let nearby = |p: &Neighbor| self.relative(p) * travel.signum();
            for p in &self.neighbors {
                if (0.0..1.35).contains(&nearby(p)) && p.x.abs() >= 0.28 {
                    let goal = -p.x.signum() * SIDE;
                    let shift = self.x + (goal - self.x).clamp(-1.6 * dt, 1.6 * dt);
                    if self.neighbors.iter().all(|other| {
                        self.relative(other).abs() >= CLEARANCE || (other.x - shift).abs() >= WIDTH
                    }) {
                        x = shift;
                    }
                    break;
                }
            }
        }
        for p in &self.neighbors {
            let d = self.relative(p);
            if (p.x - x).abs() < WIDTH && d * travel > 0. && d.abs() < CLEARANCE + travel.abs() {
                travel = travel.signum() * (d.abs() - CLEARANCE).max(0.);
                self.blocked = true;
            }
        }
        self.x = x;
        self.distance += f64::from(travel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cannot_walk_through_someone_then_pass_after_asking() {
        let mut walk = Walk::default();
        for n in 0..60 {
            walk.advance(n as f64 * 0.05, 0.05, Vec2::Y);
        }
        assert!(walk.blocked);
        assert!((walk.distance as f32 - (6. * spacing() - CLEARANCE)).abs() < 0.001);
        walk.respond(3., 1., false);
        assert!(walk.message(3.).contains("слева"));
        for n in 0..60 {
            walk.advance(3. + n as f64 * 0.05, 0.05, Vec2::Y);
        }
        assert!(walk.distance > 3.7);
        assert!(walk.blocked);
        walk.respond(6., 1., true);
        assert!(walk.message(6.).contains("Нет"));
        walk.respond(6.1, 1., false);
        assert!(walk.message(6.1).contains("постою"));
        assert_eq!(
            walk.neighbors.iter().find(|p| p.step == 10).unwrap().target,
            0.04
        );
    }

    #[test]
    fn first_person_can_decline_more_than_once_then_move() {
        let mut walk = Walk::default();
        for now in [1., 7.] {
            walk.respond(now, 1., true);
            assert!(walk.message(now).contains("Нет"));
            walk.respond(now + 1., 1., false);
            assert!(walk.message(now + 1.).contains("постою"));
            let person = walk.neighbors.iter().find(|p| p.step == 6).unwrap();
            assert_eq!(person.x, person.target);
        }
        walk.respond(13., 1., false);
        assert!(walk.message(13.).contains("слева"));
    }

    #[test]
    fn occupied_step_is_not_a_refusal() {
        let mut walk = Walk {
            distance: 11. * f64::from(spacing()) - 0.5,
            ..Default::default()
        };
        walk.ask(1., 1.);
        assert!(walk.message(1.).contains("некуда"));
        assert!(
            walk.neighbors
                .iter()
                .filter(|p| p.step == 12)
                .all(|p| p.target == p.x)
        );
        walk.advance(1., 0.05, Vec2::ZERO);
        for n in 0..30 {
            walk.advance(8. + n as f64 * 0.05, 0.05, Vec2::ZERO);
        }
        let mut pair = walk.neighbors.iter().filter(|p| p.step == 12);
        assert!(
            (walk.relative(pair.next().unwrap()) - walk.relative(pair.next().unwrap())).abs()
                > CLEARANCE
        );
    }

    #[test]
    fn passenger_does_not_move_into_player() {
        let mut walk = Walk {
            distance: 14. * f64::from(spacing()),
            x: -SIDE,
            ..Default::default()
        };
        walk.advance(0., 0.05, Vec2::ZERO);
        for n in 0..60 {
            walk.advance(7. + n as f64 * 0.05, 0.05, Vec2::ZERO);
        }
        assert!(
            walk.neighbors
                .iter()
                .all(|p| walk.relative(p).abs() >= CLEARANCE || (p.x - walk.x).abs() >= WIDTH)
        );
    }

    #[test]
    fn looking_back_addresses_people_uphill() {
        let mut walk = Walk::default();
        walk.ask(0., -1.);
        assert!(walk.message(0.).contains("справа"));
        assert_eq!(
            walk.neighbors.iter().find(|p| p.step == 6).unwrap().target,
            0.04
        );
    }
}

#[test]
fn continuous_walking_and_asking_never_crosses_a_passenger() {
    let mut walk = Walk::default();
    for frame in 0..4000 {
        let now = frame as f64 * 0.05;
        if frame % 40 == 0 && walk.blocked {
            walk.respond(now, 1., frame % 160 == 0);
        }
        walk.advance(now, 0.05, Vec2::Y);
        for p in &walk.neighbors {
            assert!(
                walk.relative(p).abs() >= CLEARANCE - 0.001
                    || (walk.x - p.x).abs() >= WIDTH - 0.001,
                "at {now}: step {}, offset {}, x {} player {}",
                p.step,
                walk.relative(p),
                p.x,
                walk.x
            );
        }
    }
    assert!(walk.distance > 30., "stalled at {}", walk.distance);
}
