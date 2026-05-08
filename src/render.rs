use crossterm::{
    cursor, execute, queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};
use std::io::{self, Write};

use crate::board;
use crate::game::Game;

const CELL_WIDTH: usize = 6;
const EMPTY_BG: Color = Color::Rgb {
    r: 205,
    g: 193,
    b: 180,
};
const BORDER_COLOR: Color = Color::DarkGrey;

pub fn init_terminal(stdout: &mut impl Write) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;
    Ok(())
}

pub fn restore_terminal(stdout: &mut impl Write) -> io::Result<()> {
    execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show)?;
    terminal::disable_raw_mode()?;
    Ok(())
}

fn tile_color(value: u32) -> Color {
    match value {
        2 => Color::Rgb {
            r: 238,
            g: 228,
            b: 218,
        },
        4 => Color::Rgb {
            r: 237,
            g: 224,
            b: 200,
        },
        8 => Color::Rgb {
            r: 242,
            g: 177,
            b: 121,
        },
        16 => Color::Rgb {
            r: 245,
            g: 149,
            b: 99,
        },
        32 => Color::Rgb {
            r: 246,
            g: 124,
            b: 95,
        },
        64 => Color::Rgb {
            r: 246,
            g: 94,
            b: 59,
        },
        128 => Color::Rgb {
            r: 237,
            g: 207,
            b: 114,
        },
        256 => Color::Rgb {
            r: 237,
            g: 204,
            b: 97,
        },
        512 => Color::Rgb {
            r: 237,
            g: 200,
            b: 80,
        },
        1024 => Color::Rgb {
            r: 237,
            g: 197,
            b: 63,
        },
        2048 => Color::Rgb {
            r: 237,
            g: 194,
            b: 46,
        },
        _ => Color::Rgb {
            r: 60,
            g: 58,
            b: 50,
        },
    }
}

fn tile_text_color(value: u32) -> Color {
    if value <= 4 {
        Color::Rgb {
            r: 119,
            g: 110,
            b: 101,
        }
    } else {
        Color::Rgb {
            r: 249,
            g: 246,
            b: 242,
        }
    }
}

fn cell_text(value: u32) -> String {
    let s = value.to_string();
    let padding = (CELL_WIDTH.saturating_sub(s.len())) / 2;
    let left = padding;
    let right = CELL_WIDTH - s.len() - left;
    format!("{}{}{}", " ".repeat(left), s, " ".repeat(right))
}

pub fn render(stdout: &mut impl Write, game: &Game) -> io::Result<()> {
    let board = game.board();
    let score = game.score();
    let won = game.has_won();
    let game_over = game.is_over();

    queue!(
        stdout,
        Clear(ClearType::All),
        cursor::MoveTo(0, 0),
        SetForegroundColor(Color::White),
        Print("=== 2048 ===\r\n\r\n"),
        Print(format!("Score: {}\r\n\r\n", score)),
        ResetColor
    )?;

    for r in 0..board::SIZE {
        for _ in 0..board::SIZE {
            queue!(
                stdout,
                SetForegroundColor(BORDER_COLOR),
                Print(format!("+{}", "-".repeat(CELL_WIDTH))),
                ResetColor
            )?;
        }
        queue!(stdout, Print("+\r\n"))?;

        for c in 0..board::SIZE {
            queue!(
                stdout,
                SetForegroundColor(BORDER_COLOR),
                Print("|"),
                ResetColor
            )?;
            match board[r][c] {
                Some(val) => {
                    queue!(
                        stdout,
                        SetForegroundColor(tile_text_color(val)),
                        SetBackgroundColor(tile_color(val)),
                        Print(cell_text(val)),
                        ResetColor
                    )?;
                }
                None => {
                    queue!(
                        stdout,
                        SetBackgroundColor(EMPTY_BG),
                        Print(" ".repeat(CELL_WIDTH)),
                        ResetColor
                    )?;
                }
            }
        }
        queue!(stdout, Print("|\r\n"))?;
    }

    for _ in 0..board::SIZE {
        queue!(
            stdout,
            SetForegroundColor(BORDER_COLOR),
            Print(format!("+{}", "-".repeat(CELL_WIDTH))),
            ResetColor
        )?;
    }
    queue!(stdout, Print("+\r\n\r\n"))?;

    if won {
        queue!(
            stdout,
            SetForegroundColor(Color::Yellow),
            Print("You reached 2048! You win! Press 'q' to quit or continue playing.\r\n"),
            ResetColor
        )?;
    }
    if game_over {
        queue!(
            stdout,
            SetForegroundColor(Color::Red),
            Print("Game Over! Press 'r' to restart or 'q' to quit.\r\n"),
            ResetColor
        )?;
    }

    queue!(
        stdout,
        SetForegroundColor(Color::DarkGrey),
        Print("\r\nW/A/S/D or Arrow Keys to move | Q to quit\r\n"),
        ResetColor
    )?;

    stdout.flush()?;
    Ok(())
}
