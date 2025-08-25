use crossterm::{ExecutableCommand, cursor, event::read, terminal};
use std::io;

use super::{bot::Bot, cell::Cell, player::Player};

pub struct TicTacToe<'a> {
    player: &'a mut Player,
    bot: &'a Bot,
    board: [[Cell; 3]; 3],
}

impl<'a> TicTacToe<'a> {
    pub fn new(player: &'a mut Player, bot: &'a Bot) -> TicTacToe<'a> {
        TicTacToe {
            player,
            bot,
            board: [[Cell::Empty; 3]; 3],
        }
    }

    pub fn start(&mut self) -> io::Result<()> {
        match self.player.symbol {
            Cell::X => {
                if self.bot.symbol != Cell::O {
                    panic!("Player is X while the bot is not O!");
                }
                self.player_starts_game_loop()?;
            }
            Cell::O => {
                if self.bot.symbol != Cell::X {
                    panic!("Player is O while the bot is not X!");
                }
                self.bot_starts_game_loop()?;
            }
            Cell::Empty => panic!("Player is neither O nor X!"),
        }
        Ok(())
    }

    fn player_starts_game_loop(&mut self) -> io::Result<()> {
        loop {
            self.print_board()?;
            self.player.place_symbol(&mut self.board)?;
            if self.player.to_exit {
                break;
            }
            if self.check_victory(self.player.symbol) {
                self.finish_the_game("You are a winner!")?;
                break;
            }
            if self.check_tie() {
                self.finish_the_game("It's a tie!")?;
                break;
            }
            self.bot.place_symbol(&mut self.board);
            if self.check_victory(self.bot.symbol) {
                self.finish_the_game("You have lost!")?;
                break;
            }
        }
        Ok(())
    }

    fn bot_starts_game_loop(&mut self) -> io::Result<()> {
        loop {
            self.bot.place_symbol(&mut self.board);
            if self.player.to_exit {
                break;
            }
            if self.check_victory(self.bot.symbol) {
                self.finish_the_game("You have lost!")?;
                break;
            }
            if self.check_tie() {
                self.finish_the_game("It's a tie!")?;
                break;
            }
            self.print_board()?;
            self.player.place_symbol(&mut self.board)?;
            if self.check_victory(self.player.symbol) {
                self.finish_the_game("You are a winner!")?;
                break;
            }
        }
        Ok(())
    }

    fn check_victory(&self, symbol: Cell) -> bool {
        let on_row = |row: &[Cell; 3]| row.iter().all(|x| x == &symbol);
        let on_column = |column_idx| self.board.iter().all(|row| row[column_idx] == symbol);
        self.board.iter().any(on_row)
            || (0..self.board.len()).any(on_column)
            || (0..self.board.len()).all(|x| self.board[x][x] == symbol)
            || (0..self.board.len()).all(|x| self.board[x][self.board.len() - 1 - x] == symbol)
    }

    fn check_tie(&self) -> bool {
        !self.board.iter().any(|row| row.contains(&Cell::Empty))
    }

    fn finish_the_game(&self, end_game_msg: &str) -> io::Result<()> {
        self.print_board()?;
        terminal::disable_raw_mode()?;
        let (_, screen_bottom) = terminal::size()?;
        let coordinates = cursor::MoveTo(6, screen_bottom);
        io::stdout().execute(coordinates)?;
        println!("\n{}", end_game_msg);
        println!("Press any key to continue ...");
        terminal::enable_raw_mode()?;
        read()?;
        terminal::disable_raw_mode()?;
        Ok(())
    }

    fn print_board(&self) -> io::Result<()> {
        let apply_on_row = |row: [Cell; 3]| row.map(|cell| cell.to_string()).join("|");
        let board_str = self.board.map(apply_on_row).join("\n------\n");
        terminal::disable_raw_mode()?;
        io::stdout().execute(terminal::Clear(terminal::ClearType::All))?;
        println!();
        println!(" - Movement are arrow keys or hjkl.");
        println!(" - <Space> places the symbol.");
        println!(" - <Escape> exits the game.");
        println!();
        println!("Have fun! :)");
        println!();
        print!("{}", board_str);
        terminal::enable_raw_mode()?;
        Ok(())
    }
}
