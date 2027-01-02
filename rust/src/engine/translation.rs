use crate::{
    board::{Board, Shift, Square},
    consts::*,
    engine::core::IDXS_SIZE,
    moves::Move,
    pieces::{PieceType, Side},
};

const CASTLE_START: usize = 12 * 64;
const EP_START: usize = 13 * 64;

/// Re-orients to be from white's perspective always
pub fn board_to_tensor(slice: &mut [f32], board: &Board) {
    match board.state.turn {
        Side::White => white_to_tensor(slice, board),
        Side::Black => black_to_tensor(slice, board),
    }
}

pub fn move_to_idx(m: Move, turn: Side) -> usize {
    let m = if turn == Side::Black { m.mirrored() } else { m };

    let (from, to, _) = m.unpack();
    // Under promotion
    if m.is_promo() && !m.is_promo_to(PieceType::Queen) {
        let dir: usize = match from.dir(to) {
            Shift::NorthWest => 0,
            Shift::North => 1,
            Shift::NorthEast => 2,
            _ => panic!("Invalid Under Promotion Direction!"),
        };
        return (64 + (m.get_promo_piece().unwrap() as usize - 1) * 3 + dir) * 64 + from.0 as usize;
    }

    MOVE_TO_IDX[from][to] as usize
}

pub fn softmax(x: &mut [f32]) {
    let Some(&largest) = x.iter().max_by(|a, b| a.total_cmp(b)) else {
        return;
    };

    let mut total = 0.0;
    for v in &mut *x {
        *v = (*v - largest).exp();
        total += *v;
    }
    for v in x {
        *v /= total;
    }
}

#[inline]
pub fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

#[inline]
/// 2 * sigmoid - 1
pub fn sig_2xm1(x: f32) -> f32 {
    2.0 * sigmoid(x) - 1.0
}

pub fn to_pretty(n: f64) -> String {
    if n >= 1e9 {
        format!("{:.2}B", n / 1e9)
    } else if n >= 1e6 {
        format!("{:.2}M", n / 1e6)
    } else if n >= 1e3 {
        format!("{:.2}K", n / 1e3)
    } else {
        format!("{:.2}", n)
    }
}

fn white_to_tensor(slice: &mut [f32], board: &Board) {
    for side in SIDES {
        for piece in PIECES {
            let channel = side as usize * 6 + piece as usize;
            for sq in Square::from_bb(board.state.occupied[side] & board.state.pieces[piece]) {
                slice[channel * 64 + sq.0 as usize] = 1.0;
            }
        }
    }

    for sq in Square::from_bb(board.state.castle_rights) {
        slice[CASTLE_START + sq.0 as usize] = 1.0;
    }
    if let Some(ep_sq) = board.state.ep {
        slice[EP_START + ep_sq.0 as usize] = 1.0;
    }
}

fn black_to_tensor(slice: &mut [f32], board: &Board) {
    for (i, &side) in SIDES.iter().rev().enumerate() {
        for piece in PIECES {
            let channel = i * 6 + piece as usize;
            for sq in Square::from_bb(
                (board.state.occupied[side] & board.state.pieces[piece]).swap_bytes(),
            ) {
                slice[channel * 64 + sq.0 as usize] = 1.0;
            }
        }
    }
    for sq in Square::from_bb(board.state.castle_rights.swap_bytes()) {
        slice[CASTLE_START + sq.0 as usize] = 1.0;
    }
    if let Some(ep_sq) = board.state.ep {
        slice[EP_START + ep_sq.flipped_y().0 as usize] = 1.0;
    }
}

/// DOES NOT HANDLE UNDER PROMOTIONS
/// [from_sq][to_sq]
static MOVE_TO_IDX: [[u16; 64]; 64] = {
    // Make throw on invalid so we can catch it
    let mut ret = [[IDXS_SIZE as u16; 64]; 64];
    let mut norm_channels = [(Shift::North, 0_u8); 56];
    let mut i = 0;
    while i < 8 {
        let mut j = 0;
        while j < 7 {
            norm_channels[i * 7 + j] = (SHIFTS[i], (j + 1) as u8);
            j += 1
        }
        i += 1;
    }

    let mut knight_channels = [((Shift::North, 0_u8), (Shift::North, 0_u8)); 8];
    let mut i = 0;
    while i < 8 {
        let dir1 = if i / 4 == 0 { Shift::East } else { Shift::West };
        let dir2 = if i / 2 == 0 || i / 2 == 3 { Shift::North } else { Shift::South };
        let shift1 = if i % 4 == 0 || i % 4 == 3 { 1u8 } else { 2u8 };
        let shift2 = if i % 4 == 1 || i % 4 == 2 { 1u8 } else { 2u8 };
        knight_channels[i] = ((dir1, shift1), (dir2, shift2));
        i += 1;
    }

    let mut i = 0;
    while i < norm_channels.len() {
        let mut j = 0;
        while j < 64 {
            let sq1 = Square(j as u8);
            let sq2_opt = sq1.try_shifted(norm_channels[i].0, norm_channels[i].1);
            if let Some(sq2) = sq2_opt {
                ret[sq1.0 as usize][sq2.0 as usize] = (i * 64 + j) as u16
            }
            j += 1;
        }
        i += 1;
    }

    let mut i = 0;
    while i < knight_channels.len() {
        let mut j = 0;
        while j < 64 {
            let sq1 = Square(j as u8);
            let sq2_opt = sq1.try_shifted(knight_channels[i].0.0, knight_channels[i].0.1);
            let Some(sq2) = sq2_opt else {
                j += 1;
                continue;
            };
            let sq2_opt = sq2.try_shifted(knight_channels[i].1.0, knight_channels[i].1.1);
            let Some(sq2) = sq2_opt else {
                j += 1;
                continue;
            };

            ret[sq1.0 as usize][sq2.0 as usize] = ((56 + i) * 64 + j) as u16;
            j += 1;
        }
        i += 1;
    }

    ret
};

#[allow(dead_code)]
/// DOES NOT HANDLE MOVE FLAGS OTHER THAN UNDER PROMO
static IDX_TO_MOVE: [Move; IDXS_SIZE] = {
    let mut ret = [Move::NULL; IDXS_SIZE];
    let mut norm_channels = [(Shift::North, 0_u8); 56];
    let mut i = 0;
    while i < 8 {
        let mut j = 0;
        while j < 7 {
            norm_channels[i * 7 + j] = (SHIFTS[i], (j + 1) as u8);
            j += 1
        }
        i += 1;
    }

    let mut knight_channels = [((Shift::North, 0_u8), (Shift::North, 0_u8)); 8];
    let mut i = 0;
    while i < 8 {
        let dir1 = if i / 4 == 0 { Shift::East } else { Shift::West };
        let dir2 = if i / 2 == 0 || i / 2 == 3 { Shift::North } else { Shift::South };
        let shift1 = if i % 4 == 0 || i % 4 == 3 { 1u8 } else { 2u8 };
        let shift2 = if i % 4 == 1 || i % 4 == 2 { 1u8 } else { 2u8 };
        knight_channels[i] = ((dir1, shift1), (dir2, shift2));
        i += 1;
    }

    let mut under_promo_channels = [(Shift::North, PieceType::Pawn); 9];
    let mut i = 0;
    while i < 3 {
        let mut j = 0;
        while j < 3 {
            let dir = if j == 0 {
                Shift::NorthWest
            } else if j == 1 {
                Shift::North
            } else {
                Shift::NorthEast
            };
            under_promo_channels[i * 3 + j] = (dir, PIECES[i + 1]);
            j += 1;
        }
        i += 1;
    }

    let mut i = 0;
    while i < norm_channels.len() {
        let mut j = 0;
        while j < 64 {
            let sq1 = Square(j as u8);
            let sq2_opt = sq1.try_shifted(norm_channels[i].0, norm_channels[i].1);
            if let Some(sq2) = sq2_opt {
                ret[i * 64 + j] = Move::new(sq1, sq2, 0);
            }
            j += 1;
        }
        i += 1;
    }

    let mut i = 0;
    while i < knight_channels.len() {
        let mut j = 0;
        while j < 64 {
            let sq1 = Square(j as u8);
            let sq2_opt = sq1.try_shifted(knight_channels[i].0.0, knight_channels[i].0.1);
            let Some(sq2) = sq2_opt else {
                j += 1;
                continue;
            };
            let sq2_opt = sq2.try_shifted(knight_channels[i].1.0, knight_channels[i].1.1);
            let Some(sq2) = sq2_opt else {
                j += 1;
                continue;
            };

            ret[(56 + i) * 64 + j] = Move::new(sq1, sq2, 0);
            j += 1;
        }
        i += 1;
    }

    let mut i = 0;
    while i < under_promo_channels.len() {
        let mut j = 0;
        while j < 8 {
            let sq1 = Square(48 + j as u8);
            let sq2_opt = sq1.try_shifted(under_promo_channels[i].0, 1);
            if let Some(sq2) = sq2_opt {
                ret[(64 + i) * 64 + 48 + j] =
                    Move::new(sq1, sq2, Move::get_promo_to(under_promo_channels[i].1));
            };
            j += 1;
        }
        i += 1;
    }

    ret
};
