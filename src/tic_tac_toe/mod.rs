use crossterm::{
    event::{Event, KeyCode, read},
    terminal,
};
use std::io;

mod bot;
mod cell;
mod game;
mod player;

use bot::Bot;
use cell::Cell;
use game::TicTacToe;
use player::Player;

fn get_players_turn_preference() -> io::Result<Option<(Cell, Cell)>> {
    println!("Do you want to go first <X> or second <O>?");
    println!(" - <Escape> exits the game.");
    loop {
        terminal::enable_raw_mode()?;
        if let Event::Key(event) = read()? {
            match event.code {
                KeyCode::Char('X') | KeyCode::Char('x') => return Ok(Some((Cell::X, Cell::O))),
                KeyCode::Char('O') | KeyCode::Char('o') => return Ok(Some((Cell::O, Cell::X))),
                KeyCode::Esc => return Ok(None),
                _ => continue,
            }
        }
        terminal::disable_raw_mode()?;
    }
}

pub fn launch_game() -> io::Result<()> {
    terminal::disable_raw_mode()?;
    println!("Welcome to the game of the Tic Tac Toe.");
    if let Some((player_symbol, bot_symbol)) = get_players_turn_preference().unwrap() {
        let mut player = Player::new(player_symbol);
        let bot = Bot::new(bot_symbol);
        TicTacToe::new(&mut player, &bot).start()?;
    }
    Ok(())
}
