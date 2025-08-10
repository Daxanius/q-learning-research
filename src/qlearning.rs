use rand::Rng;

use crate::DecisionMaker;
use crate::Simulation;
use std::collections::HashMap;
use std::fs;

// https://www.tutorialspoint.com/machine_learning/machine_learning_q_learning.htm
pub struct QLearning {
    q_table: HashMap<u64, HashMap<usize, f64>>,
    actions: usize, // Action IDs
    exploration_rate: f64,
    learning_rate: f64,
    discount_factor: f64,

    last_state: Option<u64>,
    last_action_id: Option<usize>,
}

impl QLearning {
    #[must_use]
    pub fn new(exploration_rate: f64, learning_rate: f64, discount_factor: f64) -> Self {
        Self {
            q_table: HashMap::new(),
            actions: 0,
            exploration_rate,
            learning_rate,
            discount_factor,
            last_state: None,
            last_action_id: None,
        }
    }

    /// Updates the Q-table based on the previous state, action, and received reward.
    ///
    /// # Panics
    ///
    /// This function may panic if `partial_cmp` returns `None` when comparing Q-values,
    /// which can happen if any of the Q-values are NaN.
    pub fn train(&mut self, current_state_id: u64, current_reward: f64) {
        if let (Some(prev_state), Some(prev_action)) = (self.last_state, self.last_action_id) {
            let max_future_q = self
                .q_table
                .get(&current_state_id)
                .and_then(|actions| {
                    actions
                        .values()
                        .copied()
                        .max_by(|a, b| a.partial_cmp(b).unwrap())
                })
                .unwrap_or(0.0);

            let entry = self.q_table.entry(prev_state).or_default();
            let q_value = entry.entry(prev_action).or_insert(0.0);

            // Q-learning update: Q(s,a) ← Q(s,a) + α(r + γ * maxQ' - Q(s,a))
            *q_value += self.learning_rate
                * (current_reward + self.discount_factor * max_future_q - *q_value);
        }
    }

    /// Saves the Q-table to a file in JSON format.
    ///
    /// # Errors
    ///
    /// Returns an error if serialization or writing to the file fails.
    pub fn save_q_table(&self, path: &str) -> Result<(), std::io::Error> {
        let json = serde_json::to_string_pretty(&self.q_table)?;
        fs::write(path, json)
    }

    /// Loads the Q-table from a file in JSON format.
    ///
    /// # Errors
    ///
    /// Returns an error if reading from the file or deserializing the JSON fails.
    pub fn load_q_table(&mut self, path: &str) -> Result<(), std::io::Error> {
        let data = fs::read_to_string(path)?;
        self.q_table = serde_json::from_str(&data)?;
        Ok(())
    }

    pub fn prune_invalid_actions(&mut self) {
        for actions in self.q_table.values_mut() {
            actions.retain(|&action_id, _| action_id < self.actions);
        }
    }
}

impl DecisionMaker for QLearning {
    fn get_name(&self) -> String {
        "Q-Learning".to_string()
    }

    fn get_description(&self) -> String {
        "A reinforcement learning algorithm that learns a policy to maximize the expected reward."
            .to_string()
    }

    fn decide_action(&mut self, simulation: &dyn Simulation) -> usize {
        let state_id = simulation.get_state_id();
        self.last_state = Some(state_id);

        let mut rng = rand::rng();

        // Explore randomly
        if rng.random::<f64>() < self.exploration_rate {
            let action = rng.random_range(0..self.actions);
            self.last_action_id = Some(action);
            return action;
        }

        // Exploit: pick best known action from Q-table, but only among valid actions
        if let Some(action_values) = self.q_table.get(&state_id) {
            // Filter out invalid actions (in case the simulation changed)
            let valid_actions: Vec<_> = action_values
                .iter()
                .filter(|item| *item.0 < self.actions)
                .collect();

            if let Some((best_action_id, _)) = valid_actions
                .iter()
                .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
                .map(|(id, val)| (*id, *val))
            {
                self.last_action_id = Some(*best_action_id);
                return *best_action_id;
            }
        }

        // No known action? Fallback to random action, see what that does in the next training step
        let action = rng.random_range(0..self.actions);
        self.last_action_id = Some(action);
        action
    }

    fn set_action_count(&mut self, count: usize) {
        self.actions = count;
        self.prune_invalid_actions();
    }

    fn update(&mut self, simulation: &dyn Simulation) {
        self.train(simulation.get_state_id(), simulation.get_reward());
    }

    fn reset(&mut self) {
        self.last_state = None;
        self.last_action_id = None;
    }

    fn draw_ui(&mut self, ui: &imgui::Ui) {
        ui.group(|| {
            ui.text("Info");
            ui.spacing();

            ui.text(format!("Registered Actions: {}", self.actions));
            ui.text(format!("Q-Table states: {}", self.q_table.len()));
            ui.new_line();
            ui.separator();

            ui.text("Settings");
            ui.spacing();

            ui.slider("Exploration", 0.0, 1.0, &mut self.exploration_rate);
            ui.slider("Learning Rate", 0.0, 1.0, &mut self.learning_rate);
            ui.slider("Discount Factor", 0.0, 1.0, &mut self.discount_factor);

            ui.new_line();
            ui.separator();
            ui.text("Save/Load");
            ui.spacing();

            if ui.button("Save Q-Table") {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON", &["json"])
                    .set_file_name("q_table.json")
                    .save_file()
                {
                    match self.save_q_table(path.to_str().unwrap()) {
                        Ok(()) => println!("Saved Q-table."),
                        Err(e) => println!("Error saving: {e}"),
                    }
                }
            }

            if ui.button("Load Q-Table") {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("JSON", &["json"])
                    .pick_file()
                {
                    match self.load_q_table(path.to_str().unwrap()) {
                        Ok(()) => println!("Loaded Q-table."),
                        Err(e) => println!("Error loading: {e}"),
                    }
                }
            }

            if ui.button("Reset Q-Table") {
                self.q_table.clear();
            }
        });
    }
}

unsafe impl Send for QLearning {}
unsafe impl Sync for QLearning {}
