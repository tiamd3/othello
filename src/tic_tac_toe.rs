use crate::{position, Board, Cell, Game, GameState, PlaceType, Pos};

pub struct TicTacToe {
    board: Board<3>,
    current_player: Cell,
}

impl TicTacToe {
    pub fn new() -> Self {
        Self {
            board: Board::new(),
            current_player: Cell::Black,
        }
    }
}

pub enum TicTacToeEval {

}

impl Game for TicTacToe {
    type EvalMode = TicTacToeEval;
    fn valid_move_iter<'a>(&'a self) -> Box<dyn Iterator<Item=Pos> + 'a> {
        todo!()
    }

    fn current_player(&self) -> Cell {
        self.current_player
    }

    fn current_player_change(&mut self) {
        self.current_player = self.current_player.opponent();
    }

    fn board_size(&self) -> usize {
        3
    }

    fn piece_place_type(&self) -> PlaceType {
        PlaceType::Center
    }

    fn get_cell(&self, pos: Pos) -> Cell {
        self.board.get_unchecked(pos)
    }

    fn make_move(&mut self, pos: Pos) {
        self.board.set_unchecked(self.current_player, pos);
        self.current_player = self.current_player.opponent();
    }

    fn get_state(&self) -> GameState {
        for i in 0..self.board_size() {
            let mut black_count = 0;
            let mut white_count = 0;
            for j in 0..self.board_size() {
                let pos = position(i, j);
                if self.get_cell(pos) == Cell::Black {
                    black_count += 1;
                } else if self.get_cell(pos) == Cell::White {
                    white_count += 1;
                }
            }
            if black_count == 3 { return GameState::BlackWin }
            if white_count == 3 { return GameState::WhiteWin }
        }

        for j in 0..self.board_size() {
            let mut black_count = 0;
            let mut white_count = 0;
            for i in 0..self.board_size() {
                let pos = position(i, j);
                if self.get_cell(pos) == Cell::Black {
                    black_count += 1;
                } else if self.get_cell(pos) == Cell::White {
                    white_count += 1;
                }
            }
            if black_count == 3 { return GameState::BlackWin }
            if white_count == 3 { return GameState::WhiteWin }
        }

        let cell_00 = self.get_cell(position(0, 0));
        if cell_00 != Cell::Empty
            && self.get_cell(position(1, 1)) == cell_00
            && self.get_cell(position(2, 2)) == cell_00 {
            match cell_00 {
                Cell::Black => return GameState::BlackWin,
                Cell::White => return GameState::WhiteWin,
                _ => unreachable!()
            }
        }
        let cell_02 = self.get_cell(position(0, 2));
        if cell_02 != Cell::Empty
            && self.get_cell(position(1, 1)) == cell_02
            && self.get_cell(position(2, 0)) == cell_02 {
            match cell_02 {
                Cell::Black => return GameState::BlackWin,
                Cell::White => return GameState::WhiteWin,
                _ => unreachable!()
            }
        }

        for i in 0..self.board_size() {
            for j in 0..self.board_size() {
                let pos = position(i, j);
                if self.get_cell(pos) == Cell::Empty {
                    return GameState::Playing;
                }
            }
        }
        GameState::Draw
    }

    fn minimax(&self, depth: usize, eval_mode: Self::EvalMode) -> Option<Pos> {
        todo!()
    }
}