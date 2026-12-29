use std::ops::Index;

use color_eyre::eyre::{Ok, bail};

use crate::board::Shift::{self};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) enum PieceType {
    #[default]
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl<T> Index<PieceType> for [T] {
    type Output = T;

    fn index(&self, index: PieceType) -> &Self::Output {
        &self[index as usize]
    }
}

impl PieceType {
    pub const fn is_slider(self) -> bool {
        matches!(self, PieceType::Bishop | PieceType::Rook | PieceType::Queen)
    }

    pub const fn is_horizontal_slider(self) -> bool {
        matches!(self, PieceType::Rook | PieceType::Queen)
    }

    pub const fn is_diagonal_slider(self) -> bool {
        matches!(self, PieceType::Bishop | PieceType::Queen)
    }

    pub const fn can_slide(self, dir: Shift) -> bool {
        match dir {
            Shift::North | Shift::East | Shift::South | Shift::West => self.is_horizontal_slider(),
            _ => self.is_diagonal_slider(),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) enum Side {
    #[default]
    White,
    Black,
}

impl<T> Index<Side> for [T] {
    type Output = T;

    fn index(&self, index: Side) -> &Self::Output {
        &self[index as usize]
    }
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

impl From<Side> for char {
    fn from(value: Side) -> Self {
        match value {
            Side::White => 'w',
            Side::Black => 'b',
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
