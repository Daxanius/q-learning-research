use crate::{Simulation, SimulationState};
use raylib::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    X,
    O,
}

#[derive(Debug, Clone)]
pub struct TicTacToe {
    board: [[Cell; 3]; 3],
    current_player: Cell,
    steps: usize,
    terminal: Option<SimulationState>,
}

impl Default for TicTacToe {
    fn default() -> Self {
        Self {
            board: [[Cell::Empty; 3]; 3],
            current_player: Cell::X,
            steps: 0,
            terminal: None,
        }
    }
}

impl TicTacToe {
    fn check_winner(&self) -> Option<Cell> {
        let lines = [
            // Rows
            [(0, 0), (0, 1), (0, 2)],
            [(1, 0), (1, 1), (1, 2)],
            [(2, 0), (2, 1), (2, 2)],
            // Columns
            [(0, 0), (1, 0), (2, 0)],
            [(0, 1), (1, 1), (2, 1)],
            [(0, 2), (1, 2), (2, 2)],
            // Diagonals
            [(0, 0), (1, 1), (2, 2)],
            [(0, 2), (1, 1), (2, 0)],
        ];

        for line in &lines {
            let [a, b, c] = line;
            if self.board[a.0][a.1] != Cell::Empty
                && self.board[a.0][a.1] == self.board[b.0][b.1]
                && self.board[a.0][a.1] == self.board[c.0][c.1]
            {
                return Some(self.board[a.0][a.1]);
            }
        }
        None
    }

    fn is_draw(&self) -> bool {
        self.steps >= 9 && self.check_winner().is_none()
    }

    fn run_bot_move(&mut self) {
        if self.terminal.is_some() {
            return;
        }

        // Try to win
        if let Some((r, c)) = self.find_winning_move(Cell::O) {
            self.make_bot_move(r, c);
            return;
        }

        // Try to block X
        if let Some((r, c)) = self.find_winning_move(Cell::X) {
            self.make_bot_move(r, c);
            return;
        }

        // Take center
        if self.board[1][1] == Cell::Empty {
            self.make_bot_move(1, 1);
            return;
        }

        // Take a corner
        let corners = [(0, 0), (0, 2), (2, 0), (2, 2)];
        for &(r, c) in &corners {
            if self.board[r][c] == Cell::Empty {
                self.make_bot_move(r, c);
                return;
            }
        }

        // Fallback: pick any empty cell
        for r in 0..3 {
            for c in 0..3 {
                if self.board[r][c] == Cell::Empty {
                    self.make_bot_move(r, c);
                    return;
                }
            }
        }
    }

    fn make_bot_move(&mut self, row: usize, col: usize) {
        self.board[row][col] = Cell::O;
        self.current_player = Cell::X;
        self.steps += 1;
    }

    fn find_winning_move(&self, player: Cell) -> Option<(usize, usize)> {
        for r in 0..3 {
            for c in 0..3 {
                if self.board[r][c] == Cell::Empty {
                    let mut temp = self.clone();
                    temp.board[r][c] = player;
                    if temp.check_winner() == Some(player) {
                        return Some((r, c));
                    }
                }
            }
        }
        None
    }
}

impl Simulation for TicTacToe {
    fn get_name(&self) -> String {
        "Tic Tac Toe".to_string()
    }

    fn get_description(&self) -> String {
        "Classic 3x3 Tic Tac Toe game with simple AI.".to_string()
    }

    fn get_state(&self) -> SimulationState {
        if let Some(state) = &self.terminal {
            *state
        } else {
            SimulationState::Continue
        }
    }

    fn get_state_id(&self) -> u64 {
        let mut id = 0;
        for row in 0..3 {
            for col in 0..3 {
                id *= 3;
                id += match self.board[row][col] {
                    Cell::Empty => 0,
                    Cell::X => 1,
                    Cell::O => 2,
                };
            }
        }
        id
    }

    fn get_reward(&self) -> f64 {
        match self.terminal {
            Some(SimulationState::TerminalSuccess) => 1.0,
            Some(SimulationState::TerminalFailure) => -1.0,
            _ => 0.0,
        }
    }

    fn update(&mut self) {
        if self.terminal.is_some() {
            return;
        }

        // Check if game ended after last move
        if let Some(winner) = self.check_winner() {
            self.terminal = match winner {
                Cell::X => Some(SimulationState::TerminalSuccess),
                Cell::O => Some(SimulationState::TerminalFailure),
                Cell::Empty => None,
            };
            return;
        }

        if self.is_draw() {
            self.terminal = Some(SimulationState::TerminalFailure); // Treat draw as failure for training
            return;
        }

        // If it's O's turn (bot), let the bot play
        if self.current_player == Cell::O {
            self.run_bot_move();
        }

        // Check again in case bot finished the game
        if let Some(winner) = self.check_winner() {
            self.terminal = match winner {
                Cell::X => Some(SimulationState::TerminalSuccess),
                Cell::O => Some(SimulationState::TerminalFailure),
                Cell::Empty => None,
            };
        } else if self.is_draw() {
            self.terminal = Some(SimulationState::TerminalFailure);
        }
    }

    fn reset(&mut self) {
        self.board = [[Cell::Empty; 3]; 3];
        self.current_player = Cell::X;
        self.steps = 0;
        self.terminal = None;
    }

    fn get_action_count(&self) -> usize {
        9
    }

    fn run_action(&mut self, action: usize) {
        if self.terminal.is_some() {
            return;
        }

        let row = action / 3;
        let col = action % 3;

        if self.board[row][col] == Cell::Empty {
            self.board[row][col] = self.current_player;
            self.steps += 1;
            self.current_player = match self.current_player {
                Cell::X => Cell::O,
                Cell::O => Cell::X,
                Cell::Empty => Cell::Empty,
            };
        }
    }

    #[allow(clippy::cast_sign_loss)]
    fn draw(&self, d: &mut RaylibDrawHandle) {
        let cell_size = 100;
        let offset = 100;
        for row in 0..3 {
            for col in 0..3 {
                let x = offset + col * cell_size;
                let y = offset + row * cell_size;
                d.draw_rectangle_lines(x, y, cell_size, cell_size, Color::WHITE);
                match self.board[row as usize][col as usize] {
                    Cell::X => d.draw_text("X", x + 35, y + 20, 50, Color::GREEN),
                    Cell::O => d.draw_text("O", x + 35, y + 20, 50, Color::BLUE),
                    Cell::Empty => {}
                }
            }
        }
    }

    fn draw_ui(&mut self, ui: &imgui::Ui) {
        if let Some(state) = self.terminal {
            match state {
                SimulationState::TerminalSuccess => ui.text("X wins!"),
                SimulationState::TerminalFailure => ui.text("O wins!"),
                SimulationState::Continue => {}
            }
        } else {
            ui.text(format!("Current Player: {:?}", self.current_player));
        }
    }
}
