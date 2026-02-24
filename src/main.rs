fn main() {
    tic_tac_toe::run_game().unwrap_or_else(|e|{
        eprintln!("Error: {e}");
    });
}