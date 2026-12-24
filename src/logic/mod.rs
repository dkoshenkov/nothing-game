//! Правила игры. Один вызов tick обрабатывает один кадр ввода.
mod crowd;
mod events;
mod player;
#[cfg(test)]
mod tests;

pub use crowd::{Passenger, rnd, wave};
pub use player::{Motion, Player};

#[derive(Default)]
pub struct Controls {
    pub start: bool,
    pub back: bool,
    pub reset: bool,
    pub phone: bool,
    pub awards: bool,
    pub motion: Motion,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Panel {
    Phone,
    Awards,
}

pub struct Game {
    elapsed: f64,
    active: bool,
    panel: Option<Panel>,
    player: Player,
    passengers: Vec<Passenger>,
}

impl Game {
    pub fn new(elapsed: f64) -> Self {
        Self {
            elapsed,
            active: false,
            panel: None,
            player: Player::default(),
            passengers: crowd::passengers(),
        }
    }

    pub fn seconds(&self) -> u32 {
        self.elapsed as u32
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed as f32
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn panel(&self) -> Option<Panel> {
        self.panel
    }

    pub fn player(&self) -> &Player {
        &self.player
    }

    pub fn passengers(&self) -> &[Passenger] {
        &self.passengers
    }

    fn toggle(&mut self, panel: Panel) {
        self.panel = (self.panel != Some(panel)).then_some(panel);
    }

    pub fn tick(&mut self, controls: Controls, delta: f64) {
        if controls.back {
            if self.panel.is_some() {
                self.panel = None;
            } else {
                self.active = false;
            }
        }
        if controls.awards {
            self.toggle(Panel::Awards);
        }
        if !self.active {
            if controls.reset {
                self.elapsed = 0.;
            }
            if controls.start {
                self.active = true;
                self.panel = None;
                self.player.spawn();
            }
            return;
        }
        self.elapsed += delta;
        if controls.phone {
            self.toggle(Panel::Phone);
        }
        if self.panel.is_some() {
            self.player.walking = false;
            return;
        }
        // После долгого кадра часы идут как обычно, но игрок не перепрыгивает через толпу.
        self.player.advance(
            controls.motion,
            &self.passengers,
            self.elapsed as f32,
            delta.min(0.08) as f32,
        );
    }
}
