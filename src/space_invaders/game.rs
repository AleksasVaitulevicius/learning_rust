use crossterm::{ExecutableCommand, cursor, event::read, terminal};
use std::{io, thread, time};

// use super::{bot::Bot, cell::Cell, player::Player};

pub struct SpaceInvaders {
    // pub struct SpaceInvaders<'a> {
    // player: &'a mut Player,
}

// impl<'a> SpaceInvaders<'a> {
// pub fn new(player: &'a mut Player) -> SpaceInvaders<'a> {
// SpaceInvaders { player }
impl SpaceInvaders {
    pub fn new() -> SpaceInvaders {
        SpaceInvaders {}
    }

    pub fn start(&mut self) -> io::Result<()> {
        thread::spawn(|| self.render_screen_loop());
        Ok(())
    }

    fn render_screen_loop(&self) {
        loop {
            time::SystemTime();
            thread::sleep(dur);
            terminal::disable_raw_mode()?;
            terminal::enable_raw_mode()
        }
    }

    fn finish_the_game(&self) -> io::Result<()> {
        terminal::disable_raw_mode()?;
        let (_, screen_bottom) = terminal::size()?;
        let coordinates = cursor::MoveTo(6, screen_bottom);
        io::stdout().execute(coordinates)?;
        println!("Press any key to continue ...");
        terminal::enable_raw_mode()?;
        read()?;
        terminal::disable_raw_mode()
    }

    fn print_board(&self) -> io::Result<()> {
        // let apply_on_row = |row: [Cell; 3]| row.map(|cell| cell.to_string()).join("|");
        // let board_str = self.board.map(apply_on_row).join("\n------\n");
        terminal::disable_raw_mode()?;
        io::stdout().execute(terminal::Clear(terminal::ClearType::All))?;
        println!();
        println!(" - Movement are arrow keys or hjkl.");
        println!(" - <Space> places the symbol.");
        println!(" - <Escape> exits the game.");
        println!();
        println!("Have fun! :)");
        println!();
        // print!("{}", board_str);
        terminal::enable_raw_mode()
    }
}
