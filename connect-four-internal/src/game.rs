use godot::prelude::*;
use tyrosine::{Lineage, LineageConfig, Project};

use crate::engine::{self, Board, ConnectFourMessage, Turn};



/// Game between two players, thin wrapper over the internal Board struct
#[derive(GodotClass)]
#[class(no_init, base=RefCounted)]
pub struct GamePVP {
    board: Board,
}
#[godot_api]
impl GamePVP {
    #[func]
    pub fn create() -> Gd<Self> {
        Gd::from_object(GamePVP {
            board: Board::new(Turn::Red)
        })
    }

    /// Place a piece
    #[func]
    pub fn place(&mut self, column: i64, turn: Turn) -> ConnectFourMessage {
        let Ok(col) = usize::try_from(column) else {
            return ConnectFourMessage::InvalidColumn;
        };
        self.board.place(col, turn)
    }

    /// Check whose turn it is
    #[func]
    pub fn whose_turn(&self) -> Turn {
        self.board.turn.clone()
    }

    /// See if the given column is full
    #[func]
    pub fn is_column_full(&self, column: i64) -> bool {
        let Ok(col) = usize::try_from(column) else {
            return true; //just return that the column is full if they give us a meaningless number
        };
        if column > 6 {
            return true;
        }
        self.board.tiles[col][5] != 0
    }

    /// See if the game ended for any reason
    #[func]
    pub fn is_game_over(&self) -> bool {
        if let Some(_) = self.board.game_over {
            return true;
        }
        return false;
    }
}


/// Game between one player and an AI
pub struct GamePVE {
    board: Board,
}
impl GamePVE {
    pub fn new(turn: Turn) -> Self {
        let board = Board::new(turn);
        // need to see whose turn it is to determine if we should let the AI make the first move
        GamePVE {
            board: Board::new(turn)
        }
    }
}

/// Runs games between AIs for training purposes
#[derive(GodotClass)]
#[class(no_init, base=RefCounted)]
pub struct EvolutionManager {
    lineage: Lineage,
    generation_count: i64,
}
#[godot_api]
impl EvolutionManager {
    #[func]
    pub fn create() -> Gd<Self> {
        let proj = Project::named("connect-four").unwrap(); //just trust me bro
        //proj.
        let mut lineage = if proj.lineage_exists("master") {
            proj.lineage("master").unwrap() //lock in, homie
        } else {
            let config = LineageConfig::new(42, 7).species_stagnation_limit(None);
            proj.create_lineage("master", config).unwrap() //unwrap my balls
        };

        if lineage.num_evaluated() == 0 {
            // do a round without comparing against the previous champion first
        }

        Gd::from_object(EvolutionManager {
            lineage,
            generation_count: 0,
        })
    }

    /// Evolve one generation, returning results
    #[func]
    pub fn evolve_one_gen(&mut self) -> VarArray {

        // TODO

        // main evolution loop
        let cur = self.lineage.current();

        let example_game = engine::Board::new(Turn::Red);

        self.generation_count += 1;
        varray![self.generation_count, self.lineage.current().species().len() as i64]
    }
}




// use rayon::prelude::*;
// use tyrosine::{Generation, Network};
//
// use crate::engine::{Board, ConnectFourMessage, Turn};
//
// /// How many games each AI starts against random opponents.
// const GAMES_PER_AI: usize = 5;
//
// /// The column the network wants to play: its highest output among the columns that aren't full.
// /// Only call this while the game is running (then there is always an open column).
// pub fn choose_column(network: &Network, board: &Board) -> usize {
//     // The network always sees its own pieces as 1 and the opponent's as -1.
//     let tiles = match board.turn {
//         Turn::Red => &board.tiles,
//         Turn::Yellow => &board.tiles_mirror,
//     };
//     let mut inputs = [0.0; 42];
//     for (input, &tile) in inputs.iter_mut().zip(tiles.iter().flatten()) {
//         *input = f64::from(tile);
//     }
//     let mut outputs = [0.0; 7];
//     network.activate_into(&inputs, &mut outputs);
//
//     (0..7)
//         .filter(|&column| board.tiles[column][5] == 0)
//         .max_by(|&a, &b| outputs[a].total_cmp(&outputs[b]))
//         .expect("the game would be over if every column was full")
// }
//
// /// Play one game; red starts. Returns red's points: 1 for a win, 0.5 for a tie, 0 for a loss.
// /// Yellow's points are `1.0 - that`.
// fn play(red: &Network, yellow: &Network) -> f64 {
//     let mut board = Board::new(Turn::Red);
//     loop {
//         let turn = board.turn;
//         let player = if turn == Turn::Red { red } else { yellow };
//         match board.place(choose_column(player, &board), turn) {
//             ConnectFourMessage::Ok => {}
//             ConnectFourMessage::RedWin => return 1.0,
//             ConnectFourMessage::YellowWin => return 0.0,
//             ConnectFourMessage::Tie => return 0.5,
//             other => unreachable!("choose_column only picks legal moves: {other:?}"),
//         }
//     }
// }
//
// /// The fitness of every AI: its average points per game, from 0 to 1.
// pub fn score(generation: &Generation, champion: Option<&Network>) -> Vec<f64> {
//     let networks: Vec<&Network> = generation.networks().collect();
//     let count = networks.len();
//     assert!(count > 1, "an AI needs someone to play against");
//
//     // Draw the opponents before going parallel. The seed is the generation's number, so
//     // training gives the same results every time, on any number of cores.
//     let mut rng = fastrand::Rng::with_seed(generation.number());
//     let mut pairs = Vec::with_capacity(count * GAMES_PER_AI);
//     for ai in 0..count {
//         for _ in 0..GAMES_PER_AI {
//             // Anyone except itself.
//             let opponent = (ai + rng.usize(1..count)) % count;
//             pairs.push((ai, opponent));
//         }
//     }
//
//     // Play on all cores. `collect` keeps the order of `pairs`.
//     let results: Vec<f64> = pairs
//         .par_iter()
//         .map(|&(red, yellow)| play(networks[red], networks[yellow]))
//         .collect();
//
//     // Add up the points on one thread. Both players get theirs.
//     let mut points = vec![0.0; count];
//     let mut games = vec![0.0; count];
//     for (&(red, yellow), &result) in pairs.iter().zip(&results) {
//         points[red] += result;
//         points[yellow] += 1.0 - result;
//         games[red] += 1.0;
//         games[yellow] += 1.0;
//     }
//
//     // One round against the last champion: a game as red and a game as yellow.
//     if let Some(champion) = champion {
//         let results: Vec<f64> = networks
//             .par_iter()
//             .map(|ai| play(ai, champion) + (1.0 - play(champion, ai)))
//             .collect();
//         for (ai, result) in results.into_iter().enumerate() {
//             points[ai] += result;
//             games[ai] += 2.0;
//         }
//     }
//
//     // Popular opponents play more games, so compare averages instead of totals.
//     points.iter().zip(&games).map(|(p, g)| p / g).collect()
// }
//
// ---------- src/game.rs: these imports, and this in place of EvolutionManager ----------
//
// use tyrosine::{Lineage, LineageConfig, Network, Project};
//
// use crate::engine::{Board, ConnectFourMessage, Turn};
// use crate::training;
//
// /// Runs games between AIs for training purposes
// #[derive(GodotClass)]
// #[class(no_init, base=RefCounted)]
// pub struct EvolutionManager {
//     lineage: Lineage,
// }
// #[godot_api]
// impl EvolutionManager {
//     #[func]
//     pub fn create() -> Gd<Self> {
//         let proj = Project::named("connect-four").unwrap(); //just trust me bro
//         let lineage = if proj.lineage_exists("master") {
//             proj.lineage("master").unwrap() //lock in, homie
//         } else {
//             let config = LineageConfig::new(42, 7).species_stagnation_limit(None);
//             proj.create_lineage("master", config).unwrap() //unwrap my balls
//         };
//         Gd::from_object(EvolutionManager { lineage })
//     }
//
//     /// Evolve one generation. Returns [generations so far, number of species, best fitness]
//     #[func]
//     pub fn evolve_one_gen(&mut self) -> VarArray {
//         // The best AI of the last generation, unless this is the first one
//         let champion: Option<Network> = match self.lineage.num_evaluated() {
//             0 => None,
//             n => {
//                 let last = self.lineage.generation(n - 1).unwrap();
//                 last.best().map(|ai| ai.network().clone())
//             }
//         };
//
//         let fitness = training::score(self.lineage.current(), champion.as_ref());
//         let summary = self.lineage.evolve(&fitness).unwrap(); // saves, then breeds the next one
//
//         varray![
//             self.lineage.num_evaluated() as i64,
//             summary.num_species as i64,
//             summary.best_fitness
//         ]
//     }
// }
