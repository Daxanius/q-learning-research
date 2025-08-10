use std::hash::DefaultHasher;
use std::hash::{Hash, Hasher};

use rand::seq::IndexedRandom;
use raylib::{color::Color, prelude::RaylibDraw};

#[derive(Clone, Copy, PartialEq, Debug, Hash)]
enum Piece {
    Empty,
    Player,
    Bot,
}

pub struct ConnectFour {
    board: [[Piece; 7]; 6],
    player_turn: bool,
    reward: f64,
    done: bool,
}

impl Default for ConnectFour {
    fn default() -> Self {
        Self::new()
    }
}

impl ConnectFour {
    fn new() -> Self {
        Self {
            board: [[Piece::Empty; 7]; 6],
            player_turn: true,
            reward: 0.0,
            done: false,
        }
    }

    fn reset_game(&mut self) {
        *self = Self::new();
    }

    // Returns row where piece was placed or None if invalid
    fn drop_piece(&mut self, col: usize, piece: Piece) -> Option<usize> {
        if col >= 7 || self.board[0][col] != Piece::Empty {
            return None;
        }
        for row in (0..6).rev() {
            if self.board[row][col] == Piece::Empty {
                self.board[row][col] = piece;
                return Some(row);
            }
        }
        None
    }

    fn is_winner(&self, piece: Piece) -> bool {
        // Horizontal check
        for row in 0..6 {
            for col in 0..4 {
                if (0..4).all(|i| self.board[row][col + i] == piece) {
                    return true;
                }
            }
        }

        // Vertical check
        for col in 0..7 {
            for row in 0..3 {
                if (0..4).all(|i| self.board[row + i][col] == piece) {
                    return true;
                }
            }
        }

        // Diagonal /
        for row in 3..6 {
            for col in 0..4 {
                if (0..4).all(|i| self.board[row - i][col + i] == piece) {
                    return true;
                }
            }
        }

        // Diagonal \
        for row in 0..3 {
            for col in 0..4 {
                if (0..4).all(|i| self.board[row + i][col + i] == piece) {
                    return true;
                }
            }
        }

        false
    }

    fn is_draw(&self) -> bool {
        (0..7).all(|col| self.board[0][col] != Piece::Empty)
    }

    fn get_valid_actions(&self) -> Vec<usize> {
        (0..7)
            .filter(|&c| self.board[0][c] == Piece::Empty)
            .collect()
    }

    fn bot_move(&mut self) {
        let valid_cols = self.get_valid_actions();
        if valid_cols.is_empty() {
            self.done = true;
            return;
        }
        // Simple random bot
        let col = *valid_cols.choose(&mut rand::rng()).unwrap();
        self.drop_piece(col, Piece::Bot);

        if self.is_winner(Piece::Bot) {
            self.reward = -1.0;
            self.done = true;
        } else if self.is_draw() {
            self.reward = 0.0;
            self.done = true;
        } else {
            self.player_turn = true;
        }
    }

    fn execute_action(&mut self, action: usize) {
        if self.done {
            return;
        }
        if !self.player_turn {
            return;
        }

        let valid_cols = self.get_valid_actions();
        if !valid_cols.contains(&action) {
            self.reward = -0.1;
            return;
        }

        self.drop_piece(action, Piece::Player);

        if self.is_winner(Piece::Player) {
            self.reward = 1.0;
            self.done = true;
        } else if self.is_draw() {
            self.reward = 0.0;
            self.done = true;
        } else {
            self.reward = -0.01;
            self.player_turn = false;
            self.bot_move();
        }
    }
}

impl crate::Simulation for ConnectFour {
    fn get_name(&self) -> String {
        "Connect Four".to_string()
    }

    fn get_description(&self) -> String {
        "A simple Connect Four simulation.".to_string()
    }

    fn get_state(&self) -> crate::SimulationState {
        if self.done {
            if self.is_winner(Piece::Player) || self.is_draw() {
                crate::SimulationState::TerminalSuccess
            } else {
                crate::SimulationState::TerminalFailure
            }
        } else {
            crate::SimulationState::Continue
        }
    }

    fn get_state_id(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        for row in 0..6 {
            for col in 0..7 {
                self.board[row][col].hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    fn get_reward(&self) -> f64 {
        self.reward
    }

    fn update(&mut self) {
        if !self.done && !self.player_turn {
            self.bot_move();
        }
    }

    fn reset(&mut self) {
        self.reset_game();
    }

    fn get_action_count(&self) -> usize {
        7 // 7 columns to drop pieces into
    }

    fn run_action(&mut self, action: usize) {
        self.execute_action(action);
    }

    #[allow(clippy::cast_sign_loss, clippy::cast_precision_loss)]
    fn draw(&self, d: &mut raylib::drawing::RaylibDrawHandle) {
        // Drawing logic for the Connect Four board
        let screen_width = d.get_screen_width();
        let screen_height = d.get_screen_height();
        let cell_width = screen_width / 7;
        let cell_height = screen_height / 6;

        for row in 0..6 {
            for col in 0..7 {
                let x = col * cell_width;
                let y = row * cell_height;
                match self.board[row as usize][col as usize] {
                    Piece::Empty => {
                        d.draw_rectangle(x, y, cell_width, cell_height, Color::BLACK);
                        d.draw_circle(
                            x + cell_width / 2,
                            y + cell_height / 2,
                            cell_height as f32 / 2.3,
                            Color::GRAY,
                        );
                    }
                    Piece::Player => d.draw_circle(
                        x + cell_width / 2,
                        y + cell_height / 2,
                        cell_height as f32 / 2.3,
                        Color::RED,
                    ),
                    Piece::Bot => d.draw_circle(
                        x + cell_width / 2,
                        y + cell_height / 2,
                        cell_height as f32 / 2.3,
                        Color::YELLOW,
                    ),
                }
            }
        }
    }

    fn draw_ui(&mut self, ui: &imgui::Ui) {
        ui.group(|| {
            ui.text("Connect Four");
            ui.spacing();
            ui.text(format!("Player Turn: {}", self.player_turn));
            ui.text(format!("Reward: {}", self.reward));
            ui.text(format!("Game Over: {}", self.done));
        });
    }
}
