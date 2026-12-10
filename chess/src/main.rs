use chess::{Board, Move};
use std::io::{self, Write};
use std::thread::sleep;
use std::time::Duration;

const SPANISH: &[&str] = &[
    "e2e4", "e7e5", // 1. e4 e5
    "g1f3", "b8c6", // 2. Nf3 Nc6
    "f1b5", "a7a6", // 3. Bb5 a6
    "b5a4", "g8f6", // 4. Ba4 Nf6
    "e1g1", "f8e7", // 5. O-O Be7
];

/// Converts a square like "e2" into the engine's (file, rank), with a1 = (0, 0).
fn square(s: &str) -> (i8, i8) {
    let b = s.as_bytes();
    (
        i8::try_from(b[0] - b'a').expect("Shouldn't overflow"),
        i8::try_from(b[1] - b'1').expect("Shouldn't overflow"),
    )
}

fn parse(uci: &str) -> Move {
    Move::new(square(&uci[0..2]), square(&uci[2..4]), None)
}

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout()
        .flush()
        .expect("Should be able to flush stdout");
}

fn main() {
    let mut board = Board::default();
    let delay = Duration::from_millis(800);

    for (i, uci) in SPANISH.iter().enumerate() {
        let side = if i % 2 == 0 { "White" } else { "Black" };
        let number = i / 2 + 1;

        if board.apply_move(parse(uci)).is_err() {
            println!("Illegal move in the script: {uci}");
            break;
        }

        clear_screen();
        board.display();
        println!("\nMove {number}: {side} plays {uci}");
        sleep(delay);
    }

    println!("\nSpanish opening finished.");
}
