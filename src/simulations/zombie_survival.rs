use rand::{prelude::*, rng};
use raylib::prelude::*;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct ZombieSurvival {
    grid_size: usize,
    player_pos: (usize, usize),
    zombie_pos: (usize, usize),
    goal_pos: (usize, usize),
    obstacles: HashSet<(usize, usize)>,
    steps_survived: usize,
    last_action_valid: bool,
    game_threshold: usize,
    regenerate: bool,
    obstacle_count: i32,
    zombie_chase: bool,
}

impl Default for ZombieSurvival {
    #[allow(clippy::cast_sign_loss)]
    fn default() -> Self {
        let obstacle_count = 15i32;
        let grid_size = 10;
        let player_pos = (0, 0);
        let goal_pos = (grid_size - 1, grid_size - 1);
        let zombie_pos = (grid_size / 2, grid_size / 2);
        let path = Self::generate_path(player_pos, goal_pos);
        let obstacles = Self::generate_obstacles_with_path(
            grid_size,
            obstacle_count as usize,
            &[player_pos, goal_pos, zombie_pos],
            &path,
        );

        Self {
            grid_size,
            player_pos,
            zombie_pos,
            goal_pos,
            obstacles,
            steps_survived: 0,
            last_action_valid: true,
            game_threshold: 2000,
            regenerate: true,
            obstacle_count,
            zombie_chase: true,
        }
    }
}

impl ZombieSurvival {
    fn generate_path(start: (usize, usize), goal: (usize, usize)) -> Vec<(usize, usize)> {
        let mut rng = rng();
        let mut current = start;
        let mut path = vec![current];

        while current != goal {
            let mut options = vec![];

            if current.0 < goal.0 {
                options.push((current.0 + 1, current.1));
            }
            if current.1 < goal.1 {
                options.push((current.0, current.1 + 1));
            }
            if current.0 > goal.0 {
                options.push((current.0 - 1, current.1));
            }
            if current.1 > goal.1 {
                options.push((current.0, current.1 - 1));
            }

            current = *options.choose(&mut rng).unwrap();
            path.push(current);
        }

        path
    }

    fn generate_obstacles_with_path(
        grid_size: usize,
        count: usize,
        avoid: &[(usize, usize)],
        path: &[(usize, usize)],
    ) -> HashSet<(usize, usize)> {
        let mut rng = rng();
        let mut set = HashSet::new();
        let avoid_set: HashSet<_> = avoid.iter().copied().chain(path.iter().copied()).collect();

        while set.len() < count {
            let x = rng.random_range(0..grid_size);
            let y = rng.random_range(0..grid_size);
            let pos = (x, y);
            if !avoid_set.contains(&pos) {
                set.insert(pos);
            }
        }

        set
    }

    #[allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]
    fn move_zombie(&mut self) {
        if !self.zombie_chase {
            return;
        }

        let dx = self.player_pos.0 as isize - self.zombie_pos.0 as isize;
        let dy = self.player_pos.1 as isize - self.zombie_pos.1 as isize;

        let mut candidates = vec![];

        if dx != 0 {
            let step_x = dx / dx.abs();
            candidates.push((
                (self.zombie_pos.0 as isize + step_x) as usize,
                self.zombie_pos.1,
            ));
        }

        if dy != 0 {
            let step_y = dy / dy.abs();
            candidates.push((
                self.zombie_pos.0,
                (self.zombie_pos.1 as isize + step_y) as usize,
            ));
        }

        for pos in candidates {
            if self.is_valid_pos(pos) {
                self.zombie_pos = pos;
                return;
            }
        }
    }

    fn is_valid_pos(&self, pos: (usize, usize)) -> bool {
        pos.0 < self.grid_size && pos.1 < self.grid_size && !self.obstacles.contains(&pos)
    }

    fn state_index(&self) -> u64 {
        let p = self.player_pos.0 * self.grid_size + self.player_pos.1;
        let z = self.zombie_pos.0 * self.grid_size + self.zombie_pos.1;
        (p * self.grid_size * self.grid_size + z) as u64
    }

    #[allow(clippy::cast_sign_loss)]
    fn reset_game(&mut self) {
        self.player_pos = (0, 0);
        self.zombie_pos = (self.grid_size / 2, self.grid_size / 2);
        self.goal_pos = (self.grid_size - 1, self.grid_size - 1);
        self.steps_survived = 0;
        self.last_action_valid = true;

        if self.regenerate {
            let path = Self::generate_path(self.player_pos, self.goal_pos);
            self.obstacles = Self::generate_obstacles_with_path(
                self.grid_size,
                self.obstacle_count as usize,
                &[self.player_pos, self.goal_pos, self.zombie_pos],
                &path,
            );
        }
    }
}

impl crate::Simulation for ZombieSurvival {
    fn get_name(&self) -> String {
        "Zombie Survival".into()
    }

    fn get_description(&self) -> String {
        "Avoid the zombie and reach the goal.".into()
    }

    fn get_state(&self) -> crate::SimulationState {
        if self.player_pos == self.zombie_pos || self.steps_survived >= self.game_threshold {
            crate::SimulationState::TerminalFailure
        } else if self.player_pos == self.goal_pos {
            crate::SimulationState::TerminalSuccess
        } else {
            crate::SimulationState::Continue
        }
    }

    fn get_state_id(&self) -> u64 {
        self.state_index()
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    fn get_reward(&self) -> f64 {
        if self.player_pos == self.goal_pos {
            100.0
        } else if self.player_pos == self.zombie_pos {
            -100.0
        } else if !self.last_action_valid {
            -5.0
        } else {
            // Use Manhattan distance as an incentive
            let dist_to_goal = (self.goal_pos.0 as i32 - self.player_pos.0 as i32).abs()
                + (self.goal_pos.1 as i32 - self.player_pos.1 as i32).abs();

            -1.0 - f64::from(dist_to_goal) * 0.01
        }
    }

    fn update(&mut self) {
        self.steps_survived += 1;
        self.move_zombie();
    }

    fn reset(&mut self) {
        self.reset_game();
    }

    fn get_action_count(&self) -> usize {
        4 // Up, Down, Left, Right
    }

    fn run_action(&mut self, action: usize) {
        let (x, y) = self.player_pos;
        let new_pos = match action {
            0 if y > 0 => (x, y - 1),                  // Up
            1 if y + 1 < self.grid_size => (x, y + 1), // Down
            2 if x > 0 => (x - 1, y),                  // Left
            3 if x + 1 < self.grid_size => (x + 1, y), // Right
            _ => (x, y),                               // Invalid move
        };

        // Track if movement was successful
        self.last_action_valid = self.is_valid_pos(new_pos);
        if self.last_action_valid {
            self.player_pos = new_pos;
        }
    }

    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap
    )]
    fn draw(&self, d: &mut RaylibDrawHandle) {
        let tile_size = 40;
        for y in 0..self.grid_size {
            for x in 0..self.grid_size {
                let pos = (x, y);
                let rect = Rectangle::new(
                    (x * tile_size) as f32,
                    (y * tile_size) as f32,
                    tile_size as f32,
                    tile_size as f32,
                );

                let color = if pos == self.player_pos {
                    Color::BLUE
                } else if pos == self.zombie_pos {
                    Color::RED
                } else if pos == self.goal_pos {
                    Color::GREEN
                } else if self.obstacles.contains(&pos) {
                    Color::DARKGRAY
                } else {
                    Color::WHITE
                };

                d.draw_rectangle_rec(rect, color);
                d.draw_rectangle_lines(
                    rect.x as i32,
                    rect.y as i32,
                    tile_size as i32,
                    tile_size as i32,
                    Color::WHITE,
                );
            }

            d.draw_text(
                &format!("Steps Survived: {}", self.steps_survived),
                10,
                self.grid_size as i32 * tile_size as i32 + 10,
                20,
                Color::WHITE,
            );
        }
    }

    fn draw_ui(&mut self, ui: &imgui::Ui) {
        ui.text(format!("Player: {:?}", self.player_pos));
        ui.text(format!("Zombie: {:?}", self.zombie_pos));
        ui.text(format!("Goal: {:?}", self.goal_pos));
        ui.text(format!("Steps Survived: {}", self.steps_survived));
        ui.separator();
        if ui.button("Reset") {
            self.reset_game();
        }
        ui.slider("Grid Size", 5, 20, &mut self.grid_size);
        ui.slider("Failure Threshold", 0, 4000, &mut self.game_threshold);
        ui.checkbox("Regenerate", &mut self.regenerate);
        ui.input_int("Obstacles", &mut self.obstacle_count)
            .step(1)
            .build();
        ui.checkbox("Zombie Chase", &mut self.zombie_chase);
    }
}
