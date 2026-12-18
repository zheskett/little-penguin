#![allow(unused)]
use color_eyre::eyre::bail;

use crate::{board::Square, pieces::PieceType};

const FROM_MASK: u16 = 0x003F;
const TO_MASK: u16 = 0x0FC0;
const FLAGS_MASK: u16 = 0xF000;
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
        if !(4..=5).contains(&uci_str.len()) {
            bail!("Invalid Move: {uci_str}");
        }
        let chars: Vec<char> = uci_str.chars().collect();
        let first = Square::try_parse(chars[0], chars[1])?;
        let second = Square::try_parse(chars[2], chars[3])?;
        let flags = if chars.len() == 5 {
            Self::get_promo_to(PieceType::try_from(chars[4])?)
        } else {
            0
        };

        Ok(Move::new(first, second, flags))
    }

    pub fn encode(self) -> String {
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
    #[inline]
    pub const fn is_promo_to(self, piece: PieceType) -> bool {
        match piece {
            PieceType::Pawn | PieceType::King => false,
            _ => self.flags() ^ (PROMO_MASK | (piece as u8 - 1)) == 0,
        }
    }
    #[inline]
    pub fn get_promo_piece(self) -> Option<PieceType> {
        if !self.is_promo() {
            return None;
        }

        Some(match self.flags() & (SPECIAL1_MASK | SPECIAL0_MASK) {
            0 => PieceType::Knight,
            1 => PieceType::Bishop,
            2 => PieceType::Rook,
            _ => PieceType::Queen,
        })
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
    pub const fn apply_capture(flags: MoveFlags) -> MoveFlags {
        flags | CAPTURE_MASK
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
