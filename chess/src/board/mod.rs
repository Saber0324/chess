mod helpers;
mod movegen;
mod validation;

pub use validation::IllegalMove;

use crate::moves::Move;
use crate::piece::{Color, Piece};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum CastleRights {
    Both,
    QueenSide,
    KingSide,
    None,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Board {
    pub(super) squares: [Option<Piece>; 64],
    pub(super) moves: Vec<Move>,
    pub(super) player_turn: Color,
    pub(super) white_castle_rights: CastleRights,
    pub(super) black_castle_rights: CastleRights,
    /// Position of the square that a pawn can move to at En Passant
    pub(super) en_passant: Option<(i8, i8)>,
    pub(super) white_king_pos: (i8, i8),
    pub(super) black_king_pos: (i8, i8),
}

impl Board {
    /// Creates a new empty board.
    ///
    /// It assumes the kings positions to be always in their right spot.
    pub fn new() -> Self {
        Self {
            squares: [None; 64],
            moves: vec![],
            player_turn: Color::White,
            white_castle_rights: CastleRights::Both,
            black_castle_rights: CastleRights::Both,
            en_passant: None,
            white_king_pos: (4, 0),
            black_king_pos: (4, 7),
        }
    }

    /// Displays the board to the terminal.
    ///
    /// Representing the pieces as letters and empty squares as dots.
    pub fn display(&self) {
        for rank in (0..8).rev() {
            for file in 0..8 {
                let square = self.get_square(file, rank);

                if let Some(piece) = square {
                    print!("{}", piece.display());
                } else {
                    print!(".");
                }
            }
            println!();
        }
    }

    /// Validates, then applies a move and puts it in the `Board`s move `Vec`.
    ///
    /// # Errors
    ///
    /// Returns `IllegalMove` if a move isn't valid.
    pub fn apply_move(&mut self, m: Move) -> Result<(), IllegalMove> {
        self.validate_move(m)?;
        self.apply_unchecked_move(m);
        self.moves.push(m);
        Ok(())
    }
}

const BACK_RANK: [fn(Color) -> Piece; 8] = [
    Piece::Rook,
    Piece::Knight,
    Piece::Bishop,
    Piece::Queen,
    Piece::King,
    Piece::Bishop,
    Piece::Knight,
    Piece::Rook,
];

impl Default for Board {
    /// Creates a board with the classic starting position
    fn default() -> Self {
        let mut board = Self::new();

        for (file, make) in BACK_RANK.into_iter().enumerate() {
            let file = i8::try_from(file).expect("Shouldn't overflow");
            board.replace_by_index(file, Some(make(Color::White)));
            board.replace_by_index(56 + file, Some(make(Color::Black)));
        }

        board.set_rank(1, Piece::Pawn(Color::White));
        board.set_rank(6, Piece::Pawn(Color::Black));
        board
    }
}

#[cfg(test)]
mod apply_move_tests {
    use super::*;
    #[test]
    fn illegal_move_leaves_board_and_history_unchanged() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));
        board.replace(5, 2, Some(Piece::Queen(Color::Black)));
        let before = board.clone();

        assert!(board.apply_move(Move::new((4, 0), (3, 0), None)).is_err());

        assert_eq!(board.squares, before.squares);
        assert_eq!(board.player_turn, before.player_turn);
        assert_eq!(board.moves, [] as [Move; 0]);
    }

    #[test]
    fn legal_move_is_recorded_in_history() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));

        let m = Move::new((4, 0), (4, 1), None);
        assert!(board.apply_move(m).is_ok());
        assert_eq!(board.moves, vec![m]);
    }
}
