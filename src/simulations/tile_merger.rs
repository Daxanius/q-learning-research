use crate::{Simulation, SimulationState};
use rand::{prelude::*, rng};
use raylib::prelude::*;

#[derive(Debug, Clone)]
pub struct TileMergeGame {
    grid: [[u32; 4]; 4],
    score: u32,
    target_tile: u32,
    last_reward: f64,
}

impl Default for TileMergeGame {
    fn default() -> Self {
        let mut game = Self {
            grid: [[0; 4]; 4],
            score: 0,
            target_tile: 2048,
            last_reward: 0.0,
        };
        game.spawn_tile();
        game.spawn_tile();
        game
    }
}

impl TileMergeGame {
    fn spawn_tile(&mut self) {
        let mut empty = vec![];
        for row in 0..4 {
            for col in 0..4 {
                if self.grid[row][col] == 0 {
                    empty.push((row, col));
                }
            }
        }

        if let Some(&(r, c)) = empty.choose(&mut rng()) {
            self.grid[r][c] = if rand::random::<f32>() < 0.9 { 2 } else { 4 };
        }
    }

    fn slide_and_merge_line(line: &mut [u32; 4]) -> u32 {
        let mut reward = 0;
        let mut new = [0u32; 4];
        let mut index = 0;

        let mut skip = false;
        for i in 0..4 {
            if line[i] == 0 {
                continue;
            }

            if !skip && i < 3 && line[i] == line[i + 1] && line[i] != 0 {
                new[index] = line[i] * 2;
                reward += new[index];
                skip = true;
            } else if skip {
                skip = false;
                continue;
            } else {
                new[index] = line[i];
            }

            index += 1;
        }

        *line = new;
        reward
    }

    #[allow(clippy::cast_lossless)]
    fn move_left(&mut self) -> bool {
        let mut moved = false;
        let mut reward = 0;
        for row in 0..4 {
            let mut line = self.grid[row];
            let old = line;
            reward += Self::slide_and_merge_line(&mut line);
            if line != old {
                moved = true;
                self.grid[row] = line;
            }
        }
        self.last_reward = reward as f64;
        self.score += reward;
        moved
    }

    fn move_right(&mut self) -> bool {
        let mut moved = false;
        let mut reward = 0;
        for row in 0..4 {
            let mut line = self.grid[row];
            line.reverse();
            reward += Self::slide_and_merge_line(&mut line);
            line.reverse();
            if line != self.grid[row] {
                moved = true;
                self.grid[row] = line;
            }
        }
        self.last_reward = f64::from(reward);
        self.score += reward;
        moved
    }

    fn move_up(&mut self) -> bool {
        let mut moved = false;
        let mut reward = 0;
        for col in 0..4 {
            let mut line = [
                self.grid[0][col],
                self.grid[1][col],
                self.grid[2][col],
                self.grid[3][col],
            ];
            let old = line;
            reward += Self::slide_and_merge_line(&mut line);
            for (i, &val) in line.iter().enumerate() {
                self.grid[i][col] = val;
            }
            if line != old {
                moved = true;
            }
        }
        self.last_reward = f64::from(reward);
        self.score += reward;
        moved
    }

    fn move_down(&mut self) -> bool {
        let mut moved = false;
        let mut reward = 0;
        for col in 0..4 {
            let mut line = [
                self.grid[3][col],
                self.grid[2][col],
                self.grid[1][col],
                self.grid[0][col],
            ];
            let old = line;
            reward += Self::slide_and_merge_line(&mut line);
            for (i, &val) in line.iter().enumerate() {
                self.grid[3 - i][col] = val;
            }
            if line != old {
                moved = true;
            }
        }
        self.last_reward = f64::from(reward);
        self.score += reward;
        moved
    }

    fn has_moves(&self) -> bool {
        for row in 0..4 {
            for col in 0..4 {
                let val = self.grid[row][col];
                if val == 0 {
                    return true;
                }
                if col < 3 && self.grid[row][col + 1] == val {
                    return true;
                }
                if row < 3 && self.grid[row + 1][col] == val {
                    return true;
                }
            }
        }
        false
    }
}

impl Simulation for TileMergeGame {
    fn get_name(&self) -> String {
        "2048 Tile Merge".to_string()
    }

    fn get_description(&self) -> String {
        "Slide tiles to combine them into bigger ones. Get to the target tile to win.".to_string()
    }

    fn get_state(&self) -> SimulationState {
        for row in 0..4 {
            for col in 0..4 {
                if self.grid[row][col] >= self.target_tile {
                    return SimulationState::TerminalSuccess;
                }
            }
        }
        if self.has_moves() {
            SimulationState::Continue
        } else {
            SimulationState::TerminalFailure
        }
    }

    fn get_state_id(&self) -> u64 {
        let mut hash = 0u64;
        for row in &self.grid {
            for &val in row {
                hash = hash.wrapping_mul(31).wrapping_add(u64::from(val));
            }
        }
        hash
    }

    fn get_reward(&self) -> f64 {
        self.last_reward
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn update(&mut self) {}

    fn get_action_count(&self) -> usize {
        4 // up, down, left, right
    }

    fn run_action(&mut self, action: usize) {
        let moved = match action {
            0 => self.move_up(),
            1 => self.move_down(),
            2 => self.move_left(),
            3 => self.move_right(),
            _ => false,
        };
        if moved {
            self.spawn_tile();
        } else {
            self.last_reward = 0.0;
        }
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    fn draw(&self, d: &mut RaylibDrawHandle) {
        let size = 100;
        for row in 0..4 {
            for col in 0..4 {
                let x = 50 + col * size;
                let y = 50 + row * size;
                let val = self.grid[row][col];
                let color = if val == 0 {
                    Color::DARKGRAY
                } else {
                    Color::ORANGE
                };
                d.draw_rectangle(x as i32, y as i32, size as i32 - 5, size as i32 - 5, color);
                if val != 0 {
                    d.draw_text(
                        &val.to_string(),
                        x as i32 + 20,
                        y as i32 + 30,
                        20,
                        Color::WHITE,
                    );
                }
            }
        }
    }

    fn draw_ui(&mut self, ui: &imgui::Ui) {
        ui.text(format!("Score: {}", self.score));
        ui.slider("Target Tile", 64, 4096, &mut self.target_tile);
    }
}
