

#[derive(Copy, Clone)]
pub enum Turn {
    Red = 1,
    Yellow = -1,
}

pub enum PlayerType {
    Player,
    AI,
}

#[derive(Clone, Copy)]
pub enum ConnectFourMessage {
    Ok,
    ColumnFull,
    InvalidColumn,
    RedWin,
    YellowWin,
    Tie,
}


pub struct Board {
    tiles: [[i8; 6]; 7],
    tiles_mirror: [[i8; 6]; 7], //mirrored data for yellow in case yellow is an AI
    turn: Turn,
    player1: PlayerType,
    player2: PlayerType,
    game_over: Option<ConnectFourMessage>,
}
impl Board {
    /// Create a new board
    pub fn new(player1: PlayerType, player2: PlayerType) -> Self {
        Self::new_with_turn(player1, player2, Turn::Red)
    }

    pub fn new_with_turn(player1: PlayerType, player2: PlayerType, turn: Turn) -> Self {
        return Board {
            tiles: [[0; 6]; 7],
            tiles_mirror: [[0; 6]; 7],
            turn,
            player1,
            player2,
            game_over: None,
        }
    }

    /// Check whose turn it is
    pub fn whose_turn(&self) -> Turn {
        self.turn.clone()
    }

    /// Drop a piece into the board
    pub fn place(&mut self, column: usize) -> ConnectFourMessage {
        if let Some(result) = self.game_over {
            return result.clone();
        }

        if column > 6 {
            return ConnectFourMessage::InvalidColumn;
        }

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
            self.game_over = match self.turn {
                Turn::Red => Some(ConnectFourMessage::RedWin),
                Turn::Yellow => Some(ConnectFourMessage::YellowWin),
            };
            self.game_over.clone().unwrap() //safe unwrap
        } else { //no winner
            // check for a tie
            if self.tiles.iter().all(|col| col[5] != 0) {
                self.game_over = Some(ConnectFourMessage::Tie);
                return ConnectFourMessage::Tie;
            }

            // switch the turn
            self.turn = match self.turn {
                Turn::Red => Turn::Yellow,
                Turn::Yellow => Turn::Red,
            };
            ConnectFourMessage::Ok
        }
    }

    /// Check to see if the newly placed piece creates a win
    fn win_detection(&self, column: usize, row: usize) -> bool {
        let piece = self.tiles[column][row];
        let col_low = column.saturating_sub(3); //column is a usize, so subtracting into the negatives is panic-prone
        let col_high = (column + 3).min(6);

        // check vertically first
        if row > 2 && self.tiles[column][(row - 3)..=row].iter().all(|&e| e == piece) {
            return true;
        }

        // check horizontal
        if self.tiles[col_low..=col_high].windows(4).any(|window| window.iter().all(|col| col[row] == piece)) {
            return true;
        }

        // check upward left and downward right diagonal
        let mut cur_col = column;
        let mut cur_row = row;
        let mut total = 0;
        loop {
            if cur_col == 0 || cur_row == 5 { //upward left
                break;
            }
            cur_col -= 1;
            cur_row += 1;
            if self.tiles[cur_col][cur_row] == piece {
                total += 1;
            } else {
                break;
            }
        }
        cur_col = column;
        cur_row = row;
        loop {
            if cur_col == 6 || cur_row == 0 { //downward right
                break;
            }
            cur_col += 1;
            cur_row -= 1;
            if self.tiles[cur_col][cur_row] == piece {
                total += 1;
            } else {
                break;
            }
        }
        if total >= 3 { //doesnt include the placed piece
            return true;
        }

        // check downward left and upward right diagonal
        cur_col = column;
        cur_row = row;
        total = 0;
        loop {
            if cur_col == 0 || cur_row == 0 { //downward left
                break;
            }
            cur_col -= 1;
            cur_row -= 1;
            if self.tiles[cur_col][cur_row] == piece {
                total += 1;
            } else {
                break;
            }
        }
        cur_col = column;
        cur_row = row;
        loop {
            if cur_col == 6 || cur_row == 5 { //upward right
                break;
            }
            cur_col += 1;
            cur_row += 1;
            if self.tiles[cur_col][cur_row] == piece {
                total += 1;
            } else {
                break;
            }
        }
        if total >= 3 { //doesnt include the placed piece
            return true;
        }

        return false;
    }
}
