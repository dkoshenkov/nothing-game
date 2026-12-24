use super::crowd::{Passenger, wave};
use crate::platform;
use glam::{Quat, Vec2, Vec3};

#[derive(Default)]
pub struct Motion {
    pub movement: Vec2,
    pub look: Vec2,
    pub drag: Vec2,
    pub zoom: bool,
}

#[derive(Default)]
pub struct Player {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: bool,
    pub distance: f32,
    pub walking: bool,
}

impl Player {
    pub(super) fn spawn(&mut self) {
        self.position = Vec3::new(0.88, 0., 0.);
        self.yaw = 0.055;
        self.pitch = 0.062;
        self.zoom = false;
        self.walking = false;
    }

    pub(super) fn advance(
        &mut self,
        input: Motion,
        passengers: &[Passenger],
        seconds: f32,
        dt: f32,
    ) {
        const TURN_RATE: f32 = 1.6;
        let turn = input.look * dt * TURN_RATE - input.drag;
        self.yaw += turn.x;
        self.pitch = (self.pitch + turn.y).clamp(-1.28, 1.18);
        self.zoom = input.zoom;

        // W направлена вдоль -Z. Поворачиваем шаг вокруг вертикали Y.
        // Наклон головы (pitch) не должен поднимать игрока над платформой.
        let local_step = Vec3::new(input.movement.x, 0., input.movement.y).normalize_or_zero();
        let direction = Quat::from_rotation_y(self.yaw) * local_step;
        self.walking = direction != Vec3::ZERO;
        let mut next = self.position + direction * dt * 2.15 / (1. + seconds / 85.);
        next.x -= wave(seconds) * dt * 0.32;
        avoid_passengers(&mut next, passengers, seconds);
        platform::keep_on_platform(&mut next);
        self.distance += self.position.distance(next);
        self.position = next;
    }
}

fn avoid_passengers(position: &mut Vec3, passengers: &[Passenger], seconds: f32) {
    const PERSONAL_SPACE: f32 = 0.435;
    for passenger in passengers {
        if !passenger.present(seconds) || (passenger.pos.z - position.z).abs() > 1. {
            continue;
        }
        let offset = *position - passenger.position(seconds);
        let overlap = PERSONAL_SPACE - offset.length();
        if overlap > 0. {
            *position += offset.normalize_or_zero() * overlap * 0.64;
        }
    }
}
