#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Piece {
    Pawn(Color),
    King(Color),
    Queen(Color),
    Bishop(Color),
    Knight(Color),
    Rook(Color),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Color {
    White,
    Black,
}

impl std::ops::Not for Color {
    type Output = Self;
    fn not(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
}

impl Piece {
    /// Returns the inner `Color` of `self`.
    pub fn color(self) -> Color {
        match self {
            Self::Pawn(c)
            | Self::King(c)
            | Self::Queen(c)
            | Self::Bishop(c)
            | Self::Knight(c)
            | Self::Rook(c) => c,
        }
    }

    /// Displays the pieces as their FEN symbol.
    pub fn display(self) -> char {
        let disp = match self {
            Self::Pawn(_) => 'P',
            Self::King(_) => 'K',
            Self::Queen(_) => 'Q',
            Self::Bishop(_) => 'B',
            Self::Knight(_) => 'N',
            Self::Rook(_) => 'R',
        };

        if self.color() == Color::Black {
            disp.to_ascii_lowercase()
        } else {
            disp
        }
    }

    /// Returns the constructor of each piece.
    pub const ALL: [fn(Color) -> Self; 6] = [
        Self::Pawn,
        Self::King,
        Self::Queen,
        Self::Rook,
        Self::Bishop,
        Self::Knight,
    ];

    /// Returns the max steps a piece can make from one point of the board
    /// to another.
    pub fn max_steps(self) -> i8 {
        match self {
            Self::Pawn(_) => 2,
            Self::King(_) | Self::Knight(_) => 1,
            _ => 7,
        }
    }
}
