use std::io;
use rand;

fn parse_input(input: &str) -> Option<(usize, usize)> {
    let mut chars = input.chars();
    let col = chars.next()?;
    let row = chars.next()?;

    let x = match row {
        '1' => 0,
        '2' => 1,
        '3' => 2,
        _ => return None
    };

    let y = match col {
        'a' => 0,
        'b' => 1,
        'c' => 2,
        _ => return None
    };

    Some((x, y))
}

pub fn run_game() -> Result<(), String> {
    let mut input = String::new();
    let mut board = Board::new();

    println!("Welcome to tic-tac-toe! Enter q to quit.");
    println!("Play against AI? (y/n): ");

    if let Err(e) = io::stdin().read_line(&mut input) {
        return Err(format!("Input read failed!: {e}"));
    }

    let mut ai_enabled = false;

    if input == "y\n" {
        println!("AI enabled! You will play as X.");
        ai_enabled = true;
    }

    let mut x_or_o = 'X';
    

    loop {
        println!("Player {}, it's your turn. Enter your move (e.g., a1, b2, c3): ", x_or_o);
        board.print_board();

        input.clear();
        if let Err(e) = io::stdin().read_line(&mut input) {
            return Err(format!("Input read failed!: {e}"));
        }

        if input == "q\n" {
            println!("Thanks for playing!");
            break;
        }

        if let Some(coordinates) = parse_input(&input) {
            if let Err(e) = board.update_at(coordinates, x_or_o) {
                println!("Error: {e}");
                continue;
            }

            if board.check_win(x_or_o) {
                board.print_board();
                println!("Player {} wins!", x_or_o);
                break;
            }

            if ai_enabled {
                board.play_random_move('O');
                if board.check_win('O') {
                    board.print_board();
                    println!("Player O (AI) wins!");
                    break;
                }
            }
            else {
                x_or_o = if x_or_o == 'X' { 'O' } else { 'X' };    
            }

            if board.return_valid_moves().is_empty() {
                board.print_board();
                println!("It's a draw!");
                break;
            }
            
        } else {
            println!("Invalid input! Please enter a valid move (e.g., a1, b2, c3).");
        }
    }

    Ok(())
}

pub struct Board {
    pub state: [[char; 3]; 3]
}

impl Board {
    pub fn new() -> Board {
        Board { state: [
            ['-', '-', '-'], 
            ['-', '-', '-'], 
            ['-', '-', '-']
        ]}
    }

    fn update_at(&mut self, coordinates: (usize, usize), input: char) -> Result<(), String> {
        let (x, y) = coordinates;

        if self.state[x][y] == '-' {
            self.state[x][y] = input;
            Ok(())
        } else {
            Err("Cell is already occupied".to_string())
        }
    }

    fn print_board(&self) {
        print!("   a  b  c\n");
            for i in 0..3 {
                print!("{} ", i + 1);
                    for j in 0..3 {
                        print!(" {} ", self.state[i][j]);
                    }
                print!("\n");
            }
    }

    fn check_win(&self, player: char) -> bool {
        // Check rows and columns
        for i in 0..3 {
            if self.state[i][0] == player && self.state[i][1] == player && self.state[i][2] == player {
                return true;
            }
            if self.state[0][i] == player && self.state[1][i] == player && self.state[2][i] == player {
                return true;
            }
        }

        // Check diagonals
        if self.state[0][0] == player && self.state[1][1] == player && self.state[2][2] == player {
            return true;
        }
        if self.state[0][2] == player && self.state[1][1] == player && self.state[2][0] == player {
            return true;
        }

        false
    }

    fn return_valid_moves(&self) -> Vec<(usize, usize)> {
        let mut valid_moves = Vec::new();

        for i in 0..3 {
            for j in 0..3 {
                if self.state[i][j] == '-' {
                    valid_moves.push((i, j));
                }
            }
        }

        valid_moves
    }

    fn play_random_move(&mut self, player: char) {
        let valid_moves = self.return_valid_moves();
        if !valid_moves.is_empty() {
            let random_index = rand::random::<u32>() % valid_moves.len() as u32;
            let (x, y) = valid_moves[random_index as usize];
            self.update_at((x, y), player).expect("Failed to play random move");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        assert_eq!(parse_input("a1"), Some((0, 0)));
        assert_eq!(parse_input("b2"), Some((1, 1)));
        assert_eq!(parse_input("c3"), Some((2, 2)));
        assert_eq!(parse_input("d4"), None);
        assert_eq!(parse_input("a4"), None);
        assert_eq!(parse_input("d1"), None);
    }

    #[test]
    fn test_board_update() {
        let mut board = Board::new();
        assert_eq!(board.update_at((0, 0), 'X'), Ok(()));
        assert_eq!(board.state[0][0], 'X');
        assert_eq!(board.update_at((0, 0), 'O'), Err("Cell is already occupied".to_string()));
    }

    #[test]
    fn test_win_conditions() {
        let mut board = Board::new();
        board.update_at((0, 0), 'X').unwrap();
        board.update_at((0, 1), 'X').unwrap();
        board.update_at((0, 2), 'X').unwrap();
        assert!(board.check_win('X'));

        let mut board = Board::new();
        board.update_at((0, 0), 'O').unwrap();
        board.update_at((1, 1), 'O').unwrap();
        board.update_at((2, 2), 'O').unwrap();
        assert!(board.check_win('O'));

        let mut board = Board::new();
        board.update_at((0, 2), 'X').unwrap();
        board.update_at((1, 1), 'X').unwrap();
        board.update_at((2, 0), 'X').unwrap();
        assert!(board.check_win('X'));
    }

    #[test]
    fn test_return_valid_moves() {
        let mut board = Board::new();
        board.update_at((0, 0), 'X').unwrap();
        board.update_at((1, 1), 'O').unwrap();
        board.update_at((2, 2), 'X').unwrap();

        assert_eq!(board.return_valid_moves(), vec![(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)]);
    }    
}
