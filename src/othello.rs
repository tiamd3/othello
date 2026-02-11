use crate::{position, Board, Cell, Game, GameState, PlaceType, Pos, Shape, ShapeType};

const DS_TABLE: [[isize; 8]; 8] = [
    [100, -8,  10,  5,   5,   10,  -8,  100],
    [-8,  -45, 1,   1,   1,   1,   -45, -8],
    [10,  1,   3,   2,   2,   3,   1,   10],
    [5,   1,   2,   1,   1,   2,   1,   5],
    [5,   1,   2,   1,   1,   2,   1,   5],
    [10,  1,   3,   2,   2,   3,   1,   10],
    [-8,  -45, 1,   1,   1,   1,   -45, -8],
    [100, -8,  10,  5,   5,   10,  -8,  100],
];

const STEPS: [(isize, isize); 8] = [
    (1, 0), (-1, 0), (0, 1), (0, -1),
    (1, -1), (1, 1), (-1, -1), (-1, 1),
];

pub type OthelloBoard = Board<8>;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum OthelloEval {
    POnly, //Position
    MOnly, //Mobility
    PAndM,
}

impl OthelloEval { 
    fn eval_pos(board: &OthelloBoard, player: Cell) -> isize {
        let mut res = 0;
        for i in 0..64 {
            let r = i / 8;
            let c = i % 8;
            if board.get_unchecked(position(r, c)) == player {
                res += DS_TABLE[r][c];
            }
        }
        res
    }
    
    fn eval_mobility(othello_board: &OthelloBoard, player: Cell) -> isize {
        let t = Othello::count_mobility(othello_board, player) -
            Othello::count_mobility(othello_board, player.opponent());
        t
    }

    fn eval(&self, board: &OthelloBoard, player: Cell) -> isize {
        match self {
            OthelloEval::POnly => {
                Self::eval_pos(board, player)
            }
            OthelloEval::MOnly => {
                Self::eval_mobility(board, player)
            }
            OthelloEval::PAndM => {
                Self::eval_pos(board, player) + 7 * Self::eval_mobility(board, player)
            }
        }
    }
}

pub struct Othello {
    board: OthelloBoard,
    current_player: Cell,
    count_pieces: usize,
}

pub fn is_inside(pos: Pos, size: isize) -> bool {
    pos.r >= 0 && pos.r < size && pos.c >= 0 && pos.c < size
}

impl Othello {
    pub fn new() -> Self {
        let mut board = OthelloBoard::new();
        board.set_unchecked(Cell::Black, position(3, 3));
        board.set_unchecked(Cell::Black, position(4, 4));
        board.set_unchecked(Cell::White, position(3, 4));
        board.set_unchecked(Cell::White, position(4, 3));

        Self {
            board,
            current_player: Cell::Black,
            count_pieces: 0,
        }
    }
    
    pub fn check_move(&self, board: &OthelloBoard, player: Cell, pos: Pos) -> Option<Vec<Vec<Pos>>> {
        let mut res = Vec::new();
        for step in &STEPS{
            let mut next = pos.add_pair(step);
            let mut vec = Vec::new();
            if is_inside(next, 8) && board.get_unchecked(next) == player.opponent() {
                vec.push(next);
                next.add_pair_mut(step);
            } else {
                continue;
            }
            while is_inside(next, 8) && board.get_unchecked(next) == player.opponent() {
                vec.push(next);
                next = next.add_pair(step);
            }
            if is_inside(next, 8) && board.get_unchecked(next) == player {
                res.push(vec);
            }
        }
        if res.is_empty() {
            None
        } else {
            Some(res)
        }
    }

    pub fn turn(board: &mut OthelloBoard, vecs: Vec<Vec<Pos>>, player: Cell) {
        for vec in vecs {
            for pos in vec {
                board.set_unchecked(player, pos);
            }
        }
    }

    fn board_make_move(&self, board: &OthelloBoard, player: Cell, pos: Pos) -> OthelloBoard {
        let mut res = board.clone();
        if let Some(vecs) = self.check_move(board, player, pos) {
            res.set_unchecked(player, pos);
             Self::turn(&mut res, vecs, player);
        }
        res
    }

    fn valid_move(board: &OthelloBoard, current_player: Cell) -> Vec<Pos> {
        let mut res = Vec::new();
        for i in 0..8 {
            for j in 0..8 {
                let pos = position(i, j);
                let cell = board.get_unchecked(pos);
                if cell == Cell::Empty {
                    for step in &STEPS {
                        let mut next_pos = pos.add_pair(step);
                        if is_inside(next_pos, 8)
                            && board.get_unchecked(next_pos) == current_player.opponent()
                        {
                            next_pos.add_pair_mut(step);

                            while is_inside(next_pos, 8)
                                && board.get_unchecked(next_pos) == current_player.opponent()
                            {
                                next_pos.add_pair_mut(step);
                            }
                            if is_inside(next_pos, 8)
                                && board.get_unchecked(next_pos) == current_player
                            {
                                res.push(pos);
                            }
                        }
                    }
                }
            }
        }
        res
    }
    fn children_board(&self, board: &OthelloBoard, player: Cell) -> Vec<OthelloBoard> {
        let mut res = Vec::new();
        for pos in Self::valid_move(board, self.current_player) {
            res.push(self.board_make_move(board, player, pos))
        }
        res
    }

    fn count_mobility(board: &OthelloBoard, player: Cell) -> isize {
        Self::valid_move(board, player).len() as isize
    }
    
    fn evaluate(eval_mode: OthelloEval, board: &OthelloBoard, player: Cell) -> isize {
        eval_mode.eval(board, player)
    }

    fn minimax_score(
        &self,
        eval_mode: OthelloEval,
        board: OthelloBoard, 
        depth: usize, 
        player: Cell, 
        is_max: bool,
        alpha: isize,
        beta: isize,
    ) -> isize
    {
        if depth == 0 {
            return Self::evaluate(eval_mode, &board, player);
        }
        let mut score = if is_max {
            isize::MIN
        } else {
            isize::MAX
        };
        let (mut new_alpha, mut new_beta) = (alpha, beta);
        for child in self.children_board(&board, player) {

            let child_score = self.minimax_score(
                eval_mode,
                child, depth - 1, player.opponent(), !is_max,
                new_alpha, new_beta
            );
            if is_max {
                if child_score
                score = score.max(child_score)
            } else {
                score = score.min(child_score)
            };
        }
        score
    }
}

impl Game for Othello {
    type EvalMode = OthelloEval;

    fn draw(&self) -> Vec<Shape> {
        let valid_pos = Self::valid_move(&self.board, self.current_player);
        let mut res = Vec::new();
        for pos in valid_pos {
           res.push(Shape {
               pos,
               shape_type: ShapeType::CircleLine(2.),
               color: self.current_player.color(),
               size: 5.,
           });
        }
        res
    }
    fn update(&self) {

    }

    fn valid_move(&self) -> Vec<Pos> {
        Self::valid_move(&self.board, self.current_player)
    }

    fn valid_move_iter<'a>(&'a self) -> Box<dyn Iterator<Item=Pos> + 'a> {
        todo!()
    }

    fn current_player(&self) -> Cell { self.current_player }

    fn current_player_change(&mut self) {
        self.current_player = self.current_player.opponent();
    }

    fn board_size(&self) -> usize { 8 }

    fn piece_place_type(&self) -> PlaceType { PlaceType::Center }

    fn get_cell(&self, pos: Pos) -> Cell {
        self.board.get_unchecked(pos)
    }
    
    fn make_move(&mut self, pos: Pos) {
        if let Some(vecs) =
            self.check_move(&self.board, self.current_player, pos)
        {
            self.board.set_unchecked(self.current_player, pos);
            Self::turn(&mut self.board, vecs, self.current_player);
            self.count_pieces += 1;
            self.current_player = self.current_player.opponent();
        }
    }

    fn get_state(&self) -> GameState {

        if self.count_pieces == 60 {
            let mut black_count = 0;
            let mut white_count = 0;
            for i in 0..8 {
                for j in 0..8 {
                    match self.get_cell(position(i, j)) {
                        Cell::White => white_count += 1,
                        Cell::Black => black_count += 1,
                        _ => unreachable!(),
                    }
                }
            }
            if black_count > white_count {
                GameState::BlackWin
            } else if white_count > black_count {
                GameState::WhiteWin
            } else {
                GameState::Draw
            }
        } else {
            GameState::Playing
        }
    }

    fn minimax(&self, depth: usize, eval_move: OthelloEval) -> Option<Pos> {
        let mut max_score = isize::MIN;
        let mut max_pos = None;
        let moves = Self::valid_move(&self.board, self.current_player);
        for pos in moves
        {
            let child_score = self.minimax_score(
                eval_move,
                self.board_make_move(&self.board, self.current_player, pos),
                depth - 1, self.current_player.opponent(), false,
                isize::MIN, isize::MAX
            );
            if child_score > max_score {
                max_score = child_score;
                max_pos = Some(pos);
            }
        }
        max_pos
    }
}