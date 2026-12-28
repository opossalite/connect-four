use crate::engine::{Board, ConnectFourMessage, Turn};



/// Game between two players, thin wrapper over the internal Board struct
pub struct GamePVP {
    board: Board,
}
impl GamePVP {
    pub fn new(turn: Turn) -> Self {
        GamePVP {
            board: Board::new(turn)
        }
    }

    /// Place a piece
    pub fn place(&mut self, column: usize, turn: Turn) -> ConnectFourMessage {
        self.board.place(column, turn)
    }

    /// Check whose turn it is
    pub fn whose_turn(&self) -> Turn {
        self.board.turn.clone()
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


/// Game between two AIs for training
pub struct GameEVE {

}
impl GameEVE {

}




