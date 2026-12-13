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
    0xF4 << (7 << 3),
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

        self.occupied[0] = BB_RANKS[0] | BB_RANKS[1];
        self.occupied[1] = BB_RANKS[6] | BB_RANKS[7];
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Square(u8);

impl Square {
    pub const fn to_bb(self) -> BitBoard {
        1_u64 << self.0
    }

    pub const fn parse(file: char, rank: char) -> Self {
        let f = file as u8 - b'a';
        let r = rank as u8 - b'1';
        Self(r << 3 | f)
    }

    pub const fn idx(self) -> (u8, u8) {
        let file = self.0 >> 3;
        let rank = self.0 % 8;
        (file, rank)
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
