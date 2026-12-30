#![allow(dead_code)]
use crate::{
    board::{BitBoard, Shift, Square},
    pieces::{PieceType, Side},
};

pub const PIECES: [PieceType; 6] = [
    PieceType::Pawn,
    PieceType::Knight,
    PieceType::Bishop,
    PieceType::Rook,
    PieceType::Queen,
    PieceType::King,
];
pub const SIDES: [Side; 2] = [Side::White, Side::Black];
pub const SHIFTS: [Shift; 8] = [
    Shift::North,
    Shift::East,
    Shift::South,
    Shift::West,
    Shift::NorthEast,
    Shift::NorthWest,
    Shift::SouthEast,
    Shift::SouthWest,
];

pub const PAWN_DIRS: [Shift; 2] = [Shift::North, Shift::South];

pub static PAWN_ATTACKS: [[BitBoard; 64]; 2] = {
    let mut side_moves: [[BitBoard; 64]; 2] = [[0; 64]; 2];
    let mut s = 0;
    while s < 2 {
        let mut i = 0u8;
        let mut moves: [BitBoard; 64] = [0; 64];
        while i < 64 {
            let mut j = 0;
            let mut bb: BitBoard = 0;
            while j < 2 {
                let dir1 = if s == 0 { Shift::North } else { Shift::South };
                let dir2 = if j == 0 { Shift::East } else { Shift::West };
                let Some(s1) = Square(i).try_shifted(dir1, 1) else {
                    j += 1;
                    continue;
                };
                let Some(s2) = s1.try_shifted(dir2, 1) else {
                    j += 1;
                    continue;
                };

                bb |= s2.to_bb();

                j += 1;
            }
            moves[i as usize] = bb;
            i += 1
        }
        side_moves[s] = moves;
        s += 1;
    }
    side_moves
};

pub static PAWN_MOVES: [[BitBoard; 64]; 2] = {
    let mut side_moves: [[BitBoard; 64]; 2] = [[0; 64]; 2];
    let mut s = 0;
    while s < 2 {
        let mut i = 0u8;
        let mut moves: [BitBoard; 64] = [0; 64];
        while i < 64 {
            let mut bb: BitBoard = 0;
            let dir = if s == 0 { Shift::North } else { Shift::South };
            let Some(s1) = Square(i).try_shifted(dir, 1) else {
                i += 1;
                continue;
            };

            bb |= s1.to_bb();

            if Square(i).to_bb() & BB_PAWN_RANKS[s] != 0 {
                bb |= Square(i).shifted(dir, 2).to_bb();
            }

            moves[i as usize] = bb;
            i += 1
        }
        side_moves[s] = moves;
        s += 1;
    }
    side_moves
};

pub static KNIGHT_MOVES: [BitBoard; 64] = {
    let mut i = 0u8;
    let mut moves: [BitBoard; 64] = [0; 64];
    while i < 64 {
        let mut j = 0;
        let mut bb: BitBoard = 0;
        while j < 8 {
            let dir1 = if j / 4 == 0 { Shift::East } else { Shift::West };
            let dir2 = if j / 2 == 0 || j / 2 == 3 { Shift::North } else { Shift::South };
            let shift1 = if j % 4 == 0 || j % 4 == 3 { 1u8 } else { 2u8 };
            let shift2 = if j % 4 == 1 || j % 4 == 2 { 1u8 } else { 2u8 };
            let Some(s1) = Square(i).try_shifted(dir1, shift1) else {
                j += 1;
                continue;
            };
            let Some(s2) = s1.try_shifted(dir2, shift2) else {
                j += 1;
                continue;
            };

            bb |= s2.to_bb();

            j += 1;
        }
        moves[i as usize] = bb;
        i += 1
    }
    moves
};

pub static KING_MOVES: [BitBoard; 64] = {
    let mut i = 0u8;
    let mut moves: [BitBoard; 64] = [0; 64];
    while i < 64 {
        let mut j = 0;
        let mut bb: BitBoard = 0;
        while j < 8 {
            let dir1 = if j / 4 == 0 { Shift::East } else { Shift::West };
            let dir2 = if j / 2 == 0 || j / 2 == 3 { Shift::South } else { Shift::North };
            let shift1 = if j != 3 && j != 7 { 1u8 } else { 0u8 };
            let shift2 = if j != 1 && j != 5 { 1u8 } else { 0u8 };
            let Some(s1) = Square(i).try_shifted(dir1, shift1) else {
                j += 1;
                continue;
            };
            let Some(s2) = s1.try_shifted(dir2, shift2) else {
                j += 1;
                continue;
            };

            bb |= s2.to_bb();

            j += 1;
        }
        moves[i as usize] = bb;
        i += 1
    }
    moves
};

/// [Side, Queen/King]
pub const CASTLE_BLOCKERS: [[BitBoard; 2]; 2] = [
    [B1_BB | C1_BB | D1_BB, F1_BB | G1_BB],
    [B8_BB | C8_BB | D8_BB, F8_BB | G8_BB],
];

/// [Side, Queen/King]
pub const CASTLE_MOVEMENT: [[BitBoard; 2]; 2] = [
    [C1_BB | D1_BB, F1_BB | G1_BB],
    [C8_BB | D8_BB, F8_BB | G8_BB],
];

/// [Side, Queen/King]
pub const CASTLE_DESTS: [[Square; 2]; 2] = [[C1, G1], [C8, G8]];

pub const BB_BACK_RANKS: [BitBoard; 2] = [BB_RANKS[0], BB_RANKS[7]];
pub const BB_PAWN_RANKS: [BitBoard; 2] = [BB_RANKS[1], BB_RANKS[6]];
pub const BB_CORNERS: BitBoard = A1_BB | H1_BB | A8_BB | H8_BB;
pub const BB_LIGHT_SQUARES: BitBoard = 0x55AA_55AA_55AA_55AA;
pub const BB_DARK_SQUARES: BitBoard = 0xAA55_AA55_AA55_AA55;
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
pub const BB_FILES: [BitBoard; 8] = [
    0x0101_0101_0101_0101,
    0x0101_0101_0101_0101 << 1,
    0x0101_0101_0101_0101 << 2,
    0x0101_0101_0101_0101 << 3,
    0x0101_0101_0101_0101 << 4,
    0x0101_0101_0101_0101 << 5,
    0x0101_0101_0101_0101 << 6,
    0x0101_0101_0101_0101 << 7,
];

pub const A1: Square = Square(0);
pub const B1: Square = Square(1);
pub const C1: Square = Square(2);
pub const D1: Square = Square(3);
pub const E1: Square = Square(4);
pub const F1: Square = Square(5);
pub const G1: Square = Square(6);
pub const H1: Square = Square(7);
pub const A2: Square = Square(8);
pub const B2: Square = Square(9);
pub const C2: Square = Square(10);
pub const D2: Square = Square(11);
pub const E2: Square = Square(12);
pub const F2: Square = Square(13);
pub const G2: Square = Square(14);
pub const H2: Square = Square(15);
pub const A3: Square = Square(16);
pub const B3: Square = Square(17);
pub const C3: Square = Square(18);
pub const D3: Square = Square(19);
pub const E3: Square = Square(20);
pub const F3: Square = Square(21);
pub const G3: Square = Square(22);
pub const H3: Square = Square(23);
pub const A4: Square = Square(24);
pub const B4: Square = Square(25);
pub const C4: Square = Square(26);
pub const D4: Square = Square(27);
pub const E4: Square = Square(28);
pub const F4: Square = Square(29);
pub const G4: Square = Square(30);
pub const H4: Square = Square(31);
pub const A5: Square = Square(32);
pub const B5: Square = Square(33);
pub const C5: Square = Square(34);
pub const D5: Square = Square(35);
pub const E5: Square = Square(36);
pub const F5: Square = Square(37);
pub const G5: Square = Square(38);
pub const H5: Square = Square(39);
pub const A6: Square = Square(40);
pub const B6: Square = Square(41);
pub const C6: Square = Square(42);
pub const D6: Square = Square(43);
pub const E6: Square = Square(44);
pub const F6: Square = Square(45);
pub const G6: Square = Square(46);
pub const H6: Square = Square(47);
pub const A7: Square = Square(48);
pub const B7: Square = Square(49);
pub const C7: Square = Square(50);
pub const D7: Square = Square(51);
pub const E7: Square = Square(52);
pub const F7: Square = Square(53);
pub const G7: Square = Square(54);
pub const H7: Square = Square(55);
pub const A8: Square = Square(56);
pub const B8: Square = Square(57);
pub const C8: Square = Square(58);
pub const D8: Square = Square(59);
pub const E8: Square = Square(60);
pub const F8: Square = Square(61);
pub const G8: Square = Square(62);
pub const H8: Square = Square(63);

pub const A1_BB: BitBoard = Square(0).to_bb();
pub const B1_BB: BitBoard = Square(1).to_bb();
pub const C1_BB: BitBoard = Square(2).to_bb();
pub const D1_BB: BitBoard = Square(3).to_bb();
pub const E1_BB: BitBoard = Square(4).to_bb();
pub const F1_BB: BitBoard = Square(5).to_bb();
pub const G1_BB: BitBoard = Square(6).to_bb();
pub const H1_BB: BitBoard = Square(7).to_bb();
pub const A2_BB: BitBoard = Square(8).to_bb();
pub const B2_BB: BitBoard = Square(9).to_bb();
pub const C2_BB: BitBoard = Square(10).to_bb();
pub const D2_BB: BitBoard = Square(11).to_bb();
pub const E2_BB: BitBoard = Square(12).to_bb();
pub const F2_BB: BitBoard = Square(13).to_bb();
pub const G2_BB: BitBoard = Square(14).to_bb();
pub const H2_BB: BitBoard = Square(15).to_bb();
pub const A3_BB: BitBoard = Square(16).to_bb();
pub const B3_BB: BitBoard = Square(17).to_bb();
pub const C3_BB: BitBoard = Square(18).to_bb();
pub const D3_BB: BitBoard = Square(19).to_bb();
pub const E3_BB: BitBoard = Square(20).to_bb();
pub const F3_BB: BitBoard = Square(21).to_bb();
pub const G3_BB: BitBoard = Square(22).to_bb();
pub const H3_BB: BitBoard = Square(23).to_bb();
pub const A4_BB: BitBoard = Square(24).to_bb();
pub const B4_BB: BitBoard = Square(25).to_bb();
pub const C4_BB: BitBoard = Square(26).to_bb();
pub const D4_BB: BitBoard = Square(27).to_bb();
pub const E4_BB: BitBoard = Square(28).to_bb();
pub const F4_BB: BitBoard = Square(29).to_bb();
pub const G4_BB: BitBoard = Square(30).to_bb();
pub const H4_BB: BitBoard = Square(31).to_bb();
pub const A5_BB: BitBoard = Square(32).to_bb();
pub const B5_BB: BitBoard = Square(33).to_bb();
pub const C5_BB: BitBoard = Square(34).to_bb();
pub const D5_BB: BitBoard = Square(35).to_bb();
pub const E5_BB: BitBoard = Square(36).to_bb();
pub const F5_BB: BitBoard = Square(37).to_bb();
pub const G5_BB: BitBoard = Square(38).to_bb();
pub const H5_BB: BitBoard = Square(39).to_bb();
pub const A6_BB: BitBoard = Square(40).to_bb();
pub const B6_BB: BitBoard = Square(41).to_bb();
pub const C6_BB: BitBoard = Square(42).to_bb();
pub const D6_BB: BitBoard = Square(43).to_bb();
pub const E6_BB: BitBoard = Square(44).to_bb();
pub const F6_BB: BitBoard = Square(45).to_bb();
pub const G6_BB: BitBoard = Square(46).to_bb();
pub const H6_BB: BitBoard = Square(47).to_bb();
pub const A7_BB: BitBoard = Square(48).to_bb();
pub const B7_BB: BitBoard = Square(49).to_bb();
pub const C7_BB: BitBoard = Square(50).to_bb();
pub const D7_BB: BitBoard = Square(51).to_bb();
pub const E7_BB: BitBoard = Square(52).to_bb();
pub const F7_BB: BitBoard = Square(53).to_bb();
pub const G7_BB: BitBoard = Square(54).to_bb();
pub const H7_BB: BitBoard = Square(55).to_bb();
pub const A8_BB: BitBoard = Square(56).to_bb();
pub const B8_BB: BitBoard = Square(57).to_bb();
pub const C8_BB: BitBoard = Square(58).to_bb();
pub const D8_BB: BitBoard = Square(59).to_bb();
pub const E8_BB: BitBoard = Square(60).to_bb();
pub const F8_BB: BitBoard = Square(61).to_bb();
pub const G8_BB: BitBoard = Square(62).to_bb();
pub const H8_BB: BitBoard = Square(63).to_bb();
