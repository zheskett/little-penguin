use color_eyre::eyre::bail;

use crate::{
    consts::*,
    moves::Move,
    pieces::{PieceType, Side},
};

const UNDO_STACK_SIZE: usize = 32;

pub type BitBoard = u64;

#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    pub state: BoardState,
    pub undo_stack: Vec<BoardState>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoardState {
    pub pieces: [BitBoard; 6],
    pub occupied: [BitBoard; 2],
    pub turn: Side,
    pub castle_rights: BitBoard,
    pub ep: Option<Square>,
    pub hmc: i32,
    pub fmn: i32,
    pub last_move: Move,
}

impl Default for BoardState {
    fn default() -> Self {
        Self {
            pieces: Default::default(),
            occupied: Default::default(),
            turn: Default::default(),
            castle_rights: Default::default(),
            ep: Default::default(),
            hmc: Default::default(),
            fmn: 1,
            last_move: Move::NULL,
        }
    }
}

impl Default for Board {
    fn default() -> Self {
        Self {
            state: Default::default(),
            undo_stack: Vec::with_capacity(UNDO_STACK_SIZE),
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
        b.set_fen(fen_str)?;
        Ok(b)
    }

    pub fn clear(&mut self) {
        let mut undo_stack = std::mem::take(&mut self.undo_stack);
        undo_stack.clear();
        *self = Self {
            undo_stack,
            ..Default::default()
        };
    }

    pub fn reset(&mut self) {
        self.clear();
        self.state.pieces[PieceType::Pawn as usize] = BB_RANKS[1] | BB_RANKS[6];
        self.state.pieces[PieceType::Knight as usize] = B1_BB | G1_BB | B8_BB | G8_BB;
        self.state.pieces[PieceType::Bishop as usize] = C1_BB | F1_BB | C8_BB | F8_BB;
        self.state.pieces[PieceType::Rook as usize] = A1_BB | H1_BB | A8_BB | H8_BB;
        self.state.pieces[PieceType::Queen as usize] = D1_BB | D8_BB;
        self.state.pieces[PieceType::King as usize] = E1_BB | E8_BB;

        self.state.occupied[0] = BB_RANKS[0] | BB_RANKS[1];
        self.state.occupied[1] = BB_RANKS[6] | BB_RANKS[7];

        self.state.castle_rights = self.state.pieces[PieceType::Rook as usize];
    }

    pub fn set_fen(&mut self, fen_str: &str) -> color_eyre::Result<()> {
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

            let piece_board = &mut self.state.pieces[PieceType::try_from(c)? as usize];
            let occ_board = if c.is_uppercase() {
                &mut self.state.occupied[0]
            } else {
                &mut self.state.occupied[1]
            };
            let sq_bb = Square::from_idx((i & 7, 7 - (i >> 3))).to_bb();
            *piece_board |= sq_bb;
            *occ_board |= sq_bb;

            i += 1;
        }

        // Turn (w or b)
        self.state.turn = parts[1].starts_with('b').into();

        // Castle rights
        for c in parts[2].chars() {
            if !"KQkq".contains(c) {
                break;
            }
            let file = if c.eq_ignore_ascii_case(&'q') { 'a' } else { 'h' };
            let rank = if c.is_uppercase() { '1' } else { '8' };
            self.state.castle_rights |= Square::parse(file, rank).to_bb();
        }

        // En passant
        let ep_str: Vec<char> = parts[3].chars().collect();
        if ep_str.len() == 2 {
            self.state.ep = Some(Square::try_parse(ep_str[0], ep_str[1])?);
        }

        // Half Move clock
        self.state.hmc = parts[4].parse()?;
        // Full Move Number
        self.state.fmn = parts[5].parse()?;

        Ok(())
    }

    #[allow(dead_code)]
    pub fn get_fen(&self) -> String {
        let mut res = String::new();

        // Board
        let mut empty = 0_u8;
        for rank in (0..8u8).rev() {
            for file in 0..8u8 {
                let sq = Square::from_idx((file, rank));
                if let Some(piece) = self.piece_on(sq)
                    && let Some(side) = self.side_on(sq)
                {
                    if empty != 0 {
                        res.push((empty + b'0') as char);
                        empty = 0;
                    }
                    let mut c = char::from(piece);
                    c = if !bool::from(side) { c.to_ascii_uppercase() } else { c };
                    res.push(c)
                } else {
                    empty += 1;
                }
            }
            if empty != 0 {
                res.push((empty + b'0') as char);
                empty = 0;
            }
            if rank != 0 {
                res.push('/');
            }
        }
        res.push(' ');

        // Turn
        res.push(char::from(self.state.turn));
        res.push(' ');

        // Castle
        if self.state.castle_rights != 0 {
            if self.state.castle_rights & H1_BB != 0 {
                res.push('K');
            }
            if self.state.castle_rights & A1_BB != 0 {
                res.push('Q');
            }
            if self.state.castle_rights & H8_BB != 0 {
                res.push('k');
            }
            if self.state.castle_rights & A8_BB != 0 {
                res.push('q');
            }
        } else {
            res.push('-');
        }
        res.push(' ');

        // En Passant
        if let Some(ep_sq) = self.state.ep {
            let parsed = ep_sq.to_alg();
            res.push(parsed.0);
            res.push(parsed.1);
        } else {
            res.push('-');
        }
        res.push(' ');

        res.push_str(&self.state.hmc.to_string());
        res.push(' ');
        res.push_str(&self.state.fmn.to_string());

        res
    }

    pub fn piece_on(&self, sq: Square) -> Option<PieceType> {
        let sq_bb = sq.to_bb();
        for (i, b) in self.state.pieces.iter().enumerate() {
            if b & sq_bb != 0 {
                return Some(PIECES[i]);
            }
        }

        None
    }
    pub fn side_on(&self, sq: Square) -> Option<Side> {
        let sq_bb = sq.to_bb();
        for (i, b) in self.state.occupied.iter().enumerate() {
            if b & sq_bb != 0 {
                return Some(SIDES[i]);
            }
        }

        None
    }

    #[inline]
    pub const fn is_occupied_by(&self, sq: Square, side: Side) -> bool {
        sq.to_bb() & self.state.occupied[side as usize] != 0
    }

    #[inline]
    pub const fn move_piece(&mut self, piece: PieceType, side: Side, from: Square, to: Square) {
        let xor_bb = from.to_bb() | to.to_bb();
        self.state.pieces[piece as usize] ^= xor_bb;
        self.state.occupied[side as usize] ^= xor_bb;
    }

    #[inline]
    pub const fn move_piece_promo(
        &mut self,
        piece1: PieceType,
        piece2: PieceType,
        side: Side,
        from: Square,
        to: Square,
    ) {
        let from_bb = from.to_bb();
        let to_bb = to.to_bb();
        self.state.pieces[piece1 as usize] &= !from_bb;
        self.state.pieces[piece2 as usize] |= to_bb;
        self.state.occupied[side as usize] ^= from_bb | to_bb;
    }

    #[inline]
    pub const fn remove_piece(&mut self, piece: PieceType, side: Side, from: Square) {
        let not_from_bb = !from.to_bb();
        self.state.pieces[piece as usize] &= not_from_bb;
        self.state.occupied[side as usize] &= not_from_bb;
    }
}

// Push and Pop moves
impl Board {
    pub fn push_encoded(&mut self, uci_str: &str) -> color_eyre::Result<()> {
        let m = Move::decode(uci_str)?;
        self.push(m);
        Ok(())
    }

    pub fn push(&mut self, m: Move) {
        let (first, second, mut flags) = m.unpack();
        let Some(piece) = self.piece_on(first) else {
            return;
        };
        let Some(side) = self.side_on(first) else {
            return;
        };
        let other_side = side.other();
        let prev_ep = self.state.ep;

        self.undo_stack.push(self.state);

        self.state.ep = None;
        self.state.fmn += side as i32;
        self.state.hmc += 1;

        // Castle
        if piece == PieceType::King {
            let rank = first.idx().1;
            self.state.castle_rights &= !BB_RANKS[rank as usize];
            if first.dist(second) == 2 {
                let to_file = second.idx().0;
                let (nflags, rook_from_file, rook_to_file) = if to_file == 2 {
                    (Move::get_queen_castle(), 0_u8, 3_u8)
                } else {
                    (Move::get_king_castle(), 7_u8, 5_u8)
                };
                flags = nflags;
                self.move_piece(
                    PieceType::Rook,
                    side,
                    Square::from_idx((rook_from_file, rank)),
                    Square::from_idx((rook_to_file, rank)),
                );
            }
        }

        // Promotion
        let update_piece = m.get_promo_piece().unwrap_or(piece);

        // Capture
        if self.is_occupied_by(second, other_side) {
            self.state.hmc = 0;
            Move::apply_capture(&mut flags);
            if let Some(other_piece) = self.piece_on(second) {
                self.remove_piece(other_piece, other_side, second);
            }
        }

        if piece == PieceType::Pawn {
            self.state.hmc = 0;
            // En Passant
            if Some(second) == prev_ep {
                flags = Move::get_ep();
                let take_sq = second.shifted(
                    if side == Side::White { Shift::South } else { Shift::North },
                    1,
                );
                self.remove_piece(PieceType::Pawn, other_side, take_sq);
            }
            // Double Pawn Push
            else if first.dist(second) == 2 {
                flags = Move::get_dp_push();
                self.state.ep = Some(second.shifted(
                    if side == Side::White { Shift::South } else { Shift::North },
                    1,
                ));
            }
        }

        self.move_piece_promo(piece, update_piece, side, first, second);
        self.state.turn = other_side;
        self.state.castle_rights &= !(first.to_bb() | second.to_bb());
        self.state.last_move = Move::new(first, second, flags);
    }

    pub fn pop(&mut self) -> Move {
        let Some(last_state) = self.undo_stack.pop() else {
            return Move::NULL;
        };
        self.state = last_state;
        last_state.last_move
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Square(pub u8);

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Shift {
    #[default]
    North,
    East,
    South,
    West,
}

impl Square {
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

    #[inline]
    pub const fn idx(self) -> (u8, u8) {
        let file = self.0 & 7;
        let rank = self.0 >> 3;
        (file, rank)
    }

    #[inline]
    pub const fn from_idx(idx: (u8, u8)) -> Self {
        Self(idx.1 << 3 | idx.0)
    }

    pub fn dist(self, sq: Self) -> u8 {
        let (file1, rank1) = self.idx();
        let (file2, rank2) = sq.idx();
        std::cmp::max(file1.abs_diff(file2), rank1.abs_diff(rank2))
    }

    pub const fn shifted(self, dir: Shift, units: u8) -> Self {
        match dir {
            Shift::North => Self(self.0 + 8 * units),
            Shift::East => Self(self.0 + units),
            Shift::South => Self(self.0 - 8 * units),
            Shift::West => Self(self.0 - units),
        }
    }

    pub const fn try_shifted(self, dir: Shift, units: u8) -> Option<Self> {
        let (file, rank) = self.idx();

        let (new_file, new_rank) = match dir {
            Shift::North => (file as i16, (rank + units) as i16),
            Shift::East => ((file + units) as i16, rank as i16),
            Shift::South => (file as i16, (rank as i16) - (units as i16)),
            Shift::West => ((file as i16) - (units as i16), rank as i16),
        };

        if (new_file < 0 || new_file >= 8) || (new_rank < 0 || new_rank >= 8) {
            return None;
        }

        Some(Square::from_idx((new_file as u8, new_rank as u8)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_file() {
        assert2::assert!(Square::parse('a', '2') == Square(8_u8));
        assert2::assert!(Square::parse('b', '2') == Square(9_u8));
        assert2::assert!(Square::parse('e', '7') == E7);
        assert2::assert!(Square::parse('e', '7') == Square(52_u8));
    }

    #[test]
    fn set_fen() {
        let mut board1 = Board::default();
        board1.reset();
        let board2 =
            Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        assert2::assert!(board1 == board2);
    }

    #[test]
    fn get_fen() {
        let board1 = Board::new();
        assert2::assert!(
            board1.get_fen() == "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn move1() {
        let mut board = Board::new();
        let moves = "e2e4 e7e5 c2c4 b8c6 f1d3 c6b4 e1e2 f8c5 f2f3 d8g5 g2g4 h7h5 h2h4 g5f4 a2a3 \
            f4g3 g1h3 h5g4 h3g5 g3f2"
            .split(' ');
        for m in moves {
            _ = board.push_encoded(m);
        }
        assert2::assert!(
            board.get_fen()
                == "r1b1k1nr/pppp1pp1/8/2b1p1N1/1nP1P1pP/P2B1P2/1P1PKq2/RNBQ3R w kq - 2 11"
        );
    }

    #[test]
    fn move2() {
        let mut board = Board::new();
        let moves_str = "e2e4 d7d5 d2d3 c7c5 b2b4 g7g5 b1a3 g5g4 f2f4 g4f3 g2g4 f3f2 e1d2 f2g1q h1g1 \
            d8a5 d2e1 c8f5 e4f5 b8c6 d1f3 e8c8 c1h6 g8h6 f5f6 d5d4 f3c6 c8b8 c6c8 d8c8 b4a5 b7b5 \
            a5b6 b8a8 b6b7 a8b8 b7c8b b8a8 a1d1 e7e6 d1d2 e6e5 d2e2 e5e4 e2e4 h6f5 e4e8 h7h6 c8e6 \
            a8b7 e6d5 b7b6 e8a8 b6c7 a8c8 c7d7 c8d8 d7c7 d5a8 c7b6 d8d6 b6a5 a3c4 a5b5 d6b6 b5a4 \
            c4b2 a4a5 b6b8 a7a6 b8b5 a6b5 b2c4 b5c4 d3c4 a5a4 a2a3 a4a3 c2c3 f5e7 g1g2 a3a4 a8d5 \
            h6h5 g2a2 a4b3 a2a4 b3b2 a4b4 b2c1 b4a4 d4d3 f1d3 c1b2 a4b4 b2a1 e1d1 a1a2 b4a4 a2b2 \
            a4b4 b2a1 d3c2 a1a2 b4a4 a2b2 a4b4 b2a1 b4b5 h5h4 b5c5 h4h3 c5a5 a1b2 c4c5 e7g8 c5c6 \
            g8e7 c6c7 e7g8 c7c8q g8h6 c8b7 b2c3 a5c5 c3d4 b7d7 d4e3 d7e6 e3f2 c5c3 f2g1 c3h3 g1f1 \
            e6e1";

        let moves: Vec<&str> = moves_str.split(' ').collect();
        for m in &moves {
            _ = board.push_encoded(m);
        }
        assert2::assert!(board.get_fen() == "5b1r/5p2/5P1n/3B4/6P1/7R/2B4P/3KQk2 b - - 2 68");

        for _ in 0..moves.len() {
            board.pop();
        }
        assert2::assert!(
            board.get_fen() == "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }
}
