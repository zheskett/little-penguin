use color_eyre::eyre::{Ok, bail};

pub const PIECES: [PieceType; 6] = [
    PieceType::Pawn,
    PieceType::Knight,
    PieceType::Bishop,
    PieceType::Rook,
    PieceType::Queen,
    PieceType::King,
];

pub const SIDES: [Side; 2] = [Side::White, Side::Black];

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

impl Side {
    #[inline]
    pub const fn other(self) -> Self {
        match self {
            Side::White => Side::Black,
            Side::Black => Side::White,
        }
    }
}

impl From<Side> for bool {
    fn from(value: Side) -> Self {
        match value {
            Side::White => false,
            Side::Black => true,
        }
    }
}

impl From<bool> for Side {
    fn from(value: bool) -> Self {
        match value {
            false => Side::White,
            true => Side::Black,
        }
    }
}

impl TryFrom<usize> for PieceType {
    type Error = color_eyre::Report;

    fn try_from(value: usize) -> color_eyre::Result<Self> {
        Ok(match value {
            0 => PieceType::Pawn,
            1 => PieceType::Knight,
            2 => PieceType::Bishop,
            3 => PieceType::Rook,
            4 => PieceType::Queen,
            5 => PieceType::King,
            _ => bail!("Invalid Piece Number: {value}"),
        })
    }
}

impl From<PieceType> for char {
    fn from(value: PieceType) -> Self {
        match value {
            PieceType::Pawn => 'p',
            PieceType::Knight => 'n',
            PieceType::Bishop => 'b',
            PieceType::Rook => 'r',
            PieceType::Queen => 'q',
            PieceType::King => 'k',
        }
    }
}

impl TryFrom<char> for PieceType {
    type Error = color_eyre::Report;

    fn try_from(value: char) -> color_eyre::Result<Self> {
        let value = value.to_ascii_lowercase();
        Ok(match value {
            'p' => PieceType::Pawn,
            'n' => PieceType::Knight,
            'b' => PieceType::Bishop,
            'r' => PieceType::Rook,
            'q' => PieceType::Queen,
            'k' => PieceType::King,
            _ => bail!("Invalid Piece Character: {value}"),
        })
    }
}
