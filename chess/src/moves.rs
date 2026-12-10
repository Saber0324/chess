use crate::Piece;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Move {
    pub(crate) source: (i8, i8),
    pub(crate) dest: (i8, i8),
    pub(crate) promotion: Option<Piece>,
}

impl Move {
    /// Creates a new `Move` starting at `source` and finishing at `dest`.
    /// With an optional `promotion` field.
    pub fn new(source: (i8, i8), dest: (i8, i8), promotion: Option<Piece>) -> Self {
        Self {
            source,
            dest,
            promotion,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MoveKind {
    EnPassant,
    DoublePush,
    CastleQueenSide,
    CastleKingSide,
    Normal,
}
