use crossterm::{
    ExecutableCommand,
    event::{Event, KeyCode, read},
    terminal,
};
use std::io;

// mod space_invaders;
mod tic_tac_toe;

fn main() -> io::Result<()> {
    // space_invaders::launch_game()
    loop {
        terminal::disable_raw_mode()?;
        io::stdout().execute(terminal::Clear(terminal::ClearType::All))?;
        println!("Select the game:");
        println!("1. Tic Tac Toe");
        println!(" - <Escape> to exit.");
        terminal::enable_raw_mode()?;
        if let Event::Key(event) = read()? {
            match event.code {
                KeyCode::Char('1') => tic_tac_toe::launch_game()?,
                KeyCode::Esc => break,
                _ => continue,
            }
        }
    }
    terminal::disable_raw_mode()?;
    Ok(())
}
