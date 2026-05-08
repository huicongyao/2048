use rand::RngExt;

use crate::board::{self, Board, Direction};

const SPAWN_2_PROB: f64 = 0.9;

pub struct Game {
    board: Board,
    score: u32,
    has_won: bool,
}

impl Game {
    pub fn new() -> Self {
        let mut game = Self {
            board: [[None; board::SIZE]; board::SIZE],
            score: 0,
            has_won: false,
        };
        game.spawn_tile();
        game.spawn_tile();
        game
    }

    pub fn reset(&mut self) {
        self.board = [[None; board::SIZE]; board::SIZE];
        self.score = 0;
        self.has_won = false;
        self.spawn_tile();
        self.spawn_tile();
    }

    pub fn step(&mut self, direction: &Direction) -> bool {
        let (new_board, gained) = board::apply_move(&self.board, direction);
        if !board::board_equal(&self.board, &new_board) {
            self.board = new_board;
            self.score += gained;
            self.spawn_tile();
            if board::check_win(&self.board) && !self.has_won {
                self.has_won = true;
            }
            true
        } else {
            false
        }
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn has_won(&self) -> bool {
        self.has_won
    }

    pub fn is_over(&self) -> bool {
        board::check_game_over(&self.board)
    }

    fn spawn_tile(&mut self) {
        let mut rng = rand::rng();
        let empty: Vec<(usize, usize)> = (0..board::SIZE)
            .flat_map(|r| (0..board::SIZE).map(move |c| (r, c)))
            .filter(|&(r, c)| self.board[r][c].is_none())
            .collect();

        if empty.is_empty() {
            return;
        }
        let (r, c) = empty[rng.random_range(0..empty.len())];
        self.board[r][c] = Some(if rng.random_bool(SPAWN_2_PROB) { 2 } else { 4 });
    }
}
