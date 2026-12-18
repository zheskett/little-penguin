use color_eyre::eyre::bail;

use crate::{
    moves::Move,
    pieces::{PIECES, PieceType, SIDES, Side},
};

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

const MOVE_STACK_SIZE: usize = 256;

#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    pub pieces: [BitBoard; 6],
    pub occupied: [BitBoard; 2],

    pub turn: Side,
    pub castle_rights: BitBoard,
    pub ep: Option<Square>,

    pub hmc: i32,
    pub fmn: i32,

    pub moves: Vec<Move>,
}

impl Default for Board {
    fn default() -> Self {
        Self {
            pieces: Default::default(),
            occupied: Default::default(),
            turn: Default::default(),
            castle_rights: Default::default(),
            ep: Default::default(),
            hmc: Default::default(),
            fmn: 1,
            moves: Vec::with_capacity(MOVE_STACK_SIZE),
        }
    }
}

impl Board {
    pub fn new() -> Self {
        let mut board = Self::default();
        board.reset();
        board
    }

    pub fn from_fen(fen_str: &str) -> color_eyre::Result<Self> {
        let mut b = Self::default();
        b.fen(fen_str)?;
        Ok(b)
    }

    pub fn clear(&mut self) {
        let mut moves = std::mem::take(&mut self.moves);
        moves.clear();
        *self = Self {
            moves,
            ..Default::default()
        };
    }

    pub fn reset(&mut self) {
        self.clear();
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

        self.castle_rights = self.pieces[PieceType::Rook as usize];
    }

    pub fn fen(&mut self, fen_str: &str) -> color_eyre::Result<()> {
        self.clear();
        let parts: Vec<&str> = fen_str.split_ascii_whitespace().collect();
        if parts.len() != 6 {
            bail!("Invalid Number of Fen Fields: {}", parts.len());
        }
        let board_chars = parts[0].replace('/', "");

        let mut i = 0u8;
        for c in board_chars.chars() {
            if c.is_ascii_digit() {
                i += c.to_digit(10).unwrap() as u8;
                continue;
            }

            let piece_board = &mut self.pieces[PieceType::try_from(c)? as usize];
            let occ_board =
                if c.is_uppercase() { &mut self.occupied[0] } else { &mut self.occupied[1] };
            let sq_bb = Square::from_idx((i & 7, 7 - (i >> 3))).to_bb();
            *piece_board |= sq_bb;
            *occ_board |= sq_bb;

            i += 1;
        }

        // Turn (w or b)
        self.turn = parts[1].starts_with('b').into();

        // Castle rights
        for c in parts[2].chars() {
            if !"KQkq".contains(c) {
                break;
            }
            let file = if c.eq_ignore_ascii_case(&'q') { 'a' } else { 'h' };
            let rank = if c.is_uppercase() { '1' } else { '8' };
            self.castle_rights |= Square::parse(file, rank).to_bb();
        }

        // En passant
        let ep_str: Vec<char> = parts[3].chars().collect();
        if ep_str.len() == 2 {
            self.ep = Some(Square::try_parse(ep_str[0], ep_str[1])?);
        }

        // Half Move clock
        self.hmc = parts[4].parse()?;
        // Full Move Number
        self.fmn = parts[5].parse()?;

        Ok(())
    }

    pub fn piece_on(&self, sq: Square) -> Option<PieceType> {
        let sq_bb = sq.to_bb();
        for (i, b) in self.pieces.iter().enumerate() {
            if b & sq_bb != 0 {
                return Some(PIECES[i]);
            }
        }

        None
    }
    pub fn side_on(&self, sq: Square) -> Option<Side> {
        let sq_bb = sq.to_bb();
        for (i, b) in self.occupied.iter().enumerate() {
            if b & sq_bb != 0 {
                return Some(SIDES[i]);
            }
        }

        None
    }
    #[inline]
    pub fn is_occupied_by(&self, sq: Square, side: Side) -> bool {
        sq.to_bb() & self.occupied[side as usize] != 0
    }
}

// Push and Pop moves
impl Board {
    fn push(&mut self, m: Move) {
        // TODO:
        // x Find the PieceType and Side for the first Square
        // - Find correct flags
        //   x Promotion: free
        //   x Capture: if occupied[other_side] has 1
        //   - EP: PieceType::Pawn AND second == ep_square
        //   - DPP: PieceType::Pawn AND first->second dist == 2
        //   - Castle: PieceType::King AND first->second dist > 1
        //      - Check king/queen-side via file C (queen) else king
        // - Update piece board and occupied board
        //   - Set ep square to none
        //   - May be more than one if capture or promotion
        //      - EP: remove from ep square on occupied for other side
        //          - add PieceType::Pawn to this side's taken vec
        //      - DPP: set ep square
        //      - Capture: detect piece type on capture square and update removed
        //          - add taken piece to this side's taken vec
        //      - Promotion: update different piece board
        //      - Castle: Do the castle

        let (first, second, mut flags) = m.unpack();
        let Some(first_p) = self.piece_on(first) else {
            return;
        };
        let Some(first_s) = self.side_on(first) else {
            return;
        };
        let other_s = first_s.other();

        // Promotion provided by move

        // Capture
        if self.is_occupied_by(second, other_s) {
            Move::apply_capture(&mut flags);
        }

        // En Passant
        if first_p == PieceType::Pawn && Some(second) == self.ep {
            flags = Move::get_ep();
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Square(pub u8);

impl Square {
    pub const fn to_alg(self) -> (char, char) {
        let idx = self.idx();
        ((idx.0 + b'a') as char, (idx.1 + b'1') as char)
    }

    pub fn try_parse(file: char, rank: char) -> color_eyre::Result<Self> {
        if !('a'..='h').contains(&file) || !('1'..='8').contains(&rank) {
            bail!("Invalid Square: {file}{rank}");
        }
        Ok(Self::parse(file, rank))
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

    #[inline]
    pub const fn to_bb(self) -> BitBoard {
        1_u64 << self.0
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

    #[test]
    fn fen() {
        let mut board1 = Board::default();
        board1.reset();
        let board2 =
            Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")
                .unwrap();
        assert2::assert!(board1 == board2);
    }
}
