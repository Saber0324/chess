use crate::Board;
use crate::Color;
use crate::Piece;
use crate::board::api::CastleRights;

impl Board {
    pub fn get_square(&self, file: i8, rank: i8) -> Option<Piece> {
        self.squares[Board::get_index(file, rank) as usize]
    }

    pub fn get_index(file: i8, rank: i8) -> i8 {
        (rank * 8) + (file)
    }

    pub fn file_of(square: i8) -> i8 {
        square % 8
    }

    pub fn rank_of(square: i8) -> i8 {
        square / 8
    }

    pub fn offset(file: i8, rank: i8, file_steps: i8, rank_steps: i8) -> Option<(i8, i8)> {
        let new_file = file + file_steps;
        let new_rank = rank + rank_steps;
        if (0..8).contains(&new_file) && (0..8).contains(&new_rank) {
            Some((new_file, new_rank))
        } else {
            None
        }
    }

    pub fn replace(&mut self, file: i8, rank: i8, piece: Option<Piece>) {
        let index = Board::get_index(file, rank);
        self.squares[index as usize] = piece;
    }

    pub fn replace_by_index(&mut self, index: i8, piece: Option<Piece>) {
        self.replace(Board::file_of(index), Board::rank_of(index), piece);
    }

    pub fn set_rank(&mut self, rank: i8, piece: Piece) {
        for file in 0..8 {
            self.replace(file, rank, Some(piece));
        }
    }

    pub(super) fn get_castle_rights(&self, color: Color) -> CastleRights {
        match color {
            Color::White => self.white_castle_rights,
            Color::Black => self.black_castle_rights,
        }
    }

    pub(super) fn set_castle_rights(&mut self, color: Color, rights: CastleRights) {
        match color {
            Color::White => self.white_castle_rights = rights,
            Color::Black => self.black_castle_rights = rights,
        }
    }

    /// True if `by` has a piece matching `kind` on this square. Off-board squares return false.
    pub(super) fn has_piece_at(
        &self,
        file: i8,
        rank: i8,
        by: Color,
        kind: impl Fn(&Piece) -> bool,
    ) -> bool {
        if !(0..8).contains(&file) || !(0..8).contains(&rank) {
            return false;
        }
        matches!(self.get_square(file, rank), Some(p) if p.color() == by && kind(&p))
    }

    pub fn get_king(&self, color: Color) -> (i8, i8) {
        match color {
            Color::White => self.white_king_pos,
            Color::Black => self.black_king_pos,
        }
    }
}
