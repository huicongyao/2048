pub const SIZE: usize = 4;
pub const WIN_VALUE: u32 = 2048;

pub type Board = [[Option<u32>; SIZE]; SIZE];

pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub fn slide_row_left(row: &[Option<u32>; SIZE]) -> ([Option<u32>; SIZE], u32) {
    let mut result = [None; SIZE];
    let mut score = 0;
    let mut pos = 0;

    for &tile in row.iter() {
        if let Some(val) = tile {
            result[pos] = Some(val);
            pos += 1;
        }
    }

    for i in 0..SIZE - 1 {
        if let (Some(a), Some(b)) = (result[i], result[i + 1]) {
            if a == b {
                result[i] = Some(a * 2);
                result[i + 1] = None;
                score += a * 2;
            }
        }
    }

    let mut final_result = [None; SIZE];
    pos = 0;
    for &tile in result.iter() {
        if let Some(val) = tile {
            final_result[pos] = Some(val);
            pos += 1;
        }
    }

    (final_result, score)
}

pub fn reverse_row(row: &[Option<u32>; SIZE]) -> [Option<u32>; SIZE] {
    let mut rev = [None; SIZE];
    for i in 0..SIZE {
        rev[i] = row[SIZE - 1 - i];
    }
    rev
}

pub fn transpose(board: &Board) -> Board {
    let mut result = [[None; SIZE]; SIZE];
    for r in 0..SIZE {
        for c in 0..SIZE {
            result[r][c] = board[c][r];
        }
    }
    result
}

pub fn board_equal(a: &Board, b: &Board) -> bool {
    for r in 0..SIZE {
        for c in 0..SIZE {
            if a[r][c] != b[r][c] {
                return false;
            }
        }
    }
    true
}

pub fn apply_move(board: &Board, direction: &Direction) -> (Board, u32) {
    match direction {
        Direction::Left => {
            let mut new_board = [[None; SIZE]; SIZE];
            let mut score = 0;
            for r in 0..SIZE {
                let (row, s) = slide_row_left(&board[r]);
                new_board[r] = row;
                score += s;
            }
            (new_board, score)
        }
        Direction::Right => {
            let mut new_board = [[None; SIZE]; SIZE];
            let mut score = 0;
            for r in 0..SIZE {
                let rev = reverse_row(&board[r]);
                let (slid, s) = slide_row_left(&rev);
                new_board[r] = reverse_row(&slid);
                score += s;
            }
            (new_board, score)
        }
        Direction::Up => {
            let t = transpose(board);
            let mut slid = [[None; SIZE]; SIZE];
            let mut score = 0;
            for r in 0..SIZE {
                let (row, s) = slide_row_left(&t[r]);
                slid[r] = row;
                score += s;
            }
            (transpose(&slid), score)
        }
        Direction::Down => {
            let t = transpose(board);
            let mut slid = [[None; SIZE]; SIZE];
            let mut score = 0;
            for r in 0..SIZE {
                let rev = reverse_row(&t[r]);
                let (row, s) = slide_row_left(&rev);
                slid[r] = reverse_row(&row);
                score += s;
            }
            (transpose(&slid), score)
        }
    }
}

pub fn check_win(board: &Board) -> bool {
    board
        .iter()
        .any(|row| row.iter().any(|&t| t == Some(WIN_VALUE)))
}

pub fn check_game_over(board: &Board) -> bool {
    if board.iter().any(|row| row.iter().any(|t| t.is_none())) {
        return false;
    }

    for r in 0..SIZE {
        for c in 0..SIZE - 1 {
            if board[r][c] == board[r][c + 1] {
                return false;
            }
        }
    }
    for r in 0..SIZE - 1 {
        for c in 0..SIZE {
            if board[r][c] == board[r + 1][c] {
                return false;
            }
        }
    }

    true
}
