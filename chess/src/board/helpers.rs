use crate::Board;
use crate::Color;
use crate::Piece;
use crate::board::CastleRights;

impl Board {
    /// Returns the contents of the square at `file` and `rank`.
    pub fn get_square(&self, file: i8, rank: i8) -> Option<Piece> {
        let idx = usize::try_from(Self::get_index(file, rank)).ok()?;
        self.squares.get(idx).copied().flatten()
    }

    /// Returns the index of the square at `file` and `rank`.
    pub fn get_index(file: i8, rank: i8) -> i8 {
        (rank * 8) + (file)
    }

    /// Returns the file of the square in the provided `index`.
    pub fn file_of(index: i8) -> i8 {
        index % 8
    }

    /// Returns the rank of the square in the provided `index`.
    pub fn rank_of(index: i8) -> i8 {
        index / 8
    }

    /// Returns the file and rank after moving `file_steps` and `rank_steps`, starting from `file`
    /// and `rank`, or `None` if it ends up at an invalid position.
    pub fn offset(file: i8, rank: i8, file_steps: i8, rank_steps: i8) -> Option<(i8, i8)> {
        let new_file = file + file_steps;
        let new_rank = rank + rank_steps;
        if (0..8).contains(&new_file) && (0..8).contains(&new_rank) {
            Some((new_file, new_rank))
        } else {
            None
        }
    }

    /// Replaces the contents of the square at `file` and `rank` for `piece`.
    pub fn replace(&mut self, file: i8, rank: i8, piece: Option<Piece>) {
        let Ok(index) = usize::try_from(Self::get_index(file, rank)) else {
            return;
        };
        self.squares[index] = piece;
    }

    /// Replaces the contents of the square at `index` for `piece`.
    pub fn replace_by_index(&mut self, index: i8, piece: Option<Piece>) {
        self.replace(Self::file_of(index), Self::rank_of(index), piece);
    }

    /// Replaces a whole `rank` for `piece`.
    pub fn set_rank(&mut self, rank: i8, piece: Piece) {
        for file in 0..8 {
            self.replace(file, rank, Some(piece));
        }
    }

    /// Returns the `CastleRights` for `color`.
    pub(super) fn get_castle_rights(&self, color: Color) -> CastleRights {
        match color {
            Color::White => self.white_castle_rights,
            Color::Black => self.black_castle_rights,
        }
    }

    /// Sets the `CastleRights` for `color`.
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

    /// Returns the `file, rank` where `color` king is at.
    pub fn get_king(&self, color: Color) -> (i8, i8) {
        match color {
            Color::White => self.white_king_pos,
            Color::Black => self.black_king_pos,
        }
    }
}
