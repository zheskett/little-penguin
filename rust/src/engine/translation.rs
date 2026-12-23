use crate::{
    board::{Board, Square},
    consts::{PIECES, SIDES},
    pieces::Side,
};

/// Re-orients to be from white's perspective always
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
}
