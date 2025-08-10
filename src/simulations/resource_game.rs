use crate::{Simulation, SimulationState};
use rand::Rng;
use rand::seq::IndexedRandom; // Use SliceRandom for .choose()
use raylib::prelude::*;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::hash::{Hash, Hasher}; // For Node comparison

// --- Supporting Structures for A* Pathfinding ---

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Tile {
    Empty,
    Food,
    Enemy,
    Player,
    Wall, // Added Wall tile
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Node {
    x: i32,
    y: i32,
    g_score: i32, // Cost from start node to current node
    f_score: i32, // Estimated total cost from start to goal (g_score + heuristic)
}

// Implement Ord and PartialOrd for Node to use with BinaryHeap (min-heap)
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        // We want a min-heap, so we invert the order for f_score
        other
            .f_score
            .cmp(&self.f_score)
            .then_with(|| self.g_score.cmp(&other.g_score)) // Tie-breaker: prefer lower g_score
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// --- Game Structures ---

#[derive(Clone)]
struct Entity {
    x: i32,
    y: i32,
    hunger: i32,
    stamina: i32,
}

#[derive(Clone)]
struct Enemy {
    x: i32,
    y: i32,
    // Add health or other properties if needed for more complex combat
}

#[derive(Clone)]
pub struct ResourceGame {
    grid_size: i32,
    grid: Vec<Vec<Tile>>,
    player: Entity,
    enemies: Vec<Enemy>,
    food_positions: HashSet<(i32, i32)>,
    hunger_threshold: i32, // Player fails if hunger drops to or below this
    success_hunger: i32,   // Player succeeds if hunger reaches or exceeds this
    steps: usize,
    terminal: Option<SimulationState>,
    difficulty_easy: bool,
    last_reward: f64,
}

impl Default for ResourceGame {
    #[allow(clippy::cast_sign_loss)]
    fn default() -> Self {
        let grid_size = 10;
        let mut grid = vec![vec![Tile::Empty; grid_size as usize]; grid_size as usize];

        let player = Entity {
            x: 0,
            y: 0,
            hunger: 20,
            stamina: 10,
        };
        grid[0][0] = Tile::Player;

        let mut food_positions = HashSet::new();
        let mut rng = rand::rng(); // Use thread_rng for random generation

        // Difficulty settings (can be controlled externally or evolve)
        let easy_mode = true;
        let food_count = if easy_mode { 15 } else { 10 };
        let enemy_count = if easy_mode { 1 } else { 3 };
        let wall_count = if easy_mode { 2 } else { 5 }; // Add some walls

        // Place Walls
        for _ in 0..wall_count {
            let (x, y) = loop {
                let x = rng.random_range(0..grid_size);
                let y = rng.random_range(0..grid_size);
                if grid[y as usize][x as usize] == Tile::Empty && (x != player.x || y != player.y) {
                    break (x, y);
                }
            };
            grid[y as usize][x as usize] = Tile::Wall;
        }

        // Place Food
        for _ in 0..food_count {
            let (x, y) = loop {
                let x = rng.random_range(0..grid_size);
                let y = rng.random_range(0..grid_size);
                if grid[y as usize][x as usize] == Tile::Empty {
                    break (x, y);
                }
            };
            grid[y as usize][x as usize] = Tile::Food;
            food_positions.insert((x, y));
        }

        // Place Enemies
        let mut enemies = Vec::new();
        for _ in 0..enemy_count {
            let (x, y) = loop {
                let x = rng.random_range(0..grid_size);
                let y = rng.random_range(0..grid_size);
                // Ensure enemy is not on player or food, and not on a wall
                if grid[y as usize][x as usize] == Tile::Empty {
                    break (x, y);
                }
            };
            grid[y as usize][x as usize] = Tile::Enemy;
            enemies.push(Enemy { x, y });
        }

        Self {
            grid_size,
            grid,
            player,
            enemies,
            food_positions,
            hunger_threshold: 0,
            success_hunger: 40, // Base success hunger
            steps: 0,
            terminal: None,
            difficulty_easy: easy_mode,
            last_reward: 0.0,
        }
    }
}

impl Simulation for ResourceGame {
    fn get_name(&self) -> String {
        "Resource Gathering Survival".to_string()
    }

    fn get_description(&self) -> String {
        "Survive by gathering food, avoiding/defeating enemies. AI chooses high-level actions like 'gather', 'move towards food', 'run away', or 'attack'.".to_string()
    }

    fn get_state(&self) -> SimulationState {
        self.terminal.unwrap_or(SimulationState::Continue)
    }

    #[allow(clippy::cast_sign_loss)]
    fn get_state_id(&self) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        let mut hasher = DefaultHasher::new();

        let px = self.player.x;
        let py = self.player.y;

        // Discretize hunger
        let hunger_bucket = match self.player.hunger {
            h if h < 5 => 0,  // Critical hunger (cannot attack)
            h if h < 10 => 1, // Low hunger (can attack, but risky)
            h if h < 20 => 2, // Medium hunger
            _ => 3,           // High hunger
        };

        // Discretize stamina
        let stamina_bucket = match self.player.stamina {
            0 => 0,          // No stamina
            s if s < 3 => 1, // Low stamina (cannot attack, limited movement)
            s if s < 7 => 2, // Medium stamina
            _ => 3,          // High stamina (increased granularity for stamina)
        };

        // Closest food distance
        let food_dist_bucket = match self.get_closest_target_distance(Tile::Food) {
            Some(0) => 0,                 // Should not happen if player is on Tile::Player
            Some(1) => 1,                 // Adjacent
            Some(dist) if dist <= 3 => 2, // Very close
            Some(dist) if dist <= 6 => 3, // Moderately close
            Some(_) => 4,                 // Far away
            None => 5,                    // No food on map
        };

        // Closest enemy distance
        let enemy_dist_bucket = match self.get_closest_target_distance(Tile::Enemy) {
            Some(0) => 0, // Enemy on player's tile (should not happen if game rules are strict)
            Some(1) => 1, // Adjacent
            Some(dist) if dist <= 3 => 2, // Very close
            Some(dist) if dist <= 6 => 3, // Moderately close
            Some(_) => 4, // Far away
            None => 5,    // No enemies on map
        };

        // Count of adjacent food (0, 1, 2+)
        let mut adjacent_food_count = 0;
        // Count of adjacent enemies (0, 1, 2+)
        let mut adjacent_enemy_count = 0;
        // Count of adjacent walls (0, 1, 2+) - important for pathing/avoidance
        let mut adjacent_wall_count = 0;

        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue; // Exclude player's own tile
                }

                let nx = px + dx;
                let ny = py + dy;

                if nx >= 0 && nx < self.grid_size && ny >= 0 && ny < self.grid_size {
                    match self.grid[ny as usize].get(nx as usize) {
                        Some(Tile::Food) => adjacent_food_count += 1,
                        Some(Tile::Enemy) => adjacent_enemy_count += 1,
                        Some(Tile::Wall) => adjacent_wall_count += 1,
                        _ => {}
                    }
                } else {
                    // Treat out-of-bounds as a wall for adjacent purposes (e.g., edge of map)
                    adjacent_wall_count += 1;
                }
            }
        }

        // Clamp adjacent counts to a max bucket if they can be very high
        let adjacent_food_bucket = adjacent_food_count.min(2); // 0, 1, 2+
        let adjacent_enemy_bucket = adjacent_enemy_count.min(2); // 0, 1, 2+
        let adjacent_wall_bucket = adjacent_wall_count.min(2); // 0, 1, 2+

        // Determine if player can attack (already exists, but important context)
        let can_attack =
            self.player.hunger >= 5 && self.player.stamina >= 2 && adjacent_enemy_count > 0;

        // Total food and enemy counts (global perspective)
        let total_food_bucket = self.food_positions.len().min(4); // 0, 1, 2, 3, 4+
        let total_enemy_bucket = self.enemies.len().min(2); // 0, 1, 2+

        // Hash all components to form a unique state ID
        hunger_bucket.hash(&mut hasher);
        stamina_bucket.hash(&mut hasher);
        food_dist_bucket.hash(&mut hasher);
        enemy_dist_bucket.hash(&mut hasher);
        adjacent_food_bucket.hash(&mut hasher);
        adjacent_enemy_bucket.hash(&mut hasher);
        adjacent_wall_bucket.hash(&mut hasher); // New
        can_attack.hash(&mut hasher);
        total_food_bucket.hash(&mut hasher); // New
        total_enemy_bucket.hash(&mut hasher); // New

        hasher.finish()
    }

    fn get_reward(&self) -> f64 {
        if let Some(SimulationState::TerminalSuccess) = self.terminal {
            // High reward for winning
            100.0
        } else if let Some(SimulationState::TerminalFailure) = self.terminal {
            // High penalty for losing
            -100.0
        } else {
            // Small positive reward for staying alive (hunger above threshold)
            // Combined with specific action rewards
            let alive_reward = 0.1;
            let hunger_bonus = f64::from(self.player.hunger) * 0.05; // Reward for higher hunger

            alive_reward + hunger_bonus + self.last_reward
        }
    }

    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn update(&mut self) {
        self.steps += 1;

        // Enemy movement (simple: move randomly or towards player if close)
        let mut rng = rand::rng();
        let player_pos = (self.player.x, self.player.y);
        let mut new_enemy_positions = Vec::new();

        // Temporarily clear enemy positions from grid to avoid self-collision issues during movement calculation
        for enemy in &self.enemies {
            if self.grid[enemy.y as usize][enemy.x as usize] == Tile::Enemy {
                self.grid[enemy.y as usize][enemy.x as usize] = Tile::Empty;
            }
        }

        for enemy in &self.enemies {
            let current_enemy_pos = (enemy.x, enemy.y);
            let mut moved = false;
            let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];

            // Try to move towards player if close enough
            let dist_to_player = Self::heuristic(current_enemy_pos, player_pos);
            if dist_to_player <= 3 {
                // Enemies within 3 steps try to chase
                // Path to player, avoiding walls and other enemies (passing through food/empty is fine)
                if let Some(path) = self.find_path(current_enemy_pos, player_pos, true, true) {
                    if let Some(next_step) = path.first() {
                        // Take the first step
                        let (nx, ny) = *next_step;
                        // Final check to prevent moving onto another enemy's *new* position if already calculated
                        // This simplistic check might cause enemies to get stuck if many path to the same spot.
                        // A more robust solution involves a turn-based system where all agents plan, then execute.
                        let is_target_already_occupied_by_another_enemy = new_enemy_positions
                            .iter()
                            .any(|e: &Enemy| e.x == nx && e.y == ny);
                        if !is_target_already_occupied_by_another_enemy {
                            new_enemy_positions.push(Enemy { x: nx, y: ny });
                            moved = true;
                        }
                    }
                }
            }

            // If not chasing or path failed, move randomly
            if !moved {
                let mut attempts = 0;
                while attempts < 4 {
                    // Try a few random moves
                    let (dx, dy) = *directions.choose(&mut rng).unwrap();
                    let nx = (enemy.x + dx).clamp(0, self.grid_size - 1);
                    let ny = (enemy.y + dy).clamp(0, self.grid_size - 1);

                    // Validate random move
                    let is_target_already_occupied_by_another_enemy =
                        new_enemy_positions.iter().any(|e| e.x == nx && e.y == ny);
                    if self.grid[ny as usize][nx as usize] != Tile::Wall
                        && self.grid[ny as usize][nx as usize] != Tile::Player
                        && !is_target_already_occupied_by_another_enemy
                    {
                        new_enemy_positions.push(Enemy { x: nx, y: ny });
                        moved = true;
                        break;
                    }
                    attempts += 1;
                }
                if !moved {
                    // If still couldn't move after attempts, stay put
                    new_enemy_positions.push(enemy.clone());
                }
            }
        }
        self.enemies = new_enemy_positions;

        // Update enemy positions on grid AFTER all enemies have calculated their new positions
        for enemy in &self.enemies {
            self.grid[enemy.y as usize][enemy.x as usize] = Tile::Enemy;
        }

        // Check for enemy attack on player AFTER enemy movement
        for enemy in &self.enemies {
            if (enemy.x - self.player.x).abs() + (enemy.y - self.player.y).abs() == 1 {
                self.player.hunger -= 3; // Player takes damage
                self.last_reward -= 5.0; // Significant penalty for being attacked
                break; // Only one enemy can attack per step
            }
        }

        // Check terminal conditions
        if self.player.hunger <= self.hunger_threshold {
            self.terminal = Some(SimulationState::TerminalFailure);
        } else if self.player.hunger >= self.success_hunger {
            self.terminal = Some(SimulationState::TerminalSuccess);
        }
    }

    #[allow(clippy::cast_sign_loss)]
    fn reset(&mut self) {
        // Adjust difficulty based on past performance, but keep it within limits
        if self.difficulty_easy && self.success_hunger < 60 {
            // Max easy hunger
            self.success_hunger += 5;
            if self.success_hunger >= 60 {
                // Transition to hard mode when target reached
                self.difficulty_easy = false;
            }
        } else if !self.difficulty_easy && self.success_hunger > 40 {
            // Reset hard mode to base
            // Could also increase success_hunger for hard mode over time
            self.success_hunger = 40;
        }

        // Reset game state manually
        self.grid = vec![vec![Tile::Empty; self.grid_size as usize]; self.grid_size as usize];
        self.player = Entity {
            x: 0,
            y: 0,
            hunger: 20,
            stamina: 10,
        };
        self.grid[0][0] = Tile::Player;
        self.food_positions.clear();
        self.enemies.clear();
        self.steps = 0;
        self.terminal = None;
        self.last_reward = 0.0;

        let mut rng = rand::rng();

        let food_count = if self.difficulty_easy { 15 } else { 10 };
        let enemy_count = if self.difficulty_easy { 1 } else { 3 };
        let wall_count = if self.difficulty_easy { 2 } else { 5 };

        // Place Walls
        for _ in 0..wall_count {
            let (x, y) = loop {
                let x = rng.random_range(0..self.grid_size);
                let y = rng.random_range(0..self.grid_size);
                if self.grid[y as usize][x as usize] == Tile::Empty
                    && (x != self.player.x || y != self.player.y)
                {
                    break (x, y);
                }
            };
            self.grid[y as usize][x as usize] = Tile::Wall;
        }

        // Place Food
        for _ in 0..food_count {
            let (x, y) = loop {
                let x = rng.random_range(0..self.grid_size);
                let y = rng.random_range(0..self.grid_size);
                if self.grid[y as usize][x as usize] == Tile::Empty {
                    break (x, y);
                }
            };
            self.grid[y as usize][x as usize] = Tile::Food;
            self.food_positions.insert((x, y));
        }

        // Place Enemies
        for _ in 0..enemy_count {
            let (x, y) = loop {
                let x = rng.random_range(0..self.grid_size);
                let y = rng.random_range(0..self.grid_size);
                if self.grid[y as usize][x as usize] == Tile::Empty {
                    break (x, y);
                }
            };
            self.grid[y as usize][x as usize] = Tile::Enemy;
            self.enemies.push(Enemy { x, y });
        }
    }

    fn get_action_count(&self) -> usize {
        // Gather, MoveTowardsFood, MoveAwayFromEnemy, Attack
        4
    }

    fn run_action(&mut self, action: usize) {
        let mut reward = 0.0;

        // Player always loses 1 hunger per step, regardless of action
        self.player.hunger -= 1;
        // Player regenerates 1 stamina per step, up to max 10
        self.player.stamina = (self.player.stamina + 1).min(10);

        match action {
            0 => reward += self.gather(),
            1 => reward += self.move_towards_food(),
            2 => reward += self.move_away_from_enemy(),
            3 => reward += self.attack(),
            _ => { /* Invalid action, possibly add a penalty */ }
        }

        self.last_reward = reward;
        self.update(); // Update game state including enemy movement and terminal checks
    }

    #[allow(clippy::cast_sign_loss)]
    fn draw(&self, d: &mut RaylibDrawHandle) {
        let cell_size = 40;
        for y in 0..self.grid_size {
            for x in 0..self.grid_size {
                let screen_x = x * cell_size;
                let screen_y = y * cell_size;

                let tile = self.grid[y as usize][x as usize];
                let color = match tile {
                    Tile::Empty => Color::DARKGRAY,
                    Tile::Food => Color::GREEN,
                    Tile::Enemy => Color::RED,
                    Tile::Player => Color::BLUE,
                    Tile::Wall => Color::BROWN,
                };
                d.draw_rectangle(screen_x, screen_y, cell_size, cell_size, color);
                d.draw_rectangle_lines(screen_x, screen_y, cell_size, cell_size, Color::BLACK);
            }
        }
    }

    fn draw_ui(&mut self, ui: &imgui::Ui) {
        ui.text(format!("Hunger: {}", self.player.hunger));
        ui.text(format!("Stamina: {}", self.player.stamina));
        ui.text(format!("Steps: {}", self.steps));
        ui.text(format!("Target Hunger: {}", self.success_hunger));
        ui.text(format!(
            "Difficulty: {}",
            if self.difficulty_easy { "Easy" } else { "Hard" }
        ));
        ui.text(format!("Last Reward: {:.2}", self.last_reward));

        // Allow changing grid size for next reset
        let mut current_grid_size = self.grid_size;
        if ui.slider("Grid Size (next reset)", 5, 20, &mut current_grid_size) {
            self.grid_size = current_grid_size;
        }

        // Allow changing success hunger for next reset
        let mut current_success_hunger = self.success_hunger;
        if ui.slider(
            "Success Hunger (next reset)",
            10,
            100,
            &mut current_success_hunger,
        ) {
            self.success_hunger = current_success_hunger;
        }

        ui.checkbox("Easy Mode (next reset)", &mut self.difficulty_easy);
    }
}

// --- ResourceGame Specific Logic ---
impl ResourceGame {
    // Manhattan distance heuristic for A*
    fn heuristic(a: (i32, i32), b: (i32, i32)) -> i32 {
        (a.0 - b.0).abs() + (a.1 - b.1).abs()
    }

    // A* Pathfinding function
    // `avoid_obstacles`: If true, treats Walls and Enemies as obstacles.
    // `avoid_other_enemies`: If true, enemies will avoid other enemies (useful for their own pathing).
    #[allow(clippy::cast_sign_loss)]
    fn find_path(
        &self,
        start: (i32, i32),
        goal: (i32, i32),
        avoid_obstacles: bool,
        avoid_other_enemies: bool,
    ) -> Option<Vec<(i32, i32)>> {
        let mut open_set = BinaryHeap::new();
        let mut came_from: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
        let mut g_score: HashMap<(i32, i32), i32> = HashMap::new();

        g_score.insert(start, 0);
        open_set.push(Node {
            x: start.0,
            y: start.1,
            g_score: 0,
            f_score: Self::heuristic(start, goal),
        });

        let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)]; // Up, Down, Left, Right

        while let Some(current_node) = open_set.pop() {
            let current_pos = (current_node.x, current_node.y);

            // If we've already found a better path to this node, skip
            if current_node.g_score > *g_score.get(&current_pos).unwrap_or(&i32::MAX) {
                continue;
            }

            if current_pos == goal {
                let mut path = Vec::new();
                let mut temp = current_pos;
                while temp != start {
                    path.push(temp);
                    // This unwrap is safe because if we reached the goal, a path must exist.
                    temp = *came_from
                        .get(&temp)
                        .expect("Path reconstruction error: current_pos not in came_from");
                }
                path.reverse();
                return Some(path);
            }

            for (dx, dy) in &directions {
                let neighbor_x = current_node.x + dx;
                let neighbor_y = current_node.y + dy;
                let neighbor_pos = (neighbor_x, neighbor_y);

                // Check bounds
                if neighbor_x < 0
                    || neighbor_x >= self.grid_size
                    || neighbor_y < 0
                    || neighbor_y >= self.grid_size
                {
                    continue;
                }

                let tile = self.grid[neighbor_y as usize][neighbor_x as usize];

                // Obstacle avoidance logic
                if avoid_obstacles {
                    if tile == Tile::Wall {
                        continue; // Cannot move through walls
                    }
                    // For player, enemies are obstacles if pathfinding aims to avoid them
                    // If the goal *is* an enemy, allow pathing to it.
                    if tile == Tile::Enemy && neighbor_pos != goal {
                        continue;
                    }
                    // Player itself is an obstacle for other entities pathing through
                    if tile == Tile::Player && neighbor_pos != goal {
                        continue;
                    }
                }

                if avoid_other_enemies {
                    // For enemies, they might avoid other enemies (only applies to enemies)
                    if tile == Tile::Enemy && neighbor_pos != goal {
                        // If goal is an enemy, allow pathing to it
                        // Check if the tile is occupied by an *another* enemy (not the one pathing)
                        let is_another_enemy = self
                            .enemies
                            .iter()
                            .filter(|&e| (e.x, e.y) != start) // Exclude the pathing enemy's start position
                            .any(|e| (e.x, e.y) == neighbor_pos);
                        if is_another_enemy {
                            continue;
                        }
                    }
                }

                let tentative_g_score = current_node.g_score + 1; // Each step costs 1

                if tentative_g_score < *g_score.get(&neighbor_pos).unwrap_or(&i32::MAX) {
                    came_from.insert(neighbor_pos, current_pos);
                    g_score.insert(neighbor_pos, tentative_g_score);
                    let f_score = tentative_g_score + Self::heuristic(neighbor_pos, goal);
                    open_set.push(Node {
                        x: neighbor_x,
                        y: neighbor_y,
                        g_score: tentative_g_score,
                        f_score,
                    });
                }
            }
        }
        None // No path found
    }

    #[allow(clippy::cast_sign_loss)]
    fn gather(&mut self) -> f64 {
        let (px, py) = (self.player.x, self.player.y);
        let mut found = false;
        let mut reward = -0.2; // Small penalty for trying to gather if no food is present

        for dx in -1..=1 {
            for dy in -1..=1 {
                if (dx != 0 || dy != 0) // Only adjacent cells, not current
                    && self.player.stamina > 0
                // Gathering costs stamina
                {
                    let nx = px + dx;
                    let ny = py + dy;
                    if nx >= 0
                        && nx < self.grid_size
                        && ny >= 0
                        && ny < self.grid_size
                        && self.grid[ny as usize][nx as usize] == Tile::Food
                    {
                        self.grid[ny as usize][nx as usize] = Tile::Empty;
                        self.food_positions.remove(&(nx, ny));
                        self.player.hunger += 10;
                        self.player.stamina -= 1; // Stamina cost
                        found = true;
                        reward = 5.0; // Significant reward for successful gather
                        break;
                    }
                }
            }
            if found {
                break;
            }
        }
        reward
    }

    #[allow(clippy::cast_sign_loss)]
    fn move_towards_food(&mut self) -> f64 {
        if self.food_positions.is_empty() {
            return -0.5; // Penalty for trying to move to non-existent food
        }
        if self.player.stamina == 0 {
            return -0.3; // Penalty for trying to move without stamina
        }

        let player_pos = (self.player.x, self.player.y);
        let mut closest_food_target: Option<(i32, i32)> = None;
        let mut min_dist = i32::MAX;

        for &food_pos in &self.food_positions {
            let dist = Self::heuristic(player_pos, food_pos);
            if dist < min_dist {
                min_dist = dist;
                closest_food_target = Some(food_pos);
            }
        }

        if let Some(target_food) = closest_food_target {
            // Find path avoiding walls and enemies (player pathing)
            if let Some(path) = self.find_path(player_pos, target_food, true, false) {
                if let Some(next_step) = path.first() {
                    let (nx, ny) = *next_step;
                    // Check if the next step is valid for the player (not a wall, not an enemy)
                    let target_tile = self.grid[ny as usize][nx as usize];
                    if target_tile != Tile::Wall && target_tile != Tile::Enemy {
                        self.grid[self.player.y as usize][self.player.x as usize] = Tile::Empty;
                        self.player.x = nx;
                        self.player.y = ny;
                        self.grid[ny as usize][nx as usize] = Tile::Player;
                        self.player.stamina -= 1; // Stamina cost
                        let reward_for_move = 1.0; // Base reward for moving towards food
                        // Reward scaling based on distance reduction
                        let new_dist = Self::heuristic((nx, ny), target_food);
                        if new_dist < min_dist {
                            return reward_for_move + 0.5; // Extra bonus for successful distance reduction
                        }
                        // If the move didn't reduce distance, it means we're probably going around an obstacle
                        // This is still a valid move, but less efficient.
                        return reward_for_move - 0.2;
                    }
                    // Pathfinding said it was valid, but actual move check failed (e.g. enemy moved onto path)
                    return -1.0; // Penalty for failed move
                }
            }
        }
        -1.0 // Larger penalty if no path found or unable to move
    }

    #[allow(clippy::cast_sign_loss)]
    fn move_away_from_enemy(&mut self) -> f64 {
        if self.enemies.is_empty() {
            return -0.1; // Small penalty for trying to run from non-existent enemies
        }
        if self.player.stamina == 0 {
            return -0.3; // Penalty for trying to move without stamina
        }

        let player_pos = (self.player.x, self.player.y);
        let mut closest_enemy_pos: Option<(i32, i32)> = None;
        let mut min_dist_to_enemy = i32::MAX;

        for enemy in &self.enemies {
            let enemy_pos = (enemy.x, enemy.y);
            let dist = Self::heuristic(player_pos, enemy_pos);
            if dist < min_dist_to_enemy {
                min_dist_to_enemy = dist;
                closest_enemy_pos = Some(enemy_pos);
            }
        }

        if let Some(enemy_target) = closest_enemy_pos {
            let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];
            let mut best_move: Option<(i32, i32)> = None;
            let mut max_new_dist = -1; // Initialize with a small value

            for (dx, dy) in &directions {
                let nx = self.player.x + dx;
                let ny = self.player.y + dy;

                if nx >= 0 && nx < self.grid_size && ny >= 0 && ny < self.grid_size {
                    let target_tile = self.grid[ny as usize][nx as usize];
                    // Player cannot move into walls or other enemies
                    let is_target_an_enemy = self.enemies.iter().any(|e| (e.x, e.y) == (nx, ny));

                    if target_tile != Tile::Wall && !is_target_an_enemy {
                        let new_dist = Self::heuristic((nx, ny), enemy_target);
                        if new_dist > max_new_dist {
                            // Prioritize moves that increase distance
                            max_new_dist = new_dist;
                            best_move = Some((nx, ny));
                        }
                    }
                }
            }

            if let Some((nx, ny)) = best_move {
                self.grid[self.player.y as usize][self.player.x as usize] = Tile::Empty;
                self.player.x = nx;
                self.player.y = ny;
                self.grid[ny as usize][nx as usize] = Tile::Player;
                self.player.stamina -= 1; // Stamina cost

                let reward_for_move = 0.8; // Base positive reward for moving away from enemy
                if max_new_dist > min_dist_to_enemy {
                    return reward_for_move + 0.5; // Bonus for increasing distance
                }
                return reward_for_move - 0.2; // Penalty if move didn't increase distance (stuck, or only moved parallel)
            }
        }
        -0.8 // Larger penalty if unable to move away
    }

    #[allow(clippy::cast_sign_loss)]
    fn attack(&mut self) -> f64 {
        if self.player.hunger < 5 {
            return -2.0; // Significant penalty if trying to attack without enough hunger
        }
        if self.player.stamina < 2 {
            // Attack costs 2 stamina
            return -1.0; // Penalty for trying to attack without enough stamina
        }

        let (px, py) = (self.player.x, self.player.y);
        let mut attacked = false;
        let mut reward = -0.5; // Default penalty for an unsuccessful or wasted attack

        let mut enemies_to_remove_indices = Vec::new();

        // Find enemies within 1 cell (Manhattan distance)
        for i in 0..self.enemies.len() {
            let enemy = &self.enemies[i];
            if Self::heuristic((px, py), (enemy.x, enemy.y)) == 1 {
                self.grid[enemy.y as usize][enemy.x as usize] = Tile::Empty; // Remove enemy from grid
                enemies_to_remove_indices.push(i);
                attacked = true;
                break; // Attack only one enemy per action
            }
        }

        // Remove attacked enemies (iterate backwards to avoid index issues)
        for &index in enemies_to_remove_indices.iter().rev() {
            self.enemies.remove(index);
        }

        if attacked {
            self.player.hunger -= 5; // Hunger cost for attacking
            self.player.stamina -= 2; // Stamina cost for attacking
            reward = 15.0; // High reward for successfully defeating an enemy
        }
        reward
    }

    fn get_manhattan_distance(p1: (i32, i32), p2: (i32, i32)) -> i32 {
        (p1.0 - p2.0).abs() + (p1.1 - p2.1).abs()
    }

    fn get_closest_target_distance(&self, target_type: Tile) -> Option<i32> {
        let player_pos = (self.player.x, self.player.y);
        let mut min_dist = i32::MAX;
        let mut found_target = false;

        match target_type {
            Tile::Food => {
                for &food_pos in &self.food_positions {
                    let dist = Self::get_manhattan_distance(player_pos, food_pos);
                    if dist < min_dist {
                        min_dist = dist;
                        found_target = true;
                    }
                }
            }
            Tile::Enemy => {
                for enemy in &self.enemies {
                    let enemy_pos = (enemy.x, enemy.y);
                    let dist = Self::get_manhattan_distance(player_pos, enemy_pos);
                    if dist < min_dist {
                        min_dist = dist;
                        found_target = true;
                    }
                }
            }
            _ => return None, // Not a valid target type for this function
        }

        if found_target { Some(min_dist) } else { None }
    }
}
