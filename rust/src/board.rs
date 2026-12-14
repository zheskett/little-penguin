use crate::pieces::{PieceType, Side};

pub type BitBoard = u64;

pub const BB_RANKS: [BitBoard; 8] = [
    0xFF,
    0xFF << (1 << 3),
    0xFF << (2 << 3),
    0xFF << (3 << 3),
    0xFF << (4 << 3),
    0xFF << (5 << 3),
    0xFF << (6 << 3),
    0xFF << (7 << 3),
];

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Board {
    pub pieces: [BitBoard; 6],
    pub occupied: [BitBoard; 2],

    pub ep: Option<Square>,

    pub turn: Side,
}

impl Board {
    pub fn new() -> Self {
        let mut board = Board::default();
        board.reset_positions();
        board
    }

    pub fn reset_positions(&mut self) {
        self.pieces[PieceType::Pawn as usize] = BB_RANKS[1] | BB_RANKS[6];
        self.pieces[PieceType::Knight as usize] = Square::parse('b', '1').to_bb()
            | Square::parse('g', '1').to_bb()
            | Square::parse('b', '8').to_bb()
            | Square::parse('g', '8').to_bb();
        self.pieces[PieceType::Bishop as usize] = Square::parse('c', '1').to_bb()
            | Square::parse('f', '1').to_bb()
            | Square::parse('c', '8').to_bb()
            | Square::parse('f', '8').to_bb();
        self.pieces[PieceType::Rook as usize] = Square::parse('a', '1').to_bb()
            | Square::parse('h', '1').to_bb()
            | Square::parse('a', '8').to_bb()
            | Square::parse('h', '8').to_bb();
        self.pieces[PieceType::Queen as usize] =
            Square::parse('d', '1').to_bb() | Square::parse('d', '8').to_bb();
        self.pieces[PieceType::King as usize] =
            Square::parse('e', '1').to_bb() | Square::parse('e', '8').to_bb();

        self.occupied[0] = BB_RANKS[0] | BB_RANKS[1];
        self.occupied[1] = BB_RANKS[6] | BB_RANKS[7];
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Square(pub u8);

impl Square {
    pub const fn to_bb(self) -> BitBoard {
        1_u64 << self.0
    }

    pub const fn parse(file: char, rank: char) -> Self {
        let f = file as u8 - b'a';
        let r = rank as u8 - b'1';
        Self::from_idx((f, r))
    }

    pub const fn idx(self) -> (u8, u8) {
        let file = self.0 & 7;
        let rank = self.0 >> 3;
        (file, rank)
    }

    pub const fn from_idx(idx: (u8, u8)) -> Self {
        Self(idx.1 << 3 | idx.0)
    }

    pub fn from_bb(mut bb: BitBoard) -> impl Iterator<Item = Self> {
        std::iter::from_fn(move || {
            if bb == 0 {
                return None;
            }

            let square = Self(bb.trailing_zeros() as u8);
            bb &= bb - 1;
            Some(square)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_file() {
        assert2::assert!(Square::parse('a', '2') == Square(8_u8));
        assert2::assert!(Square::parse('b', '2') == Square(9_u8));
        assert2::assert!(Square::parse('e', '7') == Square(52_u8));
    }
}
