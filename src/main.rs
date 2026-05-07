mod board;
mod game;
mod render;

use board::Direction;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use game::Game;
use std::io::{self, stdout};

fn main() -> io::Result<()> {
    let mut game = Game::new();
    let mut stdout = stdout();
    render::init_terminal(&mut stdout)?;

    loop {
        let game_over = game.is_over();
        render::render(&mut stdout, &game)?;

        if game_over {
            loop {
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char('r') => {
                            game.reset();
                            break;
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
            if game.is_over() {
                break;
            }
            continue;
        }

        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                let dir = match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('w') | KeyCode::Up => Some(Direction::Up),
                    KeyCode::Char('s') | KeyCode::Down => Some(Direction::Down),
                    KeyCode::Char('a') | KeyCode::Left => Some(Direction::Left),
                    KeyCode::Char('d') | KeyCode::Right => Some(Direction::Right),
                    _ => None,
                };

                if let Some(d) = dir {
                    game.step(&d);
                }
            }
            _ => {}
        }
    }

    render::restore_terminal(&mut stdout)?;
    Ok(())
}
