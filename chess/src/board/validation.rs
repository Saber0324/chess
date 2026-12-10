use crate::{
    Board, Color, Piece,
    board::CastleRights,
    moves::{Move, MoveKind},
};

pub struct IllegalMove;

impl Board {
    // Move application.
    /// Returns `MoveKind` representing the kind of move.
    ///
    /// It should only get legal moves.
    fn classify(&self, m: Move) -> MoveKind {
        let (file, rank) = m.source;
        let (new_file, new_rank) = m.dest;

        let source_piece = self
            .get_square(file, rank)
            .expect("Should always get a valid piece");

        match source_piece {
            Piece::Pawn(_) => {
                let pawn_direction = {
                    if let Color::White = source_piece.color() {
                        1
                    } else {
                        -1
                    }
                };
                if new_rank == rank + pawn_direction && new_file == file {
                    MoveKind::Normal
                } else if new_rank == rank + pawn_direction * 2 && new_file == file {
                    MoveKind::DoublePush
                } else if (new_rank == rank + pawn_direction)
                    && (new_file == file + 1 || new_file == file - 1)
                    && Some(m.dest) == self.en_passant
                {
                    MoveKind::EnPassant
                } else {
                    MoveKind::Normal
                }
            }
            Piece::King(_) => {
                if new_file == file + 2 {
                    MoveKind::CastleKingSide
                } else if new_file == file - 2 {
                    MoveKind::CastleQueenSide
                } else {
                    MoveKind::Normal
                }
            }
            _ => MoveKind::Normal,
        }
    }

    /// Checks if  `m` is a valid `Move`.
    ///
    /// # Errors
    ///
    /// Returns `IllegalMove` if the move does not pass the validation.
    pub(super) fn validate_move(&self, m: Move) -> Result<(), IllegalMove> {
        let (file, rank) = m.source;
        let source_piece = self.get_square(file, rank).ok_or(IllegalMove)?;

        let color = source_piece.color();

        if color != self.player_turn || !self.generate_moves(m.source, source_piece).contains(&m) {
            return Err(IllegalMove);
        }

        let mut board = self.clone();
        let kind = self.classify(m);
        let legal = {
            board.apply_unchecked_move(m);
            let (king_file, king_rank) = board.get_king(color);

            match kind {
                MoveKind::CastleQueenSide => {
                    !self.is_square_attacked((file, rank), !color)
                        && !board.is_square_attacked((file - 1, rank), !color)
                        && !board.is_square_attacked((file - 2, rank), !color)
                }
                MoveKind::CastleKingSide => {
                    !self.is_square_attacked((file, rank), !color)
                        && !board.is_square_attacked((file + 1, rank), !color)
                        && !board.is_square_attacked((file + 2, rank), !color)
                }
                MoveKind::Normal | MoveKind::DoublePush | MoveKind::EnPassant => {
                    !board.is_square_attacked((king_file, king_rank), !color)
                }
            }
        };

        if legal { Ok(()) } else { Err(IllegalMove) }
    }

    /// Changes the board without checking for legality.
    ///
    /// # Panics
    ///
    /// Panics when trying to move a missing piece.
    /// Changes the board without checking for legality.
    ///
    /// # Panics
    ///
    /// Panics when trying to move a missing piece.
    pub(super) fn apply_unchecked_move(&mut self, m: Move) {
        let (file, rank) = m.source;
        let (new_file, new_rank) = m.dest;

        let kind = self.classify(m);
        let piece = self.get_square(file, rank).unwrap();

        self.en_passant = None;

        if let Piece::King(c) = piece {
            match c {
                Color::White => self.white_king_pos = m.dest,
                Color::Black => self.black_king_pos = m.dest,
            }
            self.set_castle_rights(c, CastleRights::None);
        }

        self.revoke_castle_rights_on(m.source);
        self.revoke_castle_rights_on(m.dest);

        match kind {
            MoveKind::EnPassant => self.replace(new_file, rank, None),
            MoveKind::DoublePush => {
                self.en_passant = Some((file, (rank + new_rank) / 2));
            }
            MoveKind::CastleKingSide => {
                self.replace(7, rank, None);
                self.replace(5, rank, Some(Piece::Rook(piece.color())));
            }
            MoveKind::CastleQueenSide => {
                self.replace(0, rank, None);
                self.replace(3, rank, Some(Piece::Rook(piece.color())));
            }
            _ => {}
        }

        self.replace(file, rank, None);
        self.replace(new_file, new_rank, Some(piece));
        self.player_turn = !self.player_turn;
    }

    /// Clears the castle right from a corner square, if there is one.
    fn revoke_castle_rights_on(&mut self, square: (i8, i8)) {
        let (color, queen_side) = match square {
            (0, 0) => (Color::White, true),
            (7, 0) => (Color::White, false),
            (0, 7) => (Color::Black, true),
            (7, 7) => (Color::Black, false),
            _ => return,
        };
        let current = self.get_castle_rights(color);
        let updated = match (current, queen_side) {
            (CastleRights::Both, true) => CastleRights::KingSide,
            (CastleRights::Both, false) => CastleRights::QueenSide,
            (CastleRights::QueenSide, true) => CastleRights::None,
            (CastleRights::KingSide, false) => CastleRights::None,
            _ => current,
        };
        self.set_castle_rights(color, updated);
    }
}

#[cfg(test)]
mod validate_move_tests {
    use super::*;
    #[test]
    fn kingside_castle_rejected_when_transit_attacked() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));
        board.replace(0, 0, Some(Piece::Rook(Color::White)));
        board.replace(7, 0, Some(Piece::Rook(Color::White)));
        board.replace(5, 2, Some(Piece::Queen(Color::Black)));

        let castle = Move::new((4, 0), (6, 0), None);
        assert!(board.validate_move(castle).is_err());
    }

    #[test]
    fn queenside_castle_rejected_when_king_in_check() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));
        board.replace(0, 0, Some(Piece::Rook(Color::White)));
        board.replace(7, 0, Some(Piece::Rook(Color::White)));
        board.replace(4, 2, Some(Piece::Rook(Color::Black)));

        let castle = Move::new((4, 0), (2, 0), None);
        assert!(board.validate_move(castle).is_err());
    }

    #[test]
    fn king_move_into_check_rejected() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));
        board.replace(5, 2, Some(Piece::Queen(Color::Black)));

        let into_check = Move::new((4, 0), (3, 0), None);
        assert!(board.validate_move(into_check).is_err());
    }

    #[test]
    fn king_can_step_out_of_check() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));
        board.replace(4, 2, Some(Piece::Rook(Color::Black)));

        assert!(board.validate_move(Move::new((4, 0), (3, 0), None)).is_ok());
    }

    #[test]
    fn castles_allowed_when_path_is_safe() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));
        board.replace(0, 0, Some(Piece::Rook(Color::White)));
        board.replace(7, 0, Some(Piece::Rook(Color::White)));
        board.replace(0, 7, Some(Piece::Queen(Color::Black)));

        assert!(board.validate_move(Move::new((4, 0), (6, 0), None)).is_ok());
        assert!(board.validate_move(Move::new((4, 0), (2, 0), None)).is_ok());
    }

    #[test]
    fn en_passant_into_check_rejected() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));
        board.replace(4, 4, Some(Piece::Pawn(Color::White)));

        board.replace(3, 4, Some(Piece::Pawn(Color::Black)));
        board.replace(4, 7, Some(Piece::Rook(Color::Black)));

        board.en_passant = Some((3, 5));

        let into_check = Move::new((4, 4), (3, 5), None);
        assert!(board.validate_move(into_check).is_err());
    }

    #[test]
    fn en_passant_allowed_when_king_safe() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));
        board.replace(4, 4, Some(Piece::Pawn(Color::White)));
        board.replace(3, 4, Some(Piece::Pawn(Color::Black)));
        board.en_passant = Some((3, 5));

        let ep = Move::new((4, 4), (3, 5), None);
        assert!(board.validate_move(ep).is_ok());
    }
}

#[cfg(test)]
mod apply_unchecked_move_tests {
    use super::*;

    #[test]
    fn normal_move_moves_piece_and_flips_turn() {
        let mut board = Board::new();
        board.replace(0, 1, Some(Piece::Knight(Color::White)));

        board.apply_unchecked_move(Move::new((0, 1), (2, 2), None));

        assert_eq!(board.get_square(0, 1), None);
        assert_eq!(board.get_square(2, 2), Some(Piece::Knight(Color::White)));
        assert_eq!(board.player_turn, Color::Black);
    }

    #[test]
    fn king_move_updates_position_and_clears_both_rights() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));

        board.apply_unchecked_move(Move::new((4, 0), (4, 1), None));

        assert_eq!(board.white_king_pos, (4, 1));
        assert_eq!(board.get_castle_rights(Color::White), CastleRights::None);
        assert_eq!(board.get_castle_rights(Color::Black), CastleRights::Both);
    }

    #[test]
    fn rook_leaving_corner_clears_that_side() {
        let mut board = Board::new();
        board.replace(0, 0, Some(Piece::Rook(Color::White)));

        board.apply_unchecked_move(Move::new((0, 0), (0, 3), None));

        assert_eq!(
            board.get_castle_rights(Color::White),
            CastleRights::KingSide
        );
    }

    #[test]
    fn capture_on_corner_clears_opponent_side() {
        let mut board = Board::new();
        board.replace(0, 0, Some(Piece::Rook(Color::White)));
        board.replace(0, 7, Some(Piece::Rook(Color::Black)));

        board.apply_unchecked_move(Move::new((0, 0), (0, 7), None));

        assert_eq!(
            board.get_castle_rights(Color::White),
            CastleRights::KingSide
        );
        assert_eq!(
            board.get_castle_rights(Color::Black),
            CastleRights::KingSide
        );
        assert_eq!(board.get_square(0, 7), Some(Piece::Rook(Color::White)));
    }

    #[test]
    fn kingside_castle_moves_rook_too() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));
        board.replace(7, 0, Some(Piece::Rook(Color::White)));

        board.apply_unchecked_move(Move::new((4, 0), (6, 0), None));

        assert_eq!(board.get_square(6, 0), Some(Piece::King(Color::White)));
        assert_eq!(board.get_square(5, 0), Some(Piece::Rook(Color::White)));
        assert_eq!(board.get_square(7, 0), None);
        assert_eq!(board.get_square(4, 0), None);
        assert_eq!(board.white_king_pos, (6, 0));
    }

    #[test]
    fn queenside_castle_moves_rook_too() {
        let mut board = Board::new();
        board.replace(4, 0, Some(Piece::King(Color::White)));
        board.replace(0, 0, Some(Piece::Rook(Color::White)));

        board.apply_unchecked_move(Move::new((4, 0), (2, 0), None));

        assert_eq!(board.get_square(2, 0), Some(Piece::King(Color::White)));
        assert_eq!(board.get_square(3, 0), Some(Piece::Rook(Color::White)));
        assert_eq!(board.get_square(0, 0), None);
        assert_eq!(board.get_square(4, 0), None);
    }

    #[test]
    fn double_push_sets_en_passant_to_skipped_square() {
        let mut board = Board::new();
        board.replace(4, 1, Some(Piece::Pawn(Color::White)));

        board.apply_unchecked_move(Move::new((4, 1), (4, 3), None));

        assert_eq!(board.en_passant, Some((4, 2)));
    }

    #[test]
    fn next_move_clears_en_passant() {
        let mut board = Board::new();
        board.replace(4, 1, Some(Piece::Pawn(Color::White)));
        board.replace(0, 6, Some(Piece::Pawn(Color::Black)));

        board.apply_unchecked_move(Move::new((4, 1), (4, 3), None));
        board.apply_unchecked_move(Move::new((0, 6), (0, 5), None));

        assert_eq!(board.en_passant, None);
    }

    #[test]
    fn en_passant_removes_captured_pawn() {
        let mut board = Board::new();
        board.replace(1, 4, Some(Piece::Pawn(Color::White)));
        board.replace(2, 4, Some(Piece::Pawn(Color::Black)));
        board.en_passant = Some((2, 5));

        board.apply_unchecked_move(Move::new((1, 4), (2, 5), None));

        assert_eq!(board.get_square(1, 4), None);
        assert_eq!(board.get_square(2, 4), None);
        assert_eq!(board.get_square(2, 5), Some(Piece::Pawn(Color::White)));
        assert_eq!(board.en_passant, None);
    }
}
