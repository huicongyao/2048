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

#[cfg(test)]
mod tests {
    use super::*;

    fn n(value: u32) -> Option<u32> {
        Some(value)
    }

    fn empty_board() -> Board {
        [[None; SIZE]; SIZE]
    }

    #[test]
    fn slide_row_left_basic_compress() {
        let row = [n(2), None, n(4), None];
        let (result, score) = slide_row_left(&row);
        assert_eq!(result, [n(2), n(4), None, None]);
        assert_eq!(score, 0);
    }

    #[test]
    fn slide_row_left_merge_adjacent() {
        let row = [n(2), n(2), n(4), n(8)];
        let (result, score) = slide_row_left(&row);
        assert_eq!(result, [n(4), n(4), n(8), None]);
        assert_eq!(score, 4);
    }

    #[test]
    fn slide_row_left_double_merge() {
        let row = [n(2), n(2), n(2), n(2)];
        let (result, score) = slide_row_left(&row);
        assert_eq!(result, [n(4), n(4), None, None]);
        assert_eq!(score, 8);
    }

    #[test]
    fn slide_row_left_no_merge_after_merge() {
        let row = [n(2), n(2), n(4), n(4)];
        let (result, score) = slide_row_left(&row);
        assert_eq!(result, [n(4), n(8), None, None]);
        assert_eq!(score, 12);
    }

    #[test]
    fn slide_row_left_all_full_no_merges() {
        let row = [n(2), n(4), n(8), n(16)];
        let (result, score) = slide_row_left(&row);
        assert_eq!(result, [n(2), n(4), n(8), n(16)]);
        assert_eq!(score, 0);
    }

    #[test]
    fn slide_row_left_empty_row() {
        let row = [None, None, None, None];
        let (result, score) = slide_row_left(&row);
        assert_eq!(result, [None, None, None, None]);
        assert_eq!(score, 0);
    }

    #[test]
    fn reverse_row_basic() {
        let row = [n(2), None, n(4), n(8)];
        let result = reverse_row(&row);
        assert_eq!(result, [n(8), n(4), None, n(2)]);
    }

    #[test]
    fn reverse_row_all_some() {
        let row = [n(2), n(4), n(8), n(16)];
        let result = reverse_row(&row);
        assert_eq!(result, [n(16), n(8), n(4), n(2)]);
    }

    #[test]
    fn transpose_basic() {
        let mut board = empty_board();
        board[0][0] = n(2);
        board[2][1] = n(4);

        let result = transpose(&board);
        assert_eq!(result[0][0], n(2));
        assert_eq!(result[1][2], n(4));
        assert_eq!(result[0][1], None);
    }

    #[test]
    fn board_equal_identical() {
        let mut a = empty_board();
        a[0][0] = n(2);
        let b = a;
        assert!(board_equal(&a, &b));
    }

    #[test]
    fn board_equal_different() {
        let mut a = empty_board();
        a[0][0] = n(2);
        let b = empty_board();
        assert!(!board_equal(&a, &b));
    }

    #[test]
    fn apply_move_left() {
        let mut board = empty_board();
        board[0][0] = n(2);
        board[0][1] = n(2);

        let (result, score) = apply_move(&board, &Direction::Left);
        assert_eq!(result[0][0], n(4));
        assert_eq!(result[0][1], None);
        assert_eq!(score, 4);
    }

    #[test]
    fn apply_move_right() {
        let mut board = empty_board();
        board[0][0] = n(2);
        board[0][1] = n(2);

        let (result, score) = apply_move(&board, &Direction::Right);
        assert_eq!(result[0][3], n(4));
        assert_eq!(result[0][2], None);
        assert_eq!(score, 4);
    }

    #[test]
    fn apply_move_up() {
        let mut board = empty_board();
        board[0][0] = n(2);
        board[1][0] = n(2);

        let (result, score) = apply_move(&board, &Direction::Up);
        assert_eq!(result[0][0], n(4));
        assert_eq!(result[1][0], None);
        assert_eq!(score, 4);
    }

    #[test]
    fn apply_move_down() {
        let mut board = empty_board();
        board[0][0] = n(2);
        board[1][0] = n(2);

        let (result, score) = apply_move(&board, &Direction::Down);
        assert_eq!(result[3][0], n(4));
        assert_eq!(result[2][0], None);
        assert_eq!(score, 4);
    }

    #[test]
    fn apply_move_no_change() {
        let mut board = empty_board();
        board[3][0] = n(2);
        board[3][1] = n(4);
        board[3][2] = n(8);
        board[3][3] = n(16);

        let (result, score) = apply_move(&board, &Direction::Down);
        assert!(board_equal(&board, &result));
        assert_eq!(score, 0);
    }

    #[test]
    fn check_win_found() {
        let mut board = empty_board();
        board[1][2] = n(WIN_VALUE);
        assert!(check_win(&board));
    }

    #[test]
    fn check_win_not_found() {
        let mut board = empty_board();
        board[1][2] = n(1024);
        assert!(!check_win(&board));
    }

    #[test]
    fn check_game_over_has_empty() {
        let mut board = empty_board();
        board[0][0] = n(2);
        assert!(!check_game_over(&board));
    }

    #[test]
    fn check_game_over_can_merge_horizontal() {
        let mut board = [[None; SIZE]; SIZE];
        for c in 0..SIZE {
            board[0][c] = n(2u32.pow(c as u32 + 1));
        }
        board[0][1] = n(2);
        assert!(!check_game_over(&board));
    }

    #[test]
    fn check_game_over_can_merge_vertical() {
        let mut board = [[None; SIZE]; SIZE];
        for r in 0..SIZE {
            board[r][0] = n(2u32.pow(r as u32 + 1));
        }
        board[1][0] = n(2);
        assert!(!check_game_over(&board));
    }

    #[test]
    fn check_game_over_true() {
        let board: Board = [
            [n(2), n(4), n(8), n(16)],
            [n(32), n(64), n(128), n(256)],
            [n(512), n(1024), n(2048), n(4096)],
            [n(8192), n(16384), n(32768), n(65536)],
        ];
        assert!(check_game_over(&board));
    }
}
