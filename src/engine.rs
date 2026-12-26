use std::ops::Index;


#[derive(Copy, Clone)]
pub enum Turn {
    Red = 1,
    Yellow = -1,
}

pub enum PlayerType {
    Player,
    AI,
}

pub enum ConnectFourMessage {
    Ok,
    ColumnFull,
    RedWin,
    YellowWin,
}


pub struct Board {
    tiles: [[i8; 6]; 7],
    tiles_mirror: [[i8; 6]; 7], //mirrored data for yellow in case yellow is an AI
    turn: Turn,
    player1: PlayerType,
    player2: PlayerType,
}
impl Board {
    /// Create a new board
    pub fn new(player1: PlayerType, player2: PlayerType) -> Self {
        return Board {
            tiles: [[0; 6]; 7],
            tiles_mirror: [[0; 6]; 7],
            turn: Turn::Red,
            player1,
            player2,
        }
    }

    /// Check whose turn it is
    pub fn whose_turn(&self) -> Turn {
        self.turn.clone()
    }

    /// Drop a piece into the board
    pub fn place(&mut self, column: usize) -> ConnectFourMessage {
        // get the open tile
        let Some(row) = self.tiles[column].iter().position(|&e| e == 0) else {
            return ConnectFourMessage::ColumnFull;
        };

        // set the tile
        let piece = self.turn as i8;
        self.tiles[column][row] = piece;
        self.tiles_mirror[column][row] = -piece; //mirrored

        // detect a winner
        if self.win_detection(column, row) {
            match self.turn {
                Turn::Red => ConnectFourMessage::RedWin,
                Turn::Yellow => ConnectFourMessage::YellowWin,
            }
        } else {
            ConnectFourMessage::Ok
        }
    }

    /// Check to see if the newly placed piece creates a win
    fn win_detection(&self, column: usize, row: usize) -> bool {
        let piece = self.tiles[column][row];

        // check vertically first
        if row > 2 && self.tiles[column][(row - 3)..=row].iter().all(|&e| e == piece) {
            return true;
        }

        // check 

        return false;
    }
}
