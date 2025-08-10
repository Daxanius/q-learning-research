use std::hash::{DefaultHasher, Hash, Hasher};

use crate::{Simulation, SimulationState};
use rand::{Rng, rng};
use raylib::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone)]
pub struct Snake {
    grid_size: i32,
    snake: Vec<(i32, i32)>,
    direction: Direction,
    food: (i32, i32),
    steps: usize,
    terminal: Option<SimulationState>,
    success_length: usize,
}

impl Default for Snake {
    fn default() -> Self {
        let mut game = Self {
            grid_size: 20,
            snake: vec![(5, 5)],
            direction: Direction::Right,
            food: (0, 0),
            steps: 0,
            terminal: None,
            success_length: 10,
        };
        game.place_food();
        game
    }
}

impl Snake {
    fn place_food(&mut self) {
        let mut rng = rng();
        loop {
            let food = (
                rng.random_range(0..self.grid_size),
                rng.random_range(0..self.grid_size),
            );
            if !self.snake.contains(&food) {
                self.food = food;
                break;
            }
        }
    }

    fn step(&mut self) {
        if self.terminal.is_some() {
            return;
        }

        let (head_x, head_y) = self.snake[0];
        let new_head = match self.direction {
            Direction::Up => (head_x, head_y - 1),
            Direction::Down => (head_x, head_y + 1),
            Direction::Left => (head_x - 1, head_y),
            Direction::Right => (head_x + 1, head_y),
        };

        // Check for wall or self collision
        if new_head.0 < 0
            || new_head.0 >= self.grid_size
            || new_head.1 < 0
            || new_head.1 >= self.grid_size
            || self.snake.contains(&new_head)
        {
            self.terminal = Some(SimulationState::TerminalFailure);
            return;
        }

        self.snake.insert(0, new_head);

        if new_head == self.food {
            self.place_food();
        } else {
            self.snake.pop();
        }

        // Check for success
        if self.snake.len() >= self.success_length {
            self.terminal = Some(SimulationState::TerminalSuccess);
        }

        self.steps += 1;
    }

    fn change_direction(&mut self, new_dir: Direction) {
        let opposite = match self.direction {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        };

        if new_dir != opposite {
            self.direction = new_dir;
        }
    }
}

impl Simulation for Snake {
    fn get_name(&self) -> String {
        "Snake".to_string()
    }

    fn get_description(&self) -> String {
        "A classic snake game simulation with configurable grid and success condition.".to_string()
    }

    fn get_state(&self) -> SimulationState {
        self.terminal.unwrap_or(SimulationState::Continue)
    }

    fn get_state_id(&self) -> u64 {
        let mut hasher = DefaultHasher::new();

        // Hash all snake body segments in order
        for segment in &self.snake {
            segment.hash(&mut hasher);
        }

        // Hash food position
        self.food.hash(&mut hasher);

        hasher.finish()
    }

    #[allow(clippy::cast_precision_loss)]
    fn get_reward(&self) -> f64 {
        match self.terminal {
            Some(SimulationState::TerminalFailure) => -1.0,
            Some(SimulationState::TerminalSuccess) => 2.0,
            _ => 0.1 + (self.snake.len() as f64 / 100.0),
        }
    }

    fn update(&mut self) {
        self.step();
    }

    fn reset(&mut self) {
        *self = Self {
            grid_size: self.grid_size,
            success_length: self.success_length,
            ..Default::default()
        };
    }

    fn get_action_count(&self) -> usize {
        4
    }

    fn run_action(&mut self, action: usize) {
        match action {
            0 => self.change_direction(Direction::Up),
            1 => self.change_direction(Direction::Down),
            2 => self.change_direction(Direction::Left),
            3 => self.change_direction(Direction::Right),
            _ => {}
        }
    }

    fn draw(&self, d: &mut RaylibDrawHandle) {
        let cell_size = 20;
        let margin = 50;

        for x in 0..self.grid_size {
            for y in 0..self.grid_size {
                let sx = margin + x * cell_size;
                let sy = margin + y * cell_size;
                d.draw_rectangle_lines(sx, sy, cell_size, cell_size, Color::DARKGRAY);
            }
        }

        for &(x, y) in &self.snake {
            let sx = margin + x * cell_size;
            let sy = margin + y * cell_size;
            d.draw_rectangle(sx + 1, sy + 1, cell_size - 2, cell_size - 2, Color::GREEN);
        }

        let (fx, fy) = self.food;
        let sx = margin + fx * cell_size;
        let sy = margin + fy * cell_size;
        d.draw_rectangle(sx + 2, sy + 2, cell_size - 4, cell_size - 4, Color::RED);
    }

    fn draw_ui(&mut self, ui: &imgui::Ui) {
        ui.text(format!("Steps: {}", self.steps));
        ui.text(format!("Length: {}", self.snake.len()));
        ui.text(format!("Grid Size: {}x{}", self.grid_size, self.grid_size));

        if let Some(state) = self.terminal {
            ui.text(format!("State: {state:?}"));
        }

        ui.slider("Grid Size", 5, 50, &mut self.grid_size);
        ui.slider("Success Length", 2, 100, &mut self.success_length);
    }
}
