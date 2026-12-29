use crate::{
    board::{Board, Square},
    consts::*,
    pieces::Side,
};

const CASTLE_START: usize = 12 * 64;
const EP_START: usize = 13 * 64;

/// Re-orients to be from white's perspective always
/// DOES NOT DO EP, NEED TO CHECK FOR LEGALITY FIRST
pub fn board_to_tensor(slice: &mut [f32], board: &Board) {
    match board.state.turn {
        Side::White => white_to_tensor(slice, board),
        Side::Black => black_to_tensor(slice, board),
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
