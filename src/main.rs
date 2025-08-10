use std::sync::{Arc, Mutex, RwLock};

use gameplay_programming_research_daxanius::{
    Simulation, Simulator,
    qlearning::QLearning,
    simulations::{
        ball_balance, catch_game, connect_four::ConnectFour, resource_game, snake::Snake,
        tic_tac_toe::TicTacToe, tile_merger, zombie_survival::ZombieSurvival,
    },
};
use raylib::prelude::*;
use raylib_imgui::RaylibGui;

struct App {
    simulator: Arc<Mutex<Simulator>>,
    simulations: Vec<Arc<RwLock<dyn Simulation + Send + Sync>>>,
    selected_sim: usize,
    steps_to_run: i32,
    episodes_to_run: i32,
}

impl App {
    fn new(simulator: Arc<Mutex<Simulator>>) -> Self {
        Self {
            simulator,
            steps_to_run: 1,
            episodes_to_run: 100,
            simulations: Vec::new(),
            selected_sim: 0,
        }
    }

    fn draw(&mut self, d: &mut RaylibDrawHandle) {
        let sim = self.simulator.lock().unwrap();
        sim.draw(d);
    }

    fn add_simulation(&mut self, sim: Arc<RwLock<dyn Simulation + Send + Sync>>) {
        self.simulations.push(sim);
    }

    #[allow(clippy::cast_sign_loss)]
    fn draw_ui(&mut self, ui: &imgui::Ui) {
        let window = ui.window("Simulator Control");
        if let Some(_token) = window.begin() {
            ui.text("Simulator");
            let mut sim = self.simulator.lock().unwrap();

            let running = sim.is_running();
            if running {
                ui.same_line();
                ui.text("(Running)");
                if ui.button("Stop") {
                    sim.stop_running();
                }
            }

            ui.disabled(running, || {
                if ui.button("Reset") {
                    sim.reset();
                }

                ui.same_line();
                if ui.button("Reset Episode") {
                    sim.reset_episode();
                }

                if let Some(_token) = ui.begin_combo(
                    "Simulation",
                    self.simulations[self.selected_sim]
                        .read()
                        .unwrap()
                        .get_name(),
                ) {
                    for (index, sim_arc) in self.simulations.iter().enumerate() {
                        let sim_name = sim_arc.read().unwrap().get_name();
                        let selected = self.selected_sim == index;

                        if ui.selectable_config(&sim_name).selected(selected).build() {
                            self.selected_sim = index;
                            let new_sim = sim_arc.clone();
                            sim.set_simulation(new_sim);
                        }

                        if selected {
                            ui.set_item_default_focus();
                        }
                    }
                }

                ui.input_int("Steps to Run", &mut self.steps_to_run)
                    .step(1)
                    .build();

                ui.same_line();
                if ui.button("Step") {
                    let sim = Arc::clone(&self.simulator);
                    Simulator::run_steps_threaded(sim, self.steps_to_run as usize);
                }

                ui.input_int("Episodes to Run", &mut self.episodes_to_run)
                    .step(1)
                    .build();

                ui.same_line();
                if ui.button("Run Episodes") && self.episodes_to_run > 0 {
                    let sim = Arc::clone(&self.simulator);
                    Simulator::run_episodes_threaded(sim, self.episodes_to_run as usize);
                }

                if ui.button("Run Indefinitely") {
                    let sim = Arc::clone(&self.simulator);
                    Simulator::run_indefinitely_threaded(sim);
                }

                ui.new_line();
                ui.separator();
            });

            sim.draw_ui(ui); // forward to Simulator's UI (e.g. stats, tabs)
        }
    }
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(800, 600)
        .resizable()
        .title("Q-Learning")
        .build();
    let mut gui = RaylibGui::new(&mut rl, &thread);

    let q = Arc::new(Mutex::new(QLearning::new(
        0.5, // exploration_rate
        0.5, // learning_rate
        0.5, // discount_factor
    )));

    let connect_four = Arc::new(RwLock::new(ConnectFour::default()));
    let zombie_survival = Arc::new(RwLock::new(ZombieSurvival::default()));
    let ball_balance = Arc::new(RwLock::new(ball_balance::BalancingBall::default()));
    let tic_tac_toe = Arc::new(RwLock::new(TicTacToe::default()));
    let snake = Arc::new(RwLock::new(Snake::default()));
    let catch_game = Arc::new(RwLock::new(catch_game::CatchGame::default()));
    let tile_merger = Arc::new(RwLock::new(tile_merger::TileMergeGame::default()));
    let resource_game = Arc::new(RwLock::new(resource_game::ResourceGame::default()));

    let context = Simulator::new(connect_four.clone(), q.clone());
    let mut app = App::new(Arc::new(Mutex::new(context)));

    // Add simulations to the app
    app.add_simulation(connect_four.clone());
    app.add_simulation(zombie_survival.clone());
    app.add_simulation(ball_balance.clone());
    app.add_simulation(tic_tac_toe.clone());
    app.add_simulation(snake.clone());
    app.add_simulation(catch_game.clone());
    app.add_simulation(tile_merger.clone());
    app.add_simulation(resource_game.clone());

    while !rl.window_should_close() {
        let ui = gui.begin(&mut rl);
        app.draw_ui(ui);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        app.draw(&mut d);

        gui.end();
    }
}
