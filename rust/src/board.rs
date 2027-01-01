use std::{fmt::Display, ops::Index};

use color_eyre::eyre::bail;

use crate::{
    board::Shift::{East, North, NorthEast, NorthWest, South, SouthEast, SouthWest, West},
    consts::*,
    movegen::MoveGen,
    moves::Move,
    pieces::{PieceType, Side},
};

const UNDO_STACK_SIZE: usize = 32;

pub type BitBoard = u64;

#[allow(dead_code)]
pub fn fmt_bb(bb: BitBoard) -> String {
    let mut ret = String::new();
    for i in 0..8 {
        for j in (0..8).rev() {
            ret.push_str(&(((Square::from_idx((i, j)).to_bb() & bb) != 0) as u8).to_string());
            if j != 0 {
                ret.push(' ');
            }
        }
        if i != 7 {
            ret.push('\n');
        }
    }

    ret
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Board {
    pub state: BoardState,
    pub undo_stack: Vec<BoardState>,
    pub timers_ms: [u32; 2],
    pub incs_ms: [u32; 2],
    moves: Option<Vec<Move>>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) enum GameFlag {
    #[default]
    Normal,
    Check,
    Checkmate,
    Stalemate,
    ThreefoldRepetition,
    InsufficientMaterial,
    FiftyMoves,
}

impl Display for GameFlag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameFlag::Normal => write!(f, "Normal"),
            GameFlag::Check => write!(f, "Check"),
            GameFlag::Checkmate => write!(f, "Checkmate"),
            GameFlag::Stalemate => write!(f, "Stalemate"),
            GameFlag::ThreefoldRepetition => write!(f, "Threefold Repetition"),
            GameFlag::InsufficientMaterial => write!(f, "Insufficient Material"),
            GameFlag::FiftyMoves => write!(f, "Fifty Moves"),
        }
    }
}

impl GameFlag {
    pub fn is_draw(self) -> bool {
        matches!(
            self,
            GameFlag::Stalemate
                | GameFlag::InsufficientMaterial
                | GameFlag::ThreefoldRepetition
                | GameFlag::FiftyMoves
        )
    }

    pub fn is_loss(self) -> bool {
        matches!(self, GameFlag::Checkmate)
    }

    pub fn is_over(self) -> bool {
        self.is_draw() || self.is_loss()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
// Speeds up significantly when not split between pages
#[repr(align(32))]
pub(crate) struct BoardState {
    pub pieces: [BitBoard; 6],
    pub occupied: [BitBoard; 2],
    pub turn: Side,
    pub castle_rights: BitBoard,
    pub ep: Option<Square>,
    pub hmc: u16,
    pub fmn: u16,
    pub last_move: Move,
    pub game_flag: Option<GameFlag>,
    pub repetition: u8,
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
            game_flag: Default::default(),
            repetition: Default::default(),
        }
    }
}

impl BoardState {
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
    pub fn cmp_pos(&self, other: &Self) -> bool {
        self.turn == other.turn
            && self.pieces == other.pieces
            && self.occupied == other.occupied
            && self.ep == other.ep
            && self.castle_rights == other.castle_rights
    }
}

impl Default for Board {
    fn default() -> Self {
        Self {
            state: Default::default(),
            undo_stack: Vec::with_capacity(UNDO_STACK_SIZE),
            timers_ms: [300_000, 300_000],
            incs_ms: [500, 500],
            moves: Default::default(),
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
            let side = if c.is_uppercase() { Side::White } else { Side::Black };
            // Also only work with correct rooks
            self.state.castle_rights |=
                Square::parse(file, rank).to_bb() & self.state.occupied[side];
        }

        // En passant
        let ep_str: Vec<char> = parts[3].chars().collect();
        if ep_str.len() == 2 {
            self.state.ep = Some(Square::try_parse(ep_str[0], ep_str[1])?);
            self.state.ep = self.state.ep.map_or_default(|x| self.calc_ep(x));
        }

        // Half Move clock
        self.state.hmc = parts[4].parse()?;
        // Full Move Number
        self.state.fmn = parts[5].parse()?;

        Ok(())
    }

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

    pub fn get_full_uci(&self) -> String {
        let mut ret = String::from("position fen ");
        if self.undo_stack.is_empty() {
            ret.push_str(&self.get_fen());
            return ret;
        }
        let og_board = Board {
            state: *self.undo_stack.first().unwrap(),
            ..Default::default()
        };
        ret.push_str(&og_board.get_fen());

        ret.push_str(" moves");

        for st in self.undo_stack.iter().skip(1) {
            ret.push_str(&format!(" {}", st.last_move.encode()));
        }

        ret.push_str(&format!(" {}", self.state.last_move.encode()));

        ret
    }

    pub fn piece_on(&self, sq: Square) -> Option<PieceType> {
        self.state.piece_on(sq)
    }
    pub fn side_on(&self, sq: Square) -> Option<Side> {
        self.state.side_on(sq)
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

    /// Returns true if updated and moves contains an EP move
    pub fn update(&mut self) -> bool {
        if self.moves.is_some() {
            return false;
        }

        if self.state.repetition >= 2 {
            self.moves = Some(Vec::new());
            self.state.game_flag = Some(GameFlag::ThreefoldRepetition);
            return false;
        }

        if self.is_insufficient_material() {
            self.moves = Some(Vec::new());
            self.state.game_flag = Some(GameFlag::InsufficientMaterial);
            return false;
        }

        let mg = MoveGen::gen_moves(&self.state);
        self.moves = Some(mg.moves);
        self.state.game_flag = Some(mg.flag);
        if !self.moves.as_deref().unwrap().is_empty() && self.state.hmc >= 100 {
            self.state.game_flag = Some(GameFlag::FiftyMoves);
        }

        mg.has_ep
    }

    pub fn moves(&mut self) -> &[Move] {
        self.update();
        self.moves.as_deref().unwrap()
    }

    pub fn take_moves(&mut self) -> Vec<Move> {
        self.update();
        self.moves.take().unwrap()
    }

    pub fn empty_moves(&mut self) {
        self.moves = None
    }

    pub fn is_draw(&mut self) -> bool {
        self.update();
        self.state.game_flag.unwrap().is_draw()
    }

    pub fn is_loss(&mut self) -> bool {
        self.update();
        self.state.game_flag.unwrap().is_loss()
    }

    pub fn is_over(&mut self) -> bool {
        self.update();
        self.state.game_flag.unwrap().is_over()
    }

    /// Assumes the 2 kings are on the board
    fn is_insufficient_material(&self) -> bool {
        if self.state.pieces[PieceType::Pawn]
            | self.state.pieces[PieceType::Rook]
            | self.state.pieces[PieceType::Queen]
            > 0
        {
            return false;
        }

        let knights = self.state.pieces[PieceType::Knight].count_ones();
        if knights >= 2 {
            return false;
        }

        // All bishops on same color squares (unless there is a knight)
        if self.state.pieces[PieceType::Bishop] > 0 && knights >= 1 {
            return false;
        }
        if self.state.pieces[PieceType::Bishop] & BB_LIGHT_SQUARES > 0
            && self.state.pieces[PieceType::Bishop] & BB_DARK_SQUARES > 0
        {
            return false;
        }

        true
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) enum Shift {
    #[default]
    North,
    East,
    South,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

impl<T> Index<Shift> for [T] {
    type Output = T;

    fn index(&self, index: Shift) -> &Self::Output {
        &self[index as usize]
    }
}

impl TryFrom<(i16, i16)> for Shift {
    type Error = color_eyre::Report;

    fn try_from(value: (i16, i16)) -> color_eyre::Result<Self> {
        Ok(match value {
            (0, 1) => North,
            (1, 0) => East,
            (0, -1) => South,
            (-1, 0) => West,
            (1, 1) => NorthEast,
            (-1, 1) => NorthWest,
            (1, -1) => SouthEast,
            (-1, -1) => SouthWest,
            _ => bail!("Invalid Direction Tuple: ({}, {})", value.0, value.1),
        })
    }
}

impl TryFrom<usize> for Shift {
    type Error = color_eyre::Report;

    fn try_from(value: usize) -> color_eyre::Result<Self> {
        Ok(match value {
            0 => North,
            1 => East,
            2 => South,
            3 => West,
            4 => NorthEast,
            5 => NorthWest,
            6 => SouthEast,
            7 => SouthWest,
            _ => bail!("Invalid Shift Number: {value}"),
        })
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) struct Square(pub u8);

impl<T> Index<Square> for [T] {
    type Output = T;

    fn index(&self, index: Square) -> &Self::Output {
        &self[index.0 as usize]
    }
}

// Workaround to allow to_bb on option type
pub trait ToBitBoard {
    fn to_bb(&self) -> BitBoard;
}

impl ToBitBoard for Option<Square> {
    fn to_bb(&self) -> BitBoard {
        match self {
            Some(sq) => sq.to_bb(),
            None => 0,
        }
    }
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

    pub fn dir(self, sq: Self) -> Shift {
        let (from_file, from_rank) = self.idx();
        let (to_file, to_rank) = sq.idx();
        let dx = (to_file as i16) - (from_file as i16);
        let dy = (to_rank as i16) - (from_rank as i16);
        Shift::try_from((dx.signum(), dy.signum())).unwrap()
    }

    pub const fn shifted(self, dir: Shift, units: u8) -> Self {
        match dir {
            Shift::North => Self(self.0 + 8 * units),
            Shift::East => Self(self.0 + units),
            Shift::South => Self(self.0 - 8 * units),
            Shift::West => Self(self.0 - units),
            Shift::NorthEast => Self(self.0 + 8 * units + units),
            Shift::NorthWest => Self(self.0 + 8 * units - units),
            Shift::SouthEast => Self(self.0 - 8 * units + units),
            Shift::SouthWest => Self(self.0 - 8 * units - units),
        }
    }

    pub const fn try_shifted(self, dir: Shift, units: u8) -> Option<Self> {
        let (file, rank) = self.idx();

        let (new_file, new_rank) = match dir {
            Shift::North => (file as i16, (rank + units) as i16),
            Shift::East => ((file + units) as i16, rank as i16),
            Shift::South => (file as i16, (rank as i16) - (units as i16)),
            Shift::West => ((file as i16) - (units as i16), rank as i16),
            Shift::NorthEast => ((file + units) as i16, (rank + units) as i16),
            Shift::NorthWest => ((file as i16) - (units as i16), (rank + units) as i16),
            Shift::SouthEast => ((file + units) as i16, (rank as i16) - (units as i16)),
            Shift::SouthWest => ((file as i16) - (units as i16), (rank as i16) - (units as i16)),
        };

        if (new_file < 0 || new_file >= 8) || (new_rank < 0 || new_rank >= 8) {
            return None;
        }

        Some(Square::from_idx((new_file as u8, new_rank as u8)))
    }

    #[inline]
    pub const fn flipped_y(self) -> Self {
        Square(self.0 ^ 56)
    }
    #[allow(dead_code)]
    #[inline]
    pub const fn flipped_x(self) -> Self {
        Square(self.0 ^ 7)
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
}
