mod othello;
mod tic_tac_toe;
mod misc;

use macroquad::input::KeyCode;
use macroquad::prelude::{Conf, Color, BLACK, GRAY, GREEN, WHITE, draw_rectangle, draw_circle, draw_circle_lines, draw_rectangle_lines, draw_line, draw_text, measure_text, mouse_position, is_mouse_button_pressed, MouseButton, clear_background, next_frame, is_key_pressed};
use rand::prelude::*;
use othello::Othello;
use tic_tac_toe::TicTacToe;
use misc::{ position, Pos };
use crate::othello::OthelloEval;

const SCREEN_LENGTH: i32 = 800;

#[derive(PartialEq, Copy, Clone, Debug)]
pub enum Cell {
    Empty,
    Black,
    White,
}

impl Cell {
    pub fn opponent(&self) -> Cell {
        match self {
            Cell::Empty => Cell::Empty,
            Cell::Black => Cell::White,
            Cell::White => Cell::Black,
        }
    }

    pub fn color(&self) -> Color {
        match self {
            Cell::Black => BLACK,
            Cell::White => WHITE,
            Cell::Empty => GREEN,
        }
    }
}

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
pub enum GameState {
    Playing,
    BlackWin,
    WhiteWin,
    Draw,
    Pause,
}

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
pub enum PlaceType {
    Center,
    Crossroad,
}


#[derive(Clone)]
pub struct Board<const N: usize> {
    data: [[Cell; N]; N],
}

impl<const N: usize> Board<N> {
    pub fn new() -> Self {
        Self {
            data: [[Cell::Empty; N]; N],
        }
    }

    pub fn set_unchecked(&mut self, cell: Cell, pos: Pos) {
        self.data[pos.r as usize][pos.c as usize] = cell;
    }

    pub fn get_unchecked(&self, pos: Pos) -> Cell {
        self.data[pos.r as usize][pos.c as usize]
    }
}
pub trait Game {
    type EvalMode;
    fn draw(&self) -> Vec<Shape> { vec![] }
    fn update(&self) {}

    fn valid_move(&self) -> Vec<Pos> { vec![] }


    fn valid_move_iter<'a>(&'a self) -> Box<dyn Iterator<Item = Pos> + 'a>;

    fn current_player(&self) -> Cell;

    fn current_player_change(&mut self);

    fn board_size(&self) -> usize;

    fn piece_place_type(&self) -> PlaceType;

    fn get_cell(&self, pos: Pos) -> Cell;

    fn make_move(&mut self, pos: Pos);
    fn get_state(&self) -> GameState;

    fn minimax(&self, depth: usize, eval_move: Self::EvalMode) -> Option<Pos>;
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum ShapeType {
    Rectangle,
    Circle,
    CircleLine(f32),
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Shape {
    pub pos: Pos,
    pub shape_type: ShapeType,
    pub color: Color,
    pub size: f32,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Player<T> {
    AI(Cell, usize, T),
    Human(Cell),
}

impl<T: Copy> Player<T> {
    pub fn get_cell(&self) -> Cell {
        match self {
            Player::AI(cell, ..) => *cell,
            Player::Human(cell) => *cell,
        }
    }

    pub fn get_ai_eval_mode(&self) -> T {
        match self {
            Player::AI(.., eval_mode) => *eval_mode,
            _ => unreachable!()
        }
    }

    pub fn get_search_depth(&self) -> usize {
        match self {
            Player::AI(_, depth, ..) => *depth,
            _ => unreachable!()
        }
    }
}


pub struct App<T> {
    game: Box<dyn Game<EvalMode = T>>,
    cell_size: f32,
    board_size: usize,
    board_margin: f32, 
    cell_radius: f32,
    total_cell: usize,
    player_a: Player<T>,
    player_b: Player<T>,
    game_state: GameState,
    rng: ThreadRng,
}

impl<T: Copy> App<T> {
    pub fn new(game: Box<dyn Game<EvalMode = T>>, player_a: Player<T>, player_b: Player<T>) -> Self {
        let mut app = Self {
            game,
            cell_size: 0.,
            board_size: 0,
            board_margin: 0.,
            cell_radius: 0.,
            total_cell: 0,
            player_a,
            player_b,
            game_state: GameState::Playing,
            rng: rand::rng(),
        };
        app.board_margin = SCREEN_LENGTH as f32 / (4. + app.game.board_size() as f32);
        app.board_size = if app.game.piece_place_type() == PlaceType::Crossroad {
            app.game.board_size() - 1
        } else {
            app.game.board_size()
        };
        app.cell_size = (SCREEN_LENGTH as f32 - app.board_margin * 2.) / app.board_size as f32;
        app.cell_radius = app.cell_size / 4.;
        app
    }

    fn current_ai_player(&self) -> Player<T> {
        match self.player_a {
            Player::AI(cell,_,  mode) => {
                if cell == self.game.current_player() {
                    self.player_a
                } else {
                    self.player_b
                }
            }
            _ => unreachable!()
        }
    }

    pub fn ai_rand_move(&mut self) {
        let valid_pos = self.game.valid_move();
        if valid_pos.is_empty() {
            self.game.current_player_change();
        }
        if let Some(random_pos) = valid_pos.choose(&mut self.rng) {
            self.game.make_move(*random_pos);
        }
    }

    pub fn ai_minimax_move(&mut self) {
        let ai_player = self.current_ai_player();
        if let Some(pos) =
            self.game.minimax(ai_player.get_search_depth(), ai_player.get_ai_eval_mode()) {
            self.game.make_move(pos);
        } else {
            self.game.current_player_change();
        }
    }

    pub fn ai_make_move(&mut self, ) {
        self.ai_minimax_move();
    }

    pub fn random_ai_player() -> Option<Cell> {
        if rand::random_range(0.0..1.0) < 0.5 {
            Some(Cell::Black)
        } else {
            Some(Cell::White)
        }
    }

    pub fn draw_board_background(&self) {
        let size = self.board_size as f32;
        let delta = self.board_margin / 2.;

        draw_rectangle(
            self.board_margin - delta,
            self.board_margin - delta,
            size * self.cell_size + delta * 2.,
            size * self.cell_size + delta * 2.,
            Color::from_rgba(207, 153, 75, 255),
        );
        draw_rectangle_lines(
            self.board_margin - delta,
            self.board_margin - delta,
            size * self.cell_size + delta * 2.,
            size * self.cell_size + delta * 2.,
            8.,
            Color::from_rgba(67, 53, 45, 255),
        );
        draw_rectangle_lines(
            self.board_margin,
            self.board_margin,
            size * self.cell_size,
            size * self.cell_size,
            10.,
            Color::from_rgba(67, 53, 45, 255),
        );
    }

    fn draw_grid(&self) {
        let size = self.board_size as f32;
        for i in 0..=self.board_size {
            draw_line(
                self.board_margin,
                self.board_margin + i as f32 * self.cell_size,
                self.board_margin + size * self.cell_size,
                self.board_margin + i as f32 * self.cell_size,
                2.0,
                BLACK,
            )
        }

        for i in 0..=self.board_size {
            draw_line(
                self.board_margin + i as f32 * self.cell_size,
                self.board_margin,
                self.board_margin + i as f32 * self.cell_size,
                self.board_margin + size * self.cell_size,
                2.0,
                BLACK,
            )
        }
    }

    pub fn convert_pos(&self, pos: Pos) -> (f32, f32) {
        let delta = if self.game.piece_place_type() == PlaceType::Center {
            self.cell_size * 0.5
        } else {
            0.
        };

        let x = self.board_margin + pos.c as f32 * self.cell_size + delta;
        let y = self.board_margin + pos.r as f32 * self.cell_size + delta;

        (x, y)
    }

    pub fn draw_piece(&self) {
        let delta = if self.game.piece_place_type() == PlaceType::Center {
            self.cell_size * 0.5
        } else {
            0.
        };
        for i in 0..self.game.board_size() {
            for j in 0..self.game.board_size() {
                let cell = self.game.get_cell(position(i, j));

                if cell != Cell::Empty {
                    let color = match cell {
                        Cell::White => WHITE,
                        Cell::Black => BLACK,
                        _ => continue,
                    };
                    let x = self.board_margin + j as f32 * self.cell_size + delta;
                    let y = self.board_margin + i as f32 * self.cell_size + delta;

                    draw_circle(
                        x + self.cell_size / 50.,
                        y + self.cell_size / 50.,
                        self.cell_radius,
                        Color::new(0., 0., 0., 0.3));
                    draw_circle(
                        x, y,
                        self.cell_radius,
                        color,
                    );
                    draw_circle(
                        x - self.cell_radius/3., y - self.cell_radius/3.,
                        self.cell_radius/4.,
                        Color::new(1., 1., 1., 0.5)
                    );
                }
            }
        }
    }
    
    pub fn draw_result_(&self, text: &str) {
        let font_size = 40.;
        let text_x = 15.;
        let text_y = 35.;
        let text_dimensions = measure_text(text, None, font_size as u16, 1.0);
        let padding = font_size / 5.;
        let rect_x = text_x - padding;
        let rect_y = text_y - text_dimensions.height - padding;
        let rect_width = text_dimensions.width + padding * 2.;
        let rect_height = text_dimensions.height + padding * 2.;

        draw_rectangle(
            rect_x,
            rect_y,
            rect_width,
            rect_height,
            GRAY
        );

        draw_text(
            text,
            text_x,
            text_y,
            font_size,
            BLACK,
        );
    }

    pub fn game_result_text(&self) -> &'static str {
        match self.game_state {
            GameState::Playing => "Playing",
            GameState::BlackWin => {
                "Black Win"
            }
            GameState::WhiteWin => {
                "White Win"
            }
            GameState::Draw => {
                "Draw"
            }
            _ => ""
        }
    }

    pub fn draw_result(&self) {
        self.draw_result_(self.game_result_text())
    }

    fn draw_game_shapes(&self) {
        for shape in self.game.draw() {
            let (x, y) = self.convert_pos(shape.pos);
            match shape.shape_type {
                ShapeType::Circle => {
                    draw_circle(
                        x, y,
                        shape.size,
                        shape.color,
                    );
                }
                ShapeType::Rectangle => {
                    draw_rectangle(
                        x, y,
                        shape.size, shape.size,
                        shape.color,
                    );
                }
                ShapeType::CircleLine(thickness) => {
                    draw_circle_lines(
                        x, y,
                        shape.size,
                        thickness,
                        shape.color,
                    )
                }
            }
        }
    }
    
    pub fn draw_board(&self) {
        self.draw_board_background();
        self.draw_grid();
        self.draw_game_shapes();
        self.draw_piece();
        self.draw_result();
    }


    fn is_mouse_press_valid_range(&self, p: (f32, f32)) -> bool {
        p.0 >= self.board_margin - self.cell_radius && p.1 >= self.board_margin - self.cell_radius
        && p.0 <= self.board_margin + (self.game.board_size() as f32) * self.cell_size + self.cell_radius
            && p.1 <= self.board_margin + (self.game.board_size() as f32) * self.cell_size + self.cell_radius
    }
    pub fn get_input_position(&self) -> Option<Pos> {
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mouse_x, mouse_y) = mouse_position();
            if self.is_mouse_press_valid_range((mouse_x, mouse_y)) {
                return if self.game.piece_place_type() == PlaceType::Crossroad {
                    let col = ((mouse_x - self.board_margin + self.cell_size / 2.) / self.cell_size).floor() as usize;
                    let row = ((mouse_y - self.board_margin + self.cell_size / 2.) / self.cell_size).floor() as usize;
                    Some(position(row, col))
                } else {
                    let c = ((mouse_x - self.board_margin) / self.cell_size).floor() as usize;
                    let r = ((mouse_y - self.board_margin) / self.cell_size).floor() as usize;
                    Some(position(r, c))
                }
            } else {
            }
        }
        None
    }

    fn human_move(&mut self) {
        if is_key_pressed(KeyCode::Space) {
            self.game.current_player_change();
        }
        if let Some(pos) = self.get_input_position() {
            if self.game.get_cell(pos) == Cell::Empty {
                self.game.make_move(pos);
            }
        }
    }

    fn ai_move(&mut self) {
        self.ai_make_move();
    }

    fn update_move(&mut self) {
        if self.player_a.get_cell() == self.game.current_player() {
            match self.player_a {
                Player::AI(..) => self.ai_make_move(),
                Player::Human(_) => self.human_move(),
            }
        } else {
            match self.player_b {
                Player::AI(..) => self.ai_make_move(),
                Player::Human(_) => self.human_move(),
            }
        }
    }

    pub fn update(&mut self) {
        //self.set_break_point();
        if self.game_state == GameState::Playing
        {
            self.game.update();
            self.update_move();

            match self.game.get_state() {
                GameState::Playing => (),
                s => self.game_state = s,
            };
        } else {
            if self.game_state != GameState::Pause {
                println!("{}", self.game_result_text());
                self.game_state = GameState::Pause;
            }
        }
    }

    fn set_break_point(&mut self) {
        if self.game_state != GameState::Pause {
            self.game_state = GameState::Pause;
        } else {
            if is_key_pressed(KeyCode::P) {
                self.game_state = GameState::Playing;
            }
        }
    }
}


fn window_conf() -> Conf {
    Conf {
        window_title: "board".to_owned(),
        window_width: SCREEN_LENGTH,
        window_height: SCREEN_LENGTH,
        fullscreen: false,
        window_resizable: true,
        high_dpi: false,
        sample_count: 4,
        icon: None,

        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {

    let mut app = App::new(
        Box::new(Othello::new()),
        Player::AI(Cell::Black, 4, OthelloEval::MOnly),
        Player::AI(Cell::White, 3, OthelloEval::PAndM),
    );
    loop {
        clear_background(Color::new(0.2, 0.3, 0.3, 1.0));

        app.draw_board();
        app.update();

        next_frame().await
    }
}




















