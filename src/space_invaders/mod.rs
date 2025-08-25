use crossterm::terminal;
use std::io;

mod game;
// mod player;

use game::SpaceInvaders;
// use player::Player;

pub fn launch_game() -> io::Result<()> {
    // let mut player = Player::new();
    // SpaceInvaders::new(&mut player).start()
    SpaceInvaders::new().start()
}
