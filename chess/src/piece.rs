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
            Piece::Pawn(c)
            | Piece::King(c)
            | Piece::Queen(c)
            | Piece::Bishop(c)
            | Piece::Knight(c)
            | Piece::Rook(c) => c,
        }
    }

    /// Displays the pieces as their FEN symbol.
    pub fn display(self) -> char {
        let disp = match self {
            Piece::Pawn(_) => 'P',
            Piece::King(_) => 'K',
            Piece::Queen(_) => 'Q',
            Piece::Bishop(_) => 'B',
            Piece::Knight(_) => 'N',
            Piece::Rook(_) => 'R',
        };

        if let Color::Black = self.color() {
            disp.to_ascii_lowercase()
        } else {
            disp
        }
    }

    /// Returns the constructor of each piece.
    pub const ALL: [fn(Color) -> Piece; 6] = [
        Piece::Pawn,
        Piece::King,
        Piece::Queen,
        Piece::Rook,
        Piece::Bishop,
        Piece::Knight,
    ];

    /// Returns the max steps a piece can make from one point of the board
    /// to another.
    pub fn max_steps(self) -> i8 {
        match self {
            Piece::Pawn(_) => 2,
            Piece::King(_) | Piece::Knight(_) => 1,
            _ => 7,
        }
    }
}
