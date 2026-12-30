use godot::prelude::*;
use tyrosine::{Lineage, LineageConfig, Project};

use crate::engine::{Board, ConnectFourMessage, Turn};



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
        let config = LineageConfig::new(42, 7).species_stagnation_limit(None);
        let lineage = proj.create_lineage(config).unwrap(); //lock in, homie

        Gd::from_object(EvolutionManager {
            lineage,
            generation_count: 0,
        })
    }

    /// Evolve one generation, returning results
    #[func]
    pub fn evolve_one_gen(&mut self) -> VarArray {
        // TODO

        self.generation_count += 1;
        varray![self.generation_count, self.lineage.current().species().len() as i64]
    }
}





