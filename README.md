# The Applications of Q-Learning in Games
A reinforcement learning algorithm that adapts based on rewards given for actions taken within given states.

## Introduction
Starting off, I was looking into decision making structures for game-ai and other related subjects. However what seemed interesting to me was not having to tell it how to make decisions at all. I.e. it would learn to make the right decisions on its own.

After some Googling regarding "machine learning", I found a little technique known as Q-Learning. 

Invented in 1989 by Professor Chris Watkins as part of his Ph.D. thesis titled "Learning from Delayed Rewards.", Q-Learning is a reinforcement learning technique that makes decisions based on specific game states it learnt about. 

## Implementation
At its core, Q-Learning is fairly straightforward: you keep track of something called a Q-Table which stores a dictionary of all the states that the algorithm has discovered, and which actions are preferable for each of these states.

The actions and states can simply be represented with integers. If you have a game like tic-tac-to, you'd represent the current state of the game with a single integer. The algorithm can then pick an action mapped to the state based on its previously noted success rates for this state. Negative rewards mean an action is less preferable (it got punished), while positive rewards mean an action was successful. The rewards are represented using floating point numbers.

Since Q-Learning represents states with integers, this means you will have to abstract the entire state of your game into a single integer. The problem with this, is that the algorithm will see 50 health, as completely different from 51 health, it is a different state with different action mappings after all.

The trick here is to do what is called "bucketing" a value. Essentially you represent health in a significantly simpler way to the algorithm: low, medium, high. You abstract it into only relevant information without redundant noise in your states. The AI doesn't need to know the difference between 50 and 60 health, it just needs to know that it has medium health left. The human brain probably does something similar under the hood, you don't care about exact values, you just look at the general position of the red bar and make a decision based on that (and some other variables, of course).

If an action has not yet been taking while in a state, it will pick a random action to advance. To encourage learning and trying new actions, different values such as exploration can be tweaked. Exploration meaning the chance in which it takes a random action regardless of already knowing the results of each action in a state.

Do this over and over again until you have figured out enough state and action combinations for the AI to have figured out a marginally high win rate in the game (whatever you define to be a win rate).

Action weights are modified using the Q-Learning formula.

The learning rate determines how much new values / action results modify the existing Q-Table, a higher learning rate means newly learnt information has a larger impact on the existing model. 

The discount factor determines how important rewards are. This allows me to tell the model immediate rewards are more important, or future rewards are more important.

![Q-Learning Diagram](https://www.tutorialspoint.com/machine_learning/images/q_learning_algorithm.jpg)

For this Q-Learning experiment, I setup a Q-Learning project in Rust that is capable of switching to a few different mini-games. Each game implements a Simulation trait which allows the game to provide its possible actions, and reward / punish based on the game state (for example taking damage or losing results in a punishment).

This system makes it very easy for me to use the very same Q-Learning implementation and even learnt Q-Table to switch between games while the agent is learning, allowing us to see how it can adapt to different situations live.

I also use ImGui to provide control over the simulations and the simulations essentially play themselves (they're non intractable) by using a basic bot for some games (such as tic-tac-toe and connect four).

## Results
Since there are multiple games it can play, I will simply write down my observations of each game here in a structured way. Then in the conclusion we will discuss its strengths and weaknesses that I discovered / explored.

### Ball Balance
Ball balance is a simplification of a typical game used to test this system where it has to balance a pole. However I simplified the game by just having Q-Learning learn to keep a ball in the middle, but not providing a command to "do nothing", meaning it is always forced to push the ball in either the left or right direction.

The algorithm can learn this after about 5 episodes (full games) and reaches a high success rate. Even with exploration set to 50% (meaning 50% of the time it takes a random action). Reducing this to 0, will have us be stuck in a game for forever, since it never loses.

![Ball Balance Statistics](./images/ball_balance.png)

Looking at the Q-Table (saved in a json file), it clearly knows that if it's at the edge of the defined area (which is a clearly defined state), it should not move further outside of the edge. For example: the right edge means the action right has a preference of -10 (death).

### Catching Game
Adding a little more complexity to the games, I made a little ball catching game. Still relatively simple, but a bit more stateful. The game itself is very simple, a ball spawns randomly in the air in a grid, and falls down every tick. The AI controls a paddle and can move it left or right.

Similar to the ball balancing game, it learns to play this game quite quickly and effectively, with the main point of failure being the exploration rate making random decisions despite being fully trained (just set the exploration value lower for a 100% success rate).

![Catching Game Statistics](./images/ball_catch.png)

### Tic-Tac-Toe
Adding more actions and states to the field, I made a little tic-tac-toe game with a very basic bot that follows some Tic-Tac-Toe technique I found online. 

Pitting the AI against the bot, yields promising results. After a short training session, it learns the trick to a 100% win rate against my bot, as long as exploration is disabled. However, training takes a bit longer (since there's many more possibilities and actions to take).

![Tic-Tac-Toe statistics](./images/tic_tac_toe.png)

### Snake
I decided to go for a more ambitious game with a huge amount of possible states. Enter: snake. The AI can take 4 movement actions, and the game has a ton of of states. The length of the snake, the position, the apple / food position etc.

However, unfortunately due to the sheer amount of states it presents, the AI is not very effective in learning to play snake. Perhaps if I let it train for a day, or maybe even a week it would get better, however this would mean building up a huge Q-Table which requires a significant amount of computer memory.

Suffice to say that snake is **not** a good use-case for Q-Learning. Every state I present it with is seen as noise, and te agent just sort of wanders around aimlessly.

![Snake Statistics](./images/snake.png)

### Connect Four
I knew making it learn connect four was going to be a challenge considering the sheer amount of combinations connect four can have. Every combination simply representing a state. Nonetheless, I decided I wanted to see it try to play connect four.

The game itself uses a basic bot which may or may not have been partly written by ChatGPT because I was tired at that point and wanted to see it in action.

After training it for about an hour, I came bag to a baffling 1.5 gigabyte model that doesn't even nearly cover all states. However, it was capable of consistently beating my bot, with about a 98% success rate, depending on the settings. Not bad at all.

![Connect Four Statistics](./images/connect_four.png)

### Zombie Survival
I tried something different here by having the AI navigate obstacles in a grid while avoiding a zombie that chases it, and trying to reach and end goal. The closer the AI got to the goal, the higher the reward. The problem is that I kept regenerating the maze of obstacles every time the AI died. When I stopped doing that it started actually figuring out a (non-optimal) path to its goal, however the zombie was too fast and got in the way a lot of the times.

Since I can configure my games in ImGui, I decided to disable the zombie and maze-generation for every run, and lo-and-behold: it manages to navigate the obstacles after a couple runs, and always makes it to the end.

![Zombie Game Statistics](./images/zombie_game.png)

Disabling exploration makes the navigational success rate 100%, which is interesting and something I absolutely did not expect Q-Learning to be capable of doing.

## Conclusion
Through these experiments, it’s clear that Q-Learning can be highly effective in simple, well-defined environments where the number of states and actions is relatively low. In games like Ball Balance, Ball Catching, and Tic-Tac-Toe, Q-Learning quickly learns optimal strategies and consistently outperforms basic bots once exploration is reduced.

However, as the complexity of the game environment grows, such as in Snake and Connect Four, the limitations of Q-Learning become apparent. These games introduce a combinatorial explosion of states, making it impractical to rely solely on Q-Learning due to the immense size of the Q-Table and the prolonged training time required to achieve meaningful performance. In such cases, alternative reinforcement learning algorithms (like Deep Q-Networks) or hybrid approaches might be better suited, as they can generalize more effectively to large or continuous state spaces.

Ultimately, while Q-Learning is a great tool for learning decision-making in simple games, it’s important to recognize that it’s not a silver bullet. For more complex problems, combining Q-Learning with other techniques (like function approximation, pathfinding, or planning algorithms) is likely the best approach.

By understanding these strengths and weaknesses, we can better apply Q-Learning to appropriate game scenarios and identify where more advanced methods might be necessary. This experimentation has been a fun and insightful journey into how reinforcement learning algorithms adapt to different challenges, and it’s exciting to see just how capable a well-tuned Q-Learning implementation can be!

## Building The Project
To build the project, you will need to install the [Rust Toolchain](https://www.rust-lang.org/learn/get-started). Make sure you're on the latest version (such that it supports 2024 edition).

When that is done, navigate to the project in a command-line and run 

```bash
cargo run --release
```

Alternatively, open the project folder in VSCode with CodeLLDB installed, press F5, and let it automatically create a launch configuration (this will be in debug mode). 

That's it!

## References
[Wikipedia](https://en.wikipedia.org/wiki/Q-learning)
[GeeksForGeeks](https://www.geeksforgeeks.org/q-learning-in-python/)
[TutorialsPoint](https://www.tutorialspoint.com/machine_learning/machine_learning_q_learning.htm)
[DataCamp](https://www.datacamp.com/tutorial/introduction-q-learning-beginner-tutorial)