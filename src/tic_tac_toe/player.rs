use crossterm::{
    ExecutableCommand, cursor,
    event::{Event, KeyCode, read},
    terminal,
};
use std::{cmp, io};

use super::cell::Cell;

fn clamp(input: i8, max_val: i8, min_val: i8) -> i8 {
    let value = cmp::min(input, min_val);
    cmp::max(value, max_val)
}

pub struct Player {
    position: (i8, i8),
    pub symbol: Cell,
    pub to_exit: bool,
}

impl Player {
    pub fn new(symbol: Cell) -> Player {
        Player {
            position: (0, 0),
            symbol,
            to_exit: false,
        }
    }

    pub fn place_symbol(&mut self, board: &mut [[Cell; 3]; 3]) -> io::Result<()> {
        loop {
            terminal::enable_raw_mode()?;
            self.align_cursor()?;
            if let Event::Key(event) = read()? {
                match event.code {
                    KeyCode::Char(' ') => {
                        if board[self.position.1 as usize][self.position.0 as usize] == Cell::Empty
                        {
                            board[self.position.1 as usize][self.position.0 as usize] = self.symbol;
                            break;
                        }
                    }
                    KeyCode::Char('h') | KeyCode::Left => self.change_pos(-1, 0)?,
                    KeyCode::Char('l') | KeyCode::Right => self.change_pos(1, 0)?,
                    KeyCode::Char('j') | KeyCode::Down => self.change_pos(0, 1)?,
                    KeyCode::Char('k') | KeyCode::Up => self.change_pos(0, -1)?,
                    KeyCode::Esc => {
                        self.to_exit = true;
                        break;
                    }
                    _ => continue,
                }
            }
            terminal::disable_raw_mode()?;
        }
        Ok(())
    }

    fn change_pos(&mut self, dx: i8, dy: i8) -> io::Result<()> {
        self.position = (
            clamp(self.position.0 + dx, 0, 2),
            clamp(self.position.1 + dy, 0, 2),
        );
        self.align_cursor()?;
        Ok(())
    }

    fn align_cursor(&mut self) -> io::Result<()> {
        let (_, screen_bottom) = terminal::size()?;
        let coordinates = cursor::MoveTo(
            self.position.0 as u16 * 2,
            screen_bottom - 5 + self.position.1 as u16 * 2,
        );
        io::stdout().execute(coordinates)?;
        Ok(())
    }
}
