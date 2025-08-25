use rand::Rng;

use super::cell::Cell;

pub struct Bot {
    pub symbol: Cell,
}

impl Bot {
    pub fn new(symbol: Cell) -> Bot {
        Bot { symbol }
    }

    pub fn place_symbol(&self, board: &mut [[Cell; 3]; 3]) {
        if let Some((x, y)) = self.last_step_before_victory(board, self.symbol) {
            board[x][y] = self.symbol;
            return;
        }
        let oponents_symbol = match self.symbol {
            Cell::O => Cell::X,
            Cell::X => Cell::O,
            _ => panic!("The bot has a non-playing symbol!"),
        };
        if let Some((x, y)) = self.last_step_before_victory(board, oponents_symbol) {
            board[x][y] = self.symbol;
            return;
        }
        self.random_step(board);
    }

    fn last_step_before_victory(
        &self,
        board: &[[Cell; 3]; 3],
        symbol: Cell,
    ) -> Option<(usize, usize)> {
        if let Some((x, y)) = self.find_victorious_cell(board, symbol) {
            return Some((x, y));
        }
        let transposed_board: [[Cell; 3]; 3] = (0..board.len())
            .map(|row_id| board.map(|row| row[row_id]))
            .collect::<Vec<[Cell; 3]>>()
            .try_into()
            .unwrap();
        if let Some((y, x)) = self.find_victorious_cell(&transposed_board, symbol) {
            return Some((x, y));
        }
        let diagonal: [Cell; 3] = (0..board.len())
            .map(|x| board[x][x])
            .collect::<Vec<Cell>>()
            .try_into()
            .unwrap();
        if let Some(x) = self.find_victorious_cell_in_diagonal(&diagonal, symbol) {
            return Some((x, x));
        }
        let diagonal: [Cell; 3] = (0..board.len())
            .map(|x| board[x][board.len() - 1 - x])
            .collect::<Vec<Cell>>()
            .try_into()
            .unwrap();
        if let Some(x) = self.find_victorious_cell_in_diagonal(&diagonal, symbol) {
            return Some((x, board.len() - 1 - x));
        }
        None
    }

    fn find_victorious_cell(&self, board: &[[Cell; 3]; 3], symbol: Cell) -> Option<(usize, usize)> {
        let is_victorious = |row: &[Cell; 3]| {
            row.iter().map(|x| (*x == symbol) as usize).sum::<usize>() == board.len() - 1
        };
        let get_victorious_column = |row: &[Cell; 3]| {
            row.iter()
                .enumerate()
                .find(|y| *(y.1) == Cell::Empty)
                .map(|y| y.0)
                .expect("Victorious row does not contain Empty cell!")
        };
        board
            .iter()
            .enumerate()
            .filter(|row| row.1.contains(&Cell::Empty))
            .find(|row| is_victorious(row.1))
            .map(|x| (x.0, get_victorious_column(x.1)))
    }

    fn find_victorious_cell_in_diagonal(
        &self,
        diagonal: &[Cell; 3],
        symbol: Cell,
    ) -> Option<usize> {
        let n_bot_symbols = diagonal
            .iter()
            .map(|x| (*x == symbol) as usize)
            .sum::<usize>();
        if n_bot_symbols == diagonal.len() - 1 {
            return diagonal
                .iter()
                .enumerate()
                .find(|x| *(x.1) == Cell::Empty)
                .map(|x| x.0);
        }
        None
    }

    fn random_step(&self, board: &mut [[Cell; 3]; 3]) {
        let x_indices: Vec<usize> = board
            .iter()
            .enumerate()
            .filter(|row| row.1.contains(&Cell::Empty))
            .map(|x| x.0)
            .collect();
        assert_ne!(x_indices.len(), 0, "The board is full!");
        let x_index = rand::thread_rng().gen_range(0..x_indices.len());
        let x = x_indices[x_index];
        let y_indices: Vec<usize> = board[x]
            .iter()
            .enumerate()
            .filter(|row| *row.1 == Cell::Empty)
            .map(|x| x.0)
            .collect();
        assert_ne!(y_indices.len(), 0, "The selected row is full!");
        let y_index = rand::thread_rng().gen_range(0..y_indices.len());
        let y = y_indices[y_index];
        board[x][y] = self.symbol;
    }
}
