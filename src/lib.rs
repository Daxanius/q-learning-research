use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    sync::{Arc, Mutex, RwLock},
    thread,
};

pub use error::*;
use raylib::prelude::RaylibDrawHandle;

mod error;
pub mod qlearning;

pub mod simulations;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimulationState {
    Continue,
    TerminalSuccess,
    TerminalFailure,
}

pub trait Simulation {
    fn get_name(&self) -> String;
    fn get_description(&self) -> String;

    fn get_state(&self) -> SimulationState;
    fn get_state_id(&self) -> u64;
    fn get_reward(&self) -> f64;

    fn update(&mut self);
    fn reset(&mut self);

    fn run_action(&mut self, action: usize);
    fn get_action_count(&self) -> usize;

    fn draw(&self, d: &mut RaylibDrawHandle);
    fn draw_ui(&mut self, _ui: &imgui::Ui) {
        // Default implementation does nothing
    }
}

pub trait DecisionMaker {
    fn get_name(&self) -> String;
    fn get_description(&self) -> String;

    fn decide_action(&mut self, state: &dyn Simulation) -> usize;

    fn set_action_count(&mut self, count: usize);

    fn update(&mut self, _state: &dyn Simulation) {}

    fn draw_ui(&mut self, ui: &imgui::Ui);

    fn reset(&mut self) {}
}

pub struct Simulator {
    simulation: Arc<RwLock<dyn Simulation + Send + Sync>>,
    decision_maker: Arc<Mutex<dyn DecisionMaker + Send + Sync>>,
    data: SimulatorData,
    running: bool,
}

impl Simulator {
    /// Creates a new `Simulator` with the given simulation and decision maker.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the decision maker mutex or reading the simulation `RwLock` fails.
    #[must_use]
    pub fn new(
        simulation: Arc<RwLock<dyn Simulation + Send + Sync>>,
        decision_maker: Arc<Mutex<dyn DecisionMaker + Send + Sync>>,
    ) -> Self {
        let mut dm = decision_maker.lock().unwrap();
        let actions = simulation.read().unwrap().get_action_count();
        dm.set_action_count(actions);
        drop(dm);

        Self {
            simulation,
            decision_maker,
            data: SimulatorData::default(),
            running: false,
        }
    }

    pub fn run_episodes(&mut self, episodes: usize) {
        let starting_episodes: usize = self.data.get_episode();

        loop {
            self.step();
            if self.data.get_episode() - starting_episodes >= episodes {
                break;
            }
        }
    }

    pub fn run_steps(&mut self, steps: usize) {
        let mut step = 0;

        loop {
            self.step();
            step += 1;
            if step >= steps {
                break;
            }
        }
    }

    /// Advances the simulation by one step, updating both the simulation and the decision maker.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the simulation `RwLock` or decision maker `Mutex` fails.
    pub fn step(&mut self) {
        let mut simulation = self.simulation.write().unwrap();
        let mut decision_maker = self.decision_maker.lock().unwrap();

        match simulation.get_state() {
            SimulationState::Continue => {}
            SimulationState::TerminalSuccess => {
                self.data.note_success();
                decision_maker.reset();
                simulation.reset();
                return;
            }
            SimulationState::TerminalFailure => {
                self.data.note_failure();
                decision_maker.reset();
                simulation.reset();
                return;
            }
        }

        let action = decision_maker.decide_action(&*simulation);
        simulation.run_action(action);
        simulation.update();

        self.data.note_action(action, simulation.get_reward());

        // Allow the decision maker to update its internal state
        // based on the simulation's current state, so it can learn
        // from the experience.
        decision_maker.update(&*simulation);
    }

    /// Sets the simulation for the simulator and updates the action count of the decision maker.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the decision maker mutex or reading the simulation `RwLock` fails.
    pub fn set_simulation(&mut self, simulation: Arc<RwLock<dyn Simulation + Send + Sync>>) {
        self.simulation = simulation;
        let mut dm = self.decision_maker.lock().unwrap();
        let actions = self.simulation.read().unwrap().get_action_count();
        dm.set_action_count(actions);
    }

    /// Sets the decision maker for the simulator and updates its action count.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the decision maker mutex or reading the simulation `RwLock` fails.
    pub fn set_decision_maker(
        &mut self,
        decision_maker: Arc<Mutex<dyn DecisionMaker + Send + Sync>>,
    ) {
        self.decision_maker = decision_maker;
        let mut dm = self.decision_maker.lock().unwrap();
        let actions = self.simulation.read().unwrap().get_action_count();
        dm.set_action_count(actions);
    }

    /// Resets the current episode by resetting the decision maker and simulation.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the simulation `RwLock` or decision maker `Mutex` fails.
    pub fn reset_episode(&mut self) {
        let mut sim = self.simulation.write().unwrap();
        self.decision_maker.lock().unwrap().reset();
        sim.reset();
    }

    /// Resets the simulator data, decision maker, and simulation.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the simulation `RwLock` or decision maker `Mutex` fails.
    pub fn reset(&mut self) {
        self.data.reset();
        let mut sim = self.simulation.write().unwrap();
        self.decision_maker.lock().unwrap().reset();
        sim.reset();
    }

    #[must_use]
    pub fn get_simulation(&self) -> Arc<RwLock<dyn Simulation + Send + Sync>> {
        self.simulation.clone()
    }

    #[must_use]
    pub fn get_decision_maker(&self) -> Arc<Mutex<dyn DecisionMaker>> {
        self.decision_maker.clone()
    }

    #[must_use]
    pub fn get_data(&self) -> &SimulatorData {
        &self.data
    }

    /// Draws the simulation using the provided `RaylibDrawHandle`.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the simulation `RwLock` fails.
    pub fn draw(&self, d: &mut RaylibDrawHandle) {
        let sim = self.simulation.read().unwrap();
        sim.draw(d);
    }

    #[must_use]
    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn stop_running(&mut self) {
        self.running = false;
    }

    /// Runs the simulator for a specified number of steps in a separate thread.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the simulator mutex fails.
    pub fn run_steps_threaded(sim: Arc<Mutex<Simulator>>, steps: usize) {
        thread::spawn(move || {
            sim.lock().unwrap().running = true;

            for _ in 0..steps {
                {
                    let mut sim = sim.lock().unwrap();

                    if !sim.running {
                        break;
                    }

                    sim.step();
                }
                // thread::sleep(Duration::from_millis(1)); // Let UI update
            }

            sim.lock().unwrap().running = false;
        });
    }

    /// Runs the simulator for a specified number of episodes in a separate thread.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the simulator mutex fails.
    pub fn run_episodes_threaded(sim: Arc<Mutex<Simulator>>, episodes: usize) {
        thread::spawn(move || {
            sim.lock().unwrap().running = true;
            let starting_episodes = {
                let sim = sim.lock().unwrap();
                sim.get_data().get_episode()
            };

            loop {
                {
                    let mut sim = sim.lock().unwrap();

                    if !sim.running {
                        break;
                    }

                    sim.step();
                    if sim.get_data().get_episode() - starting_episodes >= episodes {
                        break;
                    }
                }
                // thread::sleep(Duration::from_millis(1)); // Let UI update
            }

            sim.lock().unwrap().running = false;
        });
    }

    /// Runs the simulator indefinitely in a separate thread.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the simulator mutex fails.
    pub fn run_indefinitely_threaded(sim: Arc<Mutex<Simulator>>) {
        thread::spawn(move || {
            sim.lock().unwrap().running = true;

            loop {
                {
                    let mut sim = sim.lock().unwrap();

                    if !sim.running {
                        break;
                    }

                    sim.step();
                }
                // thread::sleep(Duration::from_millis(1)); // Let UI update
            }

            sim.lock().unwrap().running = false;
        });
    }

    /// Draws the UI for the simulator, including statistics, agent settings, and simulation settings.
    ///
    /// # Panics
    ///
    /// This function will panic if locking the decision maker mutex or simulation `RwLock` fails.
    pub fn draw_ui(&mut self, ui: &imgui::Ui) {
        if let Some(_tab_bar) = ui.tab_bar("ContextTabBar") {
            if let Some(_tab) = ui.tab_item("Statistics") {
                self.data.draw_ui(ui);
            }

            if let Some(_tab) = ui.tab_item("Agent Settings") {
                self.decision_maker.lock().unwrap().draw_ui(ui);
            }

            if let Some(_tab) = ui.tab_item("Simulation Settings") {
                let mut sim = self.simulation.write().unwrap();
                sim.draw_ui(ui);
            }
        }
    }
}

#[derive(Default)]
pub struct SimulatorData {
    pub successful_episodes: usize,
    pub failed_episodes: usize,
    pub episode_history: Vec<bool>,
    pub action_selected: usize,
    pub action_stats: HashMap<usize, usize>,
    pub step_rewards: VecDeque<f64>,
    pub step: usize,
}

impl SimulatorData {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn reset(&mut self) {
        self.successful_episodes = 0;
        self.failed_episodes = 0;
        self.episode_history.clear();
        self.action_selected = 0;
        self.action_stats.clear();
        self.step_rewards.clear();
        self.step = 0;
    }

    fn note_success(&mut self) {
        self.successful_episodes += 1;
        self.episode_history.push(true);

        if self.episode_history.len() >= usize::MAX - 100 {
            self.episode_history.remove(0);
        }
    }

    fn note_failure(&mut self) {
        self.failed_episodes += 1;
        self.episode_history.push(false);

        if self.episode_history.len() >= usize::MAX - 100 {
            self.episode_history.remove(0);
        }
    }

    fn get_episode(&self) -> usize {
        self.successful_episodes + self.failed_episodes
    }

    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn get_success_rate(&self) -> f64 {
        if self.successful_episodes + self.failed_episodes == 0 {
            return 0.0;
        }
        self.successful_episodes as f64 / (self.successful_episodes + self.failed_episodes) as f64
    }

    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn get_learning_curve(&self, window_size: usize) -> Vec<f32> {
        let mut curve = Vec::new();
        let mut successes = 0;

        for i in 0..self.episode_history.len() {
            if self.episode_history[i] {
                successes += 1;
            }

            if i >= window_size {
                if self.episode_history[i - window_size] {
                    successes -= 1;
                }
                curve.push(successes as f32 / window_size as f32);
            } else if i > 0 {
                curve.push(successes as f32 / (i + 1) as f32);
            } else {
                curve.push(0.0);
            }
        }

        curve
    }

    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    pub fn get_step_learning_curve(&self, window_size: usize) -> Vec<f32> {
        let mut curve = Vec::new();
        let mut sum = 0.0;
        let rewards: Vec<_> = self.step_rewards.iter().copied().collect();

        for i in 0..rewards.len() {
            sum += rewards[i];
            if i >= window_size {
                sum -= rewards[i - window_size];
                curve.push((sum / window_size as f64) as f32);
            } else {
                curve.push((sum / (i + 1) as f64) as f32);
            }
        }

        curve
    }

    pub fn note_action(&mut self, action: usize, reward: f64) {
        const MAX_REWARDS: usize = 1000;

        *self.action_stats.entry(action).or_insert(0) += 1;
        self.action_selected = action;

        if self.step_rewards.len() >= MAX_REWARDS {
            self.step_rewards.pop_front();
        }
        self.step_rewards.push_back(reward);
    }

    #[must_use]
    pub fn get_action_stats(&self) -> &HashMap<usize, usize> {
        &self.action_stats
    }

    #[allow(clippy::cast_precision_loss)]
    pub fn draw_ui(&mut self, ui: &imgui::Ui) {
        if ui.button("Reset") {
            self.reset();
        }

        ui.text(format!("Current Episode: {}", self.get_episode()));
        ui.text(format!("Current Action: {}", self.action_selected));
        ui.text(format!("Steps: {}", self.step));
        ui.text(format!("Total Episodes: {}", self.get_episode()));
        ui.text(format!("Successful Episodes: {}", self.successful_episodes));
        ui.text(format!("Failed Episodes: {}", self.failed_episodes));
        ui.text(format!(
            "Success Rate: {:.2}%",
            self.get_success_rate() * 100.0
        ));

        ui.separator();
        ui.text("Episodic Learning Curve (Rolling Success Rate)");

        let curve = self.get_learning_curve(100);
        if curve.is_empty() {
            ui.text("Not enough data to display graph.");
        } else {
            ui.plot_lines("Success Rate", &curve)
                .graph_size([300.0, 100.0])
                .build();
        }

        ui.separator();
        ui.text("Step-Based Learning Curve (Rolling Avg Reward)");

        let curve = self.get_step_learning_curve(100);
        if curve.is_empty() {
            ui.text("Not enough data to display graph.");
        } else {
            ui.plot_lines("Reward", &curve)
                .graph_size([300.0, 100.0])
                .build();
        }

        ui.separator();
        ui.text("Action Usage");

        if self.action_stats.is_empty() {
            ui.text("No actions recorded yet.");
        } else {
            let sorted: BTreeMap<_, _> = self.action_stats.iter().collect();
            let max_count = *sorted.values().max().map_or(&1, |v| v) as f32;

            // Normalize and collect values
            let values: Vec<f32> = sorted.values().map(|&v| *v as f32 / max_count).collect();

            let label = "Action Usage (normalized)";
            ui.plot_histogram(label, &values)
                .graph_size([300.0, 100.0])
                .build();

            // Optional: print action IDs and counts
            for (&action, &count) in &sorted {
                ui.text(format!("Action {action}: {count}"));
                ui.same_line();
            }
        }
    }
}
