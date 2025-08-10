use std::hash::{Hash, Hasher};

use crate::{Simulation, SimulationState};
use rand::Rng;
use raylib::prelude::*;

#[derive(Debug, Clone)]
pub struct CatchGame {
    grid_size: i32,
    player_pos: i32,        // horizontal position
    object_pos: (i32, i32), // (x, y)
    caught: usize,
    missed: usize,
    success_target: usize,
    max_missed: usize,
    last_reward: f64,
}

impl Default for CatchGame {
    fn default() -> Self {
        let mut game = Self {
            grid_size: 10,
            player_pos: 5,
            object_pos: (0, 0),
            caught: 0,
            missed: 0,
            success_target: 10,
            max_missed: 10,
            last_reward: 0.0,
        };
        game.spawn_object();
        game
    }
}

impl CatchGame {
    fn spawn_object(&mut self) {
        self.object_pos = (rand::rng().random_range(0..self.grid_size), 0);
    }
}

impl Simulation for CatchGame {
    fn get_name(&self) -> String {
        "Catch the Falling Object".to_string()
    }

    fn get_description(&self) -> String {
        "Catch falling objects by moving the bucket left/right.".to_string()
    }

    fn get_state(&self) -> SimulationState {
        if self.caught >= self.success_target {
            SimulationState::TerminalSuccess
        } else if self.missed >= self.max_missed {
            SimulationState::TerminalFailure
        } else {
            SimulationState::Continue
        }
    }

    fn get_state_id(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.player_pos.hash(&mut hasher);
        self.object_pos.hash(&mut hasher);
        hasher.finish()
    }

    fn get_reward(&self) -> f64 {
        self.last_reward
    }

    fn update(&mut self) {
        self.last_reward = 0.0; // reset for each step
        self.object_pos.1 += 1;

        if self.object_pos.1 == self.grid_size {
            if self.object_pos.0 == self.player_pos {
                self.caught += 1;
                self.last_reward = 1.0;
            } else {
                self.missed += 1;
                self.last_reward = -1.0;
            }
            self.spawn_object();
        }
    }

    fn reset(&mut self) {
        self.player_pos = self.grid_size / 2;
        self.caught = 0;
        self.missed = 0;
        self.last_reward = 0.0;
        self.spawn_object();
    }

    fn get_action_count(&self) -> usize {
        3 // 0 = left, 1 = stay, 2 = right
    }

    fn run_action(&mut self, action: usize) {
        match action {
            0 => self.player_pos = (self.player_pos - 1).max(0),
            1 => {} // stay
            2 => self.player_pos = (self.player_pos + 1).min(self.grid_size - 1),
            _ => panic!("Invalid action"),
        }
    }

    fn draw(&self, d: &mut RaylibDrawHandle) {
        let size = 40;
        let margin = 20;

        for y in 0..self.grid_size {
            for x in 0..self.grid_size {
                let screen_x = margin + x * size;
                let screen_y = margin + y * size;

                d.draw_rectangle_lines(screen_x, screen_y, size, size, Color::DARKGRAY);

                if (x, y) == self.object_pos {
                    d.draw_circle(screen_x + size / 2, screen_y + size / 2, 15.0, Color::GREEN);
                }

                if y == self.grid_size - 1 && x == self.player_pos {
                    d.draw_rectangle(screen_x + 5, screen_y + 10, size - 10, 20, Color::BLUE);
                }
            }
        }
    }

    fn draw_ui(&mut self, ui: &imgui::Ui) {
        ui.text(format!("Caught: {}", self.caught));
        ui.text(format!("Missed: {}", self.missed));
        ui.slider("Grid Size", 5, 20, &mut self.grid_size);
        ui.slider("Success Target", 1, 50, &mut self.success_target);
        ui.slider("Max Missed", 1, 50, &mut self.max_missed);
    }
}
