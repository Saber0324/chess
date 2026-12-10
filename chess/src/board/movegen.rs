use crate::Board;
use crate::Color;
use crate::Piece;
use crate::board::CastleRights;
use crate::moves::Move;

impl Board {
    /// Walks each ray from `square` and returns true if the first piece hit is `by`'s and matches `kind`.
    fn ray_attacks(
        &self,
        square: (i8, i8),
        steps: &[(i8, i8)],
        by: Color,
        kind: impl Fn(&Piece) -> bool + Copy,
    ) -> bool {
        let (file, rank) = square;
        for &(file_steps, rank_steps) in steps {
            let (mut f, mut r) = (file, rank);
            while let Some((nf, nr)) = Board::offset(f, r, file_steps, rank_steps) {
                if let Some(p) = self.get_square(nf, nr) {
                    if p.color() == by && kind(&p) {
                        return true;
                    }
                    break;
                }
                (f, r) = (nf, nr);
            }
        }
        false
    }

    /// Returns true if the provided `square` is attacked by a piece of `by`'s `Color`.
    pub(super) fn is_square_attacked(&self, square: (i8, i8), by: Color) -> bool {
        let (file, rank) = square;

        let pawn_back = if let Color::White = by { -1 } else { 1 };

        let knight = Board::KNIGHT_OFFSETS.iter().any(|&(df, dr)| {
            self.has_piece_at(file + df, rank + dr, by, |p| matches!(p, Piece::Knight(_)))
        });
        let king = Board::KING_OFFSETS.iter().any(|&(df, dr)| {
            self.has_piece_at(file + df, rank + dr, by, |p| matches!(p, Piece::King(_)))
        });
        let pawn = [(-1, pawn_back), (1, pawn_back)].iter().any(|&(df, dr)| {
            self.has_piece_at(file + df, rank + dr, by, |p| matches!(p, Piece::Pawn(_)))
        });
        let rook_or_queen = self.ray_attacks(square, Board::ROOK_OFFSETS, by, |p| {
            matches!(p, Piece::Rook(_) | Piece::Queen(_))
        });
        let bishop_or_queen = self.ray_attacks(square, Board::BISHOP_OFFSETS, by, |p| {
            matches!(p, Piece::Bishop(_) | Piece::Queen(_))
        });

        knight || king || pawn || rook_or_queen || bishop_or_queen
    }
}

impl CastleRights {
    pub(super) fn castle_offsets(self) -> &'static [(i8, i8)] {
        match self {
            CastleRights::QueenSide => &[(-2, 0)],
            CastleRights::KingSide => &[(2, 0)],
            CastleRights::None => &[],
            CastleRights::Both => &[(-2, 0), (2, 0)],
        }
    }
}

impl Board {
    // Offsets constants
    const KNIGHT_OFFSETS: &'static [(i8, i8)] = &[
        (2, 1),
        (2, -1),
        (-2, 1),
        (-2, -1),
        (1, 2),
        (-1, 2),
        (1, -2),
        (-1, -2),
    ];

    const KING_OFFSETS: &'static [(i8, i8)] = &[
        (-1, -1),
        (0, -1),
        (1, -1),
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
    ];

    const ROOK_OFFSETS: &[(i8, i8)] = &[(1, 0), (-1, 0), (0, 1), (0, -1)];

    const BISHOP_OFFSETS: &'static [(i8, i8)] = &[(-1, -1), (1, -1), (1, 1), (-1, 1)];
}

impl Board {
    // Move logic

    /// Generates all available moves for `piece` starting at `from`.
    pub fn generate_moves(&self, from: (i8, i8), piece: Piece) -> Vec<Move> {
        match piece {
            Piece::Knight(_) => self.generate_jumping_moves(from),
            Piece::King(_) => {
                let mut moves = self.generate_jumping_moves(from);
                moves.append(&mut self.generate_castle_moves(from));
                moves
            }
            Piece::Rook(_) | Piece::Bishop(_) | Piece::Queen(_) => {
                self.generate_sliding_moves(from)
            }
            Piece::Pawn(_) => self.generate_pawn_moves(from),
        }
    }
    fn generate_castle_moves(&self, from: (i8, i8)) -> Vec<Move> {
        let (file, rank) = from;

        let color = match self.get_square(file, rank) {
            Some(piece) => piece.color(),
            None => return Vec::with_capacity(0),
        };

        let selected_offsets = self.get_castle_rights(color).castle_offsets();

        let mut possible_moves = Vec::new();
        for (file_steps, rank_steps) in selected_offsets {
            if let Some((n_file, n_rank)) = Board::offset(file, rank, *file_steps, *rank_steps) {
                let blocked_by_own = matches!(self.get_square(n_file, n_rank), Some(piece) if piece.color() == color);
                if !blocked_by_own {
                    let m = Move::new(from, (n_file, n_rank), None);
                    possible_moves.push(m);
                }
            }
        }
        possible_moves
    }

    fn generate_jumping_moves(&self, from: (i8, i8)) -> Vec<Move> {
        let (file, rank) = from;

        let (piece, color) = match self.get_square(file, rank) {
            Some(piece) => (piece, piece.color()),
            None => return Vec::with_capacity(0),
        };

        let selected_offets = match piece {
            Piece::Knight(_) => Board::KNIGHT_OFFSETS,
            Piece::King(_) => Board::KING_OFFSETS,
            other => panic!("{other:?} does not use jumping moves."),
        };

        let mut possible_moves = Vec::new();
        for (file_steps, rank_steps) in selected_offets {
            if let Some((n_file, n_rank)) = Board::offset(file, rank, *file_steps, *rank_steps) {
                let blocked_by_own = matches!(self.get_square(n_file, n_rank), Some(piece) if piece.color() == color);
                if !blocked_by_own {
                    let m = Move::new(from, (n_file, n_rank), None);
                    possible_moves.push(m);
                }
            }
        }
        possible_moves
    }

    fn generate_sliding_moves(&self, from: (i8, i8)) -> Vec<Move> {
        let (file, rank) = from;

        let (piece, color) = match self.get_square(file, rank) {
            Some(piece) => (piece, piece.color()),
            None => return Vec::with_capacity(0),
        };

        let queen_offsets = {
            let mut result: [(i8, i8); 8] = [(0, 0); 8];
            result[..Board::ROOK_OFFSETS.len()].copy_from_slice(Board::ROOK_OFFSETS);
            result[Board::ROOK_OFFSETS.len()..].copy_from_slice(Board::BISHOP_OFFSETS);
            result
        };

        let selected_offets = match piece {
            Piece::Rook(_) => Board::ROOK_OFFSETS,
            Piece::Bishop(_) => Board::BISHOP_OFFSETS,
            Piece::Queen(_) => queen_offsets.as_slice(),
            other => panic!("{other:?} does not use sliding moves."),
        };

        let mut possible_moves = Vec::new();
        for (file_steps, rank_steps) in selected_offets {
            let (mut f, mut r) = from;
            while let Some((n_file, n_rank)) = Board::offset(f, r, *file_steps, *rank_steps) {
                let moves = Move::new((file, rank), (n_file, n_rank), None);
                match self.get_square(n_file, n_rank) {
                    None => possible_moves.push(moves),
                    Some(piece) => {
                        if piece.color() != color {
                            possible_moves.push(moves);
                        }
                        break;
                    }
                }
                f = n_file;
                r = n_rank;
            }
        }
        possible_moves
    }

    fn generate_pawn_moves(&self, from: (i8, i8)) -> Vec<Move> {
        let (file, rank) = from;

        let color = match self.get_square(file, rank) {
            Some(piece) => piece.color(),
            None => return Vec::with_capacity(0),
        };

        let (direction, start_rank): (i8, i8) = match color {
            Color::White => (1, 1),
            Color::Black => (-1, 6),
        };

        let forward_steps = if rank == start_rank {
            vec![(0, direction), (0, 2 * direction)]
        } else {
            vec![(0, direction)]
        };

        let mut possible_moves = vec![];
        for (file_steps, rank_steps) in forward_steps {
            if let Some((n_file, n_rank)) = Board::offset(file, rank, file_steps, rank_steps) {
                if self.get_square(n_file, n_rank).is_some() {
                    break;
                }
                possible_moves.push(Move::new(from, (n_file, n_rank), None));
            }
        }

        let attack_offsets = [(-1, direction), (1, direction)];
        for (file_steps, rank_steps) in attack_offsets {
            if let Some((n_file, n_rank)) = Board::offset(file, rank, file_steps, rank_steps)
                && let Some(piece) = self.get_square(n_file, n_rank)
                && piece.color() != color
            {
                possible_moves.push(Move::new(from, (n_file, n_rank), None));
            }
        }

        if let Some((e_file, e_rank)) = self.en_passant {
            let direction = if let Color::White = color { 1 } else { -1 };

            let right_file = { if file == 7 { false } else { file + 1 == e_file } };

            let left_file = { if file == 0 { false } else { file - 1 == e_file } };

            let capture_rank = rank + direction == e_rank;

            let enemy_pawn = self.get_square(e_file, rank).is_some();

            if ((right_file || left_file) && capture_rank) && enemy_pawn {
                possible_moves.push(Move::new((file, rank), (e_file, e_rank), None));
            }
        }
        possible_moves
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn check_moves_from_a1(piece: Piece, expected_moves: HashSet<Move>) {
        let mut board = Board::new();
        board.replace(0, 0, Some(piece));
        board.white_castle_rights = CastleRights::None;

        assert_eq!(
            board
                .generate_moves((0, 0), piece)
                .into_iter()
                .collect::<HashSet<Move>>(),
            expected_moves
        );
    }

    fn new_move_from_a1(dest_file: i8, dest_rank: i8) -> Move {
        Move::new((0, 0), (dest_file, dest_rank), None)
    }

    #[test]
    fn generate_knight_moves() {
        let expected_moves: HashSet<Move> = {
            let moves = [new_move_from_a1(1, 2), new_move_from_a1(2, 1)];
            HashSet::from_iter(moves)
        };

        check_moves_from_a1(Piece::Knight(Color::White), expected_moves);
    }

    #[test]
    fn generate_king_moves() {
        let expected_moves = {
            let moves = [
                new_move_from_a1(0, 1),
                new_move_from_a1(1, 1),
                new_move_from_a1(1, 0),
            ];
            HashSet::from_iter(moves)
        };

        check_moves_from_a1(Piece::King(Color::White), expected_moves);
    }

    #[test]
    fn generate_rook_moves() {
        let expected_moves: HashSet<Move> = {
            let mut moves = vec![];
            for step in 1..8 {
                moves.push(new_move_from_a1(0, step));
                moves.push(new_move_from_a1(step, 0));
            }
            moves.into_iter().collect()
        };

        check_moves_from_a1(Piece::Rook(Color::White), expected_moves);
    }

    #[test]
    fn generate_bishop_moves() {
        let expected_moves: HashSet<Move> = {
            let mut moves = vec![];
            for step in 1..8 {
                moves.push(new_move_from_a1(step, step));
            }
            moves.into_iter().collect()
        };

        check_moves_from_a1(Piece::Bishop(Color::White), expected_moves);
    }

    #[test]
    fn generate_queen_moves() {
        let expected_moves: HashSet<Move> = {
            let mut moves = vec![];
            for step in 1..8 {
                moves.push(new_move_from_a1(0, step));
                moves.push(new_move_from_a1(step, 0));
                moves.push(new_move_from_a1(step, step));
            }
            moves.into_iter().collect()
        };

        check_moves_from_a1(Piece::Queen(Color::White), expected_moves);
    }

    #[test]
    fn generate_single_pawn_move() {
        let mut board = Board::new();
        let piece = Piece::Pawn(Color::White);

        board.replace(1, 2, Some(piece));

        let expected_moves = {
            let new_move = |dest_file, dest_rank| Move::new((1, 2), (dest_file, dest_rank), None);
            HashSet::from_iter([new_move(1, 3)])
        };

        assert_eq!(
            board
                .generate_moves((1, 2), piece)
                .into_iter()
                .collect::<HashSet<Move>>(),
            expected_moves
        );
    }

    #[test]
    fn generate_pawn_moves() {
        let mut board = Board::new();
        let piece = Piece::Pawn(Color::White);
        let attacked = Piece::Pawn(Color::Black);

        board.replace(1, 1, Some(piece));
        board.replace(0, 2, Some(piece));
        board.replace(2, 2, Some(attacked));

        let expected_moves = {
            let new_move = |dest_file, dest_rank| Move::new((1, 1), (dest_file, dest_rank), None);
            let moves = [new_move(1, 2), new_move(2, 2), new_move(1, 3)];
            HashSet::from(moves)
        };

        assert_eq!(
            board
                .generate_moves((1, 1), piece)
                .into_iter()
                .collect::<HashSet<Move>>(),
            expected_moves
        );
    }

    #[test]
    fn generate_castle_moves() {
        let mut board = Board::new();
        let king = Piece::King(Color::White);
        let rook = Piece::Rook(Color::White);
        let pawn = Piece::Pawn(Color::White);

        board.replace(4, 0, Some(king));

        board.replace(3, 1, Some(pawn));
        board.replace(4, 1, Some(pawn));
        board.replace(5, 1, Some(pawn));

        board.replace(0, 0, Some(rook));
        board.replace(7, 0, Some(rook));

        let expected_moves: HashSet<Move> = {
            let new_move = |dest_file, dest_rank| Move::new((4, 0), (dest_file, dest_rank), None);
            let moves = [
                new_move(2, 0),
                new_move(3, 0),
                new_move(5, 0),
                new_move(6, 0),
            ];
            HashSet::from_iter(moves)
        };

        assert_eq!(
            board
                .generate_moves((4, 0), king)
                .into_iter()
                .collect::<HashSet<Move>>(),
            expected_moves
        );
    }

    #[test]
    fn generate_en_passant_move() {
        let mut board = Board::new();
        let pawn = Piece::Pawn(Color::White);
        let b_pawn = Piece::Pawn(Color::Black);

        board.replace(3, 4, Some(pawn));

        board.replace(4, 4, Some(b_pawn));
        board.en_passant = Some((4, 5));

        let expected_moves: HashSet<Move> = {
            let new_move = |dest_file, dest_rank| Move::new((3, 4), (dest_file, dest_rank), None);
            let moves = [new_move(4, 5), new_move(3, 5)];
            HashSet::from_iter(moves)
        };

        assert_eq!(
            board
                .generate_moves((3, 4), pawn)
                .into_iter()
                .collect::<HashSet<Move>>(),
            expected_moves
        );
    }

    #[test]
    fn generate_wrong_en_passant_move() {
        let mut board = Board::new();
        let pawn = Piece::Pawn(Color::White);

        board.replace(3, 4, Some(pawn));

        board.en_passant = Some((4, 5));

        let expected_moves: HashSet<Move> = {
            let new_move = |dest_file, dest_rank| Move::new((3, 4), (dest_file, dest_rank), None);
            HashSet::from_iter([new_move(3, 5)])
        };

        assert_eq!(
            board
                .generate_moves((3, 4), pawn)
                .into_iter()
                .collect::<HashSet<Move>>(),
            expected_moves
        );
    }
}
