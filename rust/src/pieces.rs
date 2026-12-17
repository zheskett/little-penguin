use color_eyre::eyre::{Ok, bail};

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

impl From<PieceType> for usize {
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
