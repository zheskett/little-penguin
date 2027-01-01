use color_eyre::eyre::bail;

use crate::{
    board::{Board, Square},
    consts::*,
    pieces::PieceType,
};

const FROM_MASK: u16 = 0x003F;
const TO_MASK: u16 = 0x0FC0;
const PROMO_MASK: u8 = 0b1000;
const CAPTURE_MASK: u8 = 0b0100;
const SPECIAL1_MASK: u8 = 0b0010;
const SPECIAL0_MASK: u8 = 0b0001;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Move(u16);

/// promotion, capture, special 1, special 0
pub type MoveFlags = u8;

impl Move {
    pub const NULL: Self = Self(0);

    #[inline]
    pub const fn new(first: Square, second: Square, flags: MoveFlags) -> Self {
        Move((first.0 as u16) | (second.0 as u16) << 6 | (flags as u16) << 12)
    }

    pub const fn unpack(self) -> (Square, Square, MoveFlags) {
        (self.first(), self.second(), self.flags())
    }

    pub fn decode(uci_str: &str) -> color_eyre::Result<Self> {
        if uci_str == "0000" {
            return Ok(Move::NULL);
        }
        if !(4..=5).contains(&uci_str.len()) {
            bail!("Invalid Move: {uci_str}");
        }
        let chars: Vec<char> = uci_str.chars().collect();
        let first = Square::try_parse(chars[0], chars[1])?;
        let second = Square::try_parse(chars[2], chars[3])?;
        let flags =
            if chars.len() == 5 { Self::get_promo_to(PieceType::try_from(chars[4])?) } else { 0 };

        Ok(Move::new(first, second, flags))
    }

    pub fn encode(self) -> String {
        if self == Move::NULL {
            return String::from("0000");
        }
        let mut ret = String::new();
        let first_tup = self.first().to_alg();
        let second_tup = self.second().to_alg();
        let promo = self.get_promo_piece().map(char::from);

        ret.extend([first_tup.0, first_tup.1, second_tup.0, second_tup.1]);
        if let Some(c) = promo {
            ret.push(c);
        }
        ret
    }

    #[inline]
    pub const fn mirrored(self) -> Self {
        let (first, second, flags) = self.unpack();
        Self::new(first.flipped_y(), second.flipped_y(), flags)
    }

    #[inline]
    pub const fn first(self) -> Square {
        Square((self.0 & FROM_MASK) as u8)
    }
    #[inline]
    pub const fn second(self) -> Square {
        Square(((self.0 & TO_MASK) >> 6) as u8)
    }
    #[inline]
    pub const fn flags(self) -> MoveFlags {
        (self.0 >> 12) as u8
    }

    #[inline]
    pub const fn is_promo(self) -> bool {
        self.flags() & PROMO_MASK != 0
    }
    #[allow(dead_code)]
    #[inline]
    pub const fn is_promo_to(self, piece: PieceType) -> bool {
        match piece {
            PieceType::Pawn | PieceType::King => false,
            _ => (self.flags() & !CAPTURE_MASK) ^ (PROMO_MASK | (piece as u8 - 1)) == 0,
        }
    }
    #[inline]
    pub fn get_promo_piece(self) -> Option<PieceType> {
        if !self.is_promo() {
            return None;
        }

        // +1 for pawn
        Some(PIECES[(self.flags() & (SPECIAL1_MASK | SPECIAL0_MASK)) as usize + 1])
    }

    #[inline]
    pub const fn is_capture(self) -> bool {
        self.flags() & CAPTURE_MASK != 0
    }
    #[inline]
    pub const fn is_king_castle(self) -> bool {
        self.flags() ^ SPECIAL1_MASK == 0
    }
    #[inline]
    pub const fn is_queen_castle(self) -> bool {
        self.flags() ^ (SPECIAL1_MASK | SPECIAL0_MASK) == 0
    }
    #[inline]
    pub const fn is_dp_push(self) -> bool {
        self.flags() ^ SPECIAL0_MASK == 0
    }
    #[inline]
    pub const fn is_ep(self) -> bool {
        self.flags() ^ (CAPTURE_MASK | SPECIAL0_MASK) == 0
    }

    #[inline]
    pub const fn get_promo_to(piece: PieceType) -> MoveFlags {
        match piece {
            PieceType::Pawn | PieceType::King => 0,
            _ => PROMO_MASK | (piece as u8 - 1),
        }
    }
    #[inline]
    pub const fn get_cap_promo_to(piece: PieceType) -> MoveFlags {
        Self::get_promo_to(piece) | CAPTURE_MASK
    }
    #[inline]
    pub const fn apply_capture(flags: &mut MoveFlags) {
        *flags |= CAPTURE_MASK;
    }
    #[inline]
    pub const fn get_capture() -> MoveFlags {
        CAPTURE_MASK
    }
    #[inline]
    pub const fn get_king_castle() -> MoveFlags {
        SPECIAL1_MASK
    }
    #[inline]
    pub const fn get_queen_castle() -> MoveFlags {
        SPECIAL1_MASK | SPECIAL0_MASK
    }
    #[inline]
    pub const fn get_dp_push() -> MoveFlags {
        SPECIAL0_MASK
    }
    #[inline]
    pub const fn get_ep() -> MoveFlags {
        CAPTURE_MASK | SPECIAL0_MASK
    }
}

// Push and Pop moves
impl Board {
    pub fn push_encoded(&mut self, uci_str: &str) -> color_eyre::Result<()> {
        let m = Move::decode(uci_str)?;
        if m == Move::NULL {
            return Ok(());
        }
        let moves = self.moves();
        let selected: Vec<Move> = moves
            .iter()
            .cloned()
            .filter(|x| {
                let (from, to, _) = x.unpack();
                from == m.first() && to == m.second() && x.get_promo_piece() == m.get_promo_piece()
            })
            .collect();
        if selected.is_empty() {
            bail!("Invalid move: {uci_str}");
        }
        if selected.len() > 1 {
            bail!("Too many moves left!");
        }
        self.push(*selected.first().unwrap());
        Ok(())
    }

    pub fn push(&mut self, m: Move) {
        if m == Move::NULL {
            return;
        }

        self.empty_moves();
        let (first, second, _) = m.unpack();
        let Some(piece) = self.piece_on(first) else {
            return;
        };
        let side = self.state.turn;
        let other_side = side.other();

        self.undo_stack.push(self.state);

        self.state.ep = None;
        self.state.fmn += side as u16;
        self.state.hmc += 1;

        // Castle
        if piece == PieceType::King {
            let rank = first.idx().1;
            self.state.castle_rights &= !BB_RANKS[rank as usize];
            if m.is_queen_castle() || m.is_king_castle() {
                let (rook_from_file, rook_to_file) =
                    if m.is_queen_castle() { (0_u8, 3_u8) } else { (7_u8, 5_u8) };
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
        if m.is_capture() {
            self.state.hmc = 0;
            if let Some(other_piece) = self.piece_on(second) {
                self.remove_piece(other_piece, other_side, second);
            }
        }

        if piece == PieceType::Pawn {
            self.state.hmc = 0;
            // En Passant
            if m.is_ep() {
                let take_sq = second.shifted(PAWN_DIRS[other_side], 1);
                self.remove_piece(PieceType::Pawn, other_side, take_sq);
            }
            // Double Pawn Push
            else if m.is_dp_push() {
                self.state.ep = Some(second.shifted(PAWN_DIRS[other_side], 1));
            }
        }

        self.move_piece_promo(piece, update_piece, side, first, second);
        self.state.turn = other_side;
        self.state.castle_rights &= !(first.to_bb() | second.to_bb());
        self.state.last_move = m;
        self.state.game_flag = None;
        self.state.repetition = self.calc_repetition();
        self.state.ep = self.state.ep.map_or_default(|x| self.calc_ep(x));
    }

    pub fn pop(&mut self) -> Move {
        let Some(last_state) = self.undo_stack.pop() else {
            return Move::NULL;
        };
        self.state = last_state;
        self.empty_moves();
        last_state.last_move
    }

    pub fn calc_ep(&mut self, maybe_ep: Square) -> Option<Square> {
        for sq in Square::from_bb(
            self.state.pieces[PieceType::Pawn] & self.state.occupied[self.state.turn],
        ) {
            if PAWN_ATTACKS[self.state.turn][sq] & maybe_ep.to_bb() != 0 {
                // Update will return true on EP
                return if self.update() { Some(maybe_ep) } else { None };
            }
        }

        None
    }

    #[inline]
    fn calc_repetition(&self) -> u8 {
        self.undo_stack
            .iter()
            .rev()
            .take(self.state.hmc as usize)
            .skip(3)
            .step_by(2)
            .filter(|x| x.cmp_pos(&self.state))
            .count() as u8
    }
}

#[cfg(test)]
mod test {
    use super::*;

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
