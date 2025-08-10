use raylib::prelude::RaylibDraw;

use crate::SimulationState;

#[derive(Debug, Clone)]
pub struct BalancingBall {
    position: i32,
    min_position: i32,
    max_position: i32,

    // Stats for success rate
    success_threshold: usize,
    steps_survived: usize,
}

impl BalancingBall {
    fn is_valid_position(&self, position: i32) -> bool {
        position >= self.min_position && position <= self.max_position
    }
}

impl Default for BalancingBall {
    fn default() -> Self {
        Self {
            position: 5,
            min_position: 0,
            max_position: 10,
            success_threshold: 500_000,
            steps_survived: 0,
        }
    }
}

impl crate::Simulation for BalancingBall {
    fn get_name(&self) -> String {
        "Balancing Ball".to_string()
    }

    fn get_description(&self) -> String {
        "A simple balancing ball simulation.".to_string()
    }

    fn get_state(&self) -> SimulationState {
        if self.steps_survived >= self.success_threshold {
            SimulationState::TerminalSuccess
        } else if self.is_valid_position(self.position) {
            SimulationState::Continue
        } else {
            SimulationState::TerminalFailure
        }
    }

    #[allow(clippy::cast_sign_loss)]
    fn get_state_id(&self) -> u64 {
        (self.position - self.min_position) as u64
    }

    fn get_reward(&self) -> f64 {
        if self.is_valid_position(self.position) {
            10.0 - f64::from((self.position - 5).abs())
        } else {
            -10.0
        }
    }

    fn update(&mut self) {
        self.steps_survived += 1;
    }

    fn reset(&mut self) {
        self.position = 5;
        self.steps_survived = 0;
    }

    fn get_action_count(&self) -> usize {
        2
    }

    fn run_action(&mut self, action: usize) {
        match action {
            0 => self.position -= 1,
            1 => self.position += 1,
            _ => panic!("Invalid action"),
        }
    }

    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    fn draw(&self, d: &mut raylib::drawing::RaylibDrawHandle) {
        let screen_width = d.get_screen_width();
        let screen_height = d.get_screen_height();

        // Visual parameters
        let margin = 50;
        let ground_y = screen_height - margin;
        let ball_radius = 20;

        let range = (self.max_position - self.min_position).max(1);
        let track_width = screen_width - 2 * margin;

        // Compute ball position on screen
        let normalized_pos = (self.position - self.min_position) as f32 / range as f32;
        let ball_x = margin as f32 + normalized_pos * track_width as f32;
        let ball_y = ground_y as f32 - ball_radius as f32;

        // Draw ground line
        d.draw_line(
            margin,
            ground_y,
            screen_width - margin,
            ground_y,
            raylib::color::Color::WHITE,
        );

        // Draw ball
        d.draw_circle(
            ball_x as i32,
            ball_y as i32,
            ball_radius as f32,
            raylib::color::Color::RED,
        );

        // Optionally draw labels
        d.draw_text(
            &format!("Position: {}", self.position),
            margin,
            margin,
            20,
            raylib::color::Color::WHITE,
        );

        d.draw_text(
            &format!("Steps Survived: {}", self.steps_survived),
            margin,
            margin + 25,
            20,
            raylib::color::Color::WHITE,
        );
    }

    fn draw_ui(&mut self, ui: &imgui::Ui) {
        ui.text(format!("Position: {}", self.position));
        ui.text(format!("Steps Survived: {}", self.steps_survived));
        ui.slider(
            "Success Threshold",
            1,
            1_000_000,
            &mut self.success_threshold,
        );
        ui.slider("Min Position", 0, 100, &mut self.min_position);
        ui.slider("Max Position", 0, 100, &mut self.max_position);
    }
}
