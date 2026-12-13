#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum PieceType {
    #[default]
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Side {
    #[default]
    White,
    Black,
}

impl From<Side> for bool {
    fn from(value: Side) -> Self {
        match value {
            Side::White => true,
            Side::Black => false,
        }
    }
}

impl From<PieceType> for i32 {
    fn from(value: PieceType) -> Self {
        match value {
            PieceType::Pawn => 0,
            PieceType::Knight => 1,
            PieceType::Bishop => 2,
            PieceType::Rook => 3,
            PieceType::Queen => 4,
            PieceType::King => 5,
        }
    }
}

impl From<i32> for PieceType {
    fn from(value: i32) -> Self {
        match value {
            1 => PieceType::Knight,
            2 => PieceType::Bishop,
            3 => PieceType::Rook,
            4 => PieceType::Queen,
            5 => PieceType::King,
            _ => PieceType::Pawn,
        }
    }
}
