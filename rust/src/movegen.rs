use std::fmt;

use crate::{
    board::{BitBoard, Board, BoardState, GameFlag, Shift, Square, ToBitBoard},
    consts::*,
    moves::Move,
    pieces::PieceType,
};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct DangerRet {
    danger: BitBoard,
    checkers: BitBoard,
}

#[derive(Debug, Default)]
pub struct MoveGen {
    pub moves: Vec<Move>,
    pub flag: GameFlag,
    pub has_ep: bool,
}

impl MoveGen {
    fn apply_gen_flags(&mut self, danger: &DangerRet) {
        let is_check = danger.checkers != 0;
        if self.moves.is_empty() {
            self.flag = if is_check { GameFlag::Checkmate } else { GameFlag::Stalemate }
        } else {
            self.flag = if is_check { GameFlag::Check } else { GameFlag::Normal }
        }
    }
}

impl MoveGen {
    pub fn gen_moves(state: &BoardState) -> Self {
        let mut ret = MoveGen::default();
        let my_occ = state.occupied[state.turn];
        let other_occ = state.occupied[state.turn.other()];

        // King
        let k_sq = Square((state.pieces[PieceType::King] & my_occ).trailing_zeros() as u8);
        let danger = Self::king_danger(state);
        let k_moves = KING_MOVES[k_sq] & !danger.danger & !my_occ;
        for k_mv in Square::from_bb(k_moves) {
            let mut flags = 0_u8;
            if k_mv.to_bb() & other_occ != 0 {
                Move::apply_capture(&mut flags);
            }
            ret.moves.push(Move::new(k_sq, k_mv, flags));
        }

        let num_checkers = danger.checkers.count_ones();
        // Only king moves on double+ check
        if num_checkers >= 2 {
            ret.apply_gen_flags(&danger);
            return ret;
        }

        // (Queen, King) sides
        let can_castle: [bool; 2] =
            if num_checkers == 0 { Self::calc_castle(state, danger.danger) } else { [false; 2] };
        for (i, &val) in can_castle.iter().enumerate() {
            if val {
                let flags = if i == 0 { Move::get_queen_castle() } else { Move::get_king_castle() };
                ret.moves
                    .push(Move::new(k_sq, CASTLE_DESTS[state.turn][i], flags));
            }
        }

        // Checks
        let mut capture_mask: BitBoard = !0;
        let mut push_mask: BitBoard = !0;
        if num_checkers == 1 {
            capture_mask = danger.checkers;
            let cap_sq = Square(danger.checkers.trailing_zeros() as u8);
            push_mask = if state.piece_on(cap_sq).unwrap().is_slider() {
                cast_between(cap_sq, k_sq)
            } else {
                0
            };
        }

        // Pins
        let mut pins: BitBoard = 0;
        for &dir in &SHIFTS {
            // Swap to cap self
            let collide_me = cast_rays(k_sq, other_occ, my_occ, &[dir]).1;
            if collide_me == 0 {
                continue;
            }
            let pin_sq = Square(collide_me.trailing_zeros() as u8);
            let collide_enemy = cast_rays(pin_sq, my_occ, other_occ, &[dir]).1;
            if collide_enemy == 0 {
                continue;
            }
            let enemy_piece = state
                .piece_on(Square(collide_enemy.trailing_zeros() as u8))
                .unwrap();
            if !enemy_piece.can_slide(dir) {
                continue;
            }

            pins |= pin_sq.to_bb();
            let piece = state.piece_on(pin_sq).unwrap();
            if matches!(piece, PieceType::Knight | PieceType::King) {
                continue;
            }
            let dir = Square::dir(k_sq, pin_sq);
            let rm_pin_bb = my_occ & !pin_sq.to_bb();
            let pin_ray = {
                let r = cast_rays(k_sq, rm_pin_bb, other_occ, &[dir]);
                r.0 | r.1
            };
            match state.piece_on(pin_sq).unwrap() {
                PieceType::Pawn => {
                    ret.push_pawn_moves(state, pin_sq.to_bb(), pin_ray, capture_mask, push_mask)
                }
                PieceType::Bishop => {
                    ret.push_bishop_moves(state, pin_sq.to_bb(), pin_ray, push_mask | capture_mask)
                }
                PieceType::Rook => {
                    ret.push_rook_moves(state, pin_sq.to_bb(), pin_ray, push_mask | capture_mask)
                }
                PieceType::Queen => {
                    ret.push_queen_moves(state, pin_sq.to_bb(), pin_ray, push_mask | capture_mask)
                }
                _ => (),
            }
        }

        let pawns_bb = state.pieces[PieceType::Pawn] & my_occ & !pins;
        ret.push_pawn_moves(state, pawns_bb, !0, capture_mask, push_mask);

        let knights_bb = state.pieces[PieceType::Knight] & my_occ & !pins;
        ret.push_knight_moves(state, knights_bb, capture_mask | push_mask);

        let bishops_bb = state.pieces[PieceType::Bishop] & my_occ & !pins;
        ret.push_bishop_moves(state, bishops_bb, !0, capture_mask | push_mask);

        let rooks_bb = state.pieces[PieceType::Rook] & my_occ & !pins;
        ret.push_rook_moves(state, rooks_bb, !0, capture_mask | push_mask);

        let queens_bb = state.pieces[PieceType::Queen] & my_occ & !pins;
        ret.push_queen_moves(state, queens_bb, !0, capture_mask | push_mask);

        ret.apply_gen_flags(&danger);
        ret
    }

    fn king_danger(state: &BoardState) -> DangerRet {
        let mut ret = DangerRet::default();

        // Drop king for king danger bb
        let my_king_bb = state.occupied[state.turn] & state.pieces[PieceType::King];
        let my_king_sq = Square(my_king_bb.trailing_zeros() as u8);
        let occupied = state.occupied[state.turn] & !my_king_bb;
        let other_side = state.turn.other();

        // Pawns
        for p_sq in Square::from_bb(state.pieces[PieceType::Pawn] & state.occupied[other_side]) {
            let pa = PAWN_ATTACKS[other_side][p_sq];
            ret.danger |= pa;
        }
        ret.checkers |= PAWN_ATTACKS[state.turn][my_king_sq]
            & (state.pieces[PieceType::Pawn] & state.occupied[other_side]);

        // Knights
        for n_sq in Square::from_bb(state.pieces[PieceType::Knight] & state.occupied[other_side]) {
            let na = KNIGHT_MOVES[n_sq];
            ret.danger |= na;
        }
        ret.checkers |= KNIGHT_MOVES[my_king_sq]
            & (state.pieces[PieceType::Knight] & state.occupied[other_side]);

        // Bishop
        for b_sq in Square::from_bb(state.pieces[PieceType::Bishop] & state.occupied[other_side]) {
            // By swapping occ, can use "captures" as danger squares
            let bb = cast_diagonals(b_sq, occupied, state.occupied[other_side]);
            ret.danger |= bb.0 | bb.1;
            if bb.0 & my_king_bb != 0 {
                ret.checkers |= b_sq.to_bb();
            }
        }

        // Rook
        for r_sq in Square::from_bb(state.pieces[PieceType::Rook] & state.occupied[other_side]) {
            let bb = cast_orthogonals(r_sq, occupied, state.occupied[other_side]);
            ret.danger |= bb.0 | bb.1;
            if bb.0 & my_king_bb != 0 {
                ret.checkers |= r_sq.to_bb();
            }
        }

        // Queens
        for q_sq in Square::from_bb(state.pieces[PieceType::Queen] & state.occupied[other_side]) {
            let bb = cast_all(q_sq, occupied, state.occupied[other_side]);
            ret.danger |= bb.0 | bb.1;
            if bb.0 & my_king_bb != 0 {
                ret.checkers |= q_sq.to_bb();
            }
        }

        // King
        for k_sq in Square::from_bb(state.pieces[PieceType::King] & state.occupied[other_side]) {
            ret.danger |= KING_MOVES[k_sq];
            // Can't be in check from king
        }

        ret
    }

    fn calc_castle(state: &BoardState, danger: BitBoard) -> [bool; 2] {
        let my_castle_rights = state.castle_rights & BB_BACK_RANKS[state.turn];
        let occ = state.occupied[0] | state.occupied[1];
        [
            (my_castle_rights & BB_FILES[0] != 0)
                && (CASTLE_BLOCKERS[state.turn][0] & occ == 0)
                && (CASTLE_MOVEMENT[state.turn][0] & danger == 0),
            (my_castle_rights & BB_FILES[7] != 0)
                && (CASTLE_BLOCKERS[state.turn][1] & occ == 0)
                && (CASTLE_MOVEMENT[state.turn][1] & danger == 0),
        ]
    }

    fn push_pawn_moves(
        &mut self,
        state: &BoardState,
        pawns_bb: BitBoard,
        pin_ray: BitBoard,
        capture_mask: BitBoard,
        push_mask: BitBoard,
    ) {
        let side = state.turn;
        let my_occ = state.occupied[side];
        let other_occ = state.occupied[side.other()];
        let occ = my_occ | other_occ;
        let ep_bb = state.ep.to_bb();

        for p_sq in Square::from_bb(pawns_bb) {
            // Push
            for sq in Square::from_bb(PAWN_MOVES[side][p_sq] & !occ & push_mask & pin_ray) {
                if sq.to_bb() & BB_BACK_RANKS[side.other()] != 0 {
                    self.moves
                        .push(Move::new(p_sq, sq, Move::get_promo_to(PieceType::Knight)));
                    self.moves
                        .push(Move::new(p_sq, sq, Move::get_promo_to(PieceType::Bishop)));
                    self.moves
                        .push(Move::new(p_sq, sq, Move::get_promo_to(PieceType::Rook)));
                    self.moves
                        .push(Move::new(p_sq, sq, Move::get_promo_to(PieceType::Queen)));
                    continue;
                }

                let mut flags = 0;
                if p_sq.dist(sq) == 2 {
                    if p_sq.shifted(PAWN_DIRS[side], 1).to_bb() & occ != 0 {
                        continue;
                    }
                    flags = Move::get_dp_push();
                }
                self.moves.push(Move::new(p_sq, sq, flags));
            }

            // Capture (no-ep)
            for sq in Square::from_bb(PAWN_ATTACKS[side][p_sq] & other_occ & capture_mask & pin_ray)
            {
                if sq.to_bb() & BB_BACK_RANKS[side.other()] != 0 {
                    self.moves
                        .push(Move::new(p_sq, sq, Move::get_cap_promo_to(PieceType::Knight)));
                    self.moves
                        .push(Move::new(p_sq, sq, Move::get_cap_promo_to(PieceType::Bishop)));
                    self.moves
                        .push(Move::new(p_sq, sq, Move::get_cap_promo_to(PieceType::Rook)));
                    self.moves
                        .push(Move::new(p_sq, sq, Move::get_cap_promo_to(PieceType::Queen)));
                    continue;
                }

                self.moves.push(Move::new(p_sq, sq, Move::get_capture()));
            }

            // En Passant
            for sq in Square::from_bb(PAWN_ATTACKS[side][p_sq] & ep_bb & pin_ray) {
                let cap_sq = sq.shifted(PAWN_DIRS[side.other()], 1);
                if ep_bb & push_mask == 0 && cap_sq.to_bb() & capture_mask == 0 {
                    continue;
                }

                // Ray cast to avoid discovered ep check
                let my_occ_rm = my_occ & !p_sq.to_bb();
                let other_occ_rm = other_occ & !cap_sq.to_bb();
                let k_sq = Square((state.pieces[PieceType::King] & my_occ).trailing_zeros() as u8);
                let hits_bb =
                    cast_rays(k_sq, my_occ_rm, other_occ_rm, &[Shift::East, Shift::West]).1;
                if !Square::from_bb(hits_bb)
                    .any(|v| state.piece_on(v).unwrap().is_horizontal_slider())
                {
                    self.moves.push(Move::new(p_sq, sq, Move::get_ep()));
                    self.has_ep = true
                }
            }
        }
    }

    fn push_knight_moves(&mut self, state: &BoardState, knights_bb: BitBoard, mask: BitBoard) {
        let side = state.turn;
        let my_occ = state.occupied[side];
        let other_occ = state.occupied[side.other()];

        for n_sq in Square::from_bb(knights_bb) {
            for sq in Square::from_bb(KNIGHT_MOVES[n_sq] & !my_occ & mask) {
                let flags = if sq.to_bb() & other_occ != 0 { Move::get_capture() } else { 0 };
                self.moves.push(Move::new(n_sq, sq, flags));
            }
        }
    }

    fn push_bishop_moves(
        &mut self,
        state: &BoardState,
        bishops_bb: BitBoard,
        pin_ray: BitBoard,
        mask: BitBoard,
    ) {
        let side = state.turn;
        let my_occ = state.occupied[side];
        let other_occ = state.occupied[side.other()];

        for b_sq in Square::from_bb(bishops_bb) {
            let cast = cast_diagonals(b_sq, my_occ, other_occ);

            for sq in Square::from_bb(cast.0 & mask & pin_ray) {
                self.moves.push(Move::new(b_sq, sq, 0));
            }

            for sq in Square::from_bb(cast.1 & mask & pin_ray) {
                self.moves.push(Move::new(b_sq, sq, Move::get_capture()));
            }
        }
    }

    fn push_rook_moves(
        &mut self,
        state: &BoardState,
        rooks_bb: BitBoard,
        pin_ray: BitBoard,
        mask: BitBoard,
    ) {
        let side = state.turn;
        let my_occ = state.occupied[side];
        let other_occ = state.occupied[side.other()];

        for r_sq in Square::from_bb(rooks_bb) {
            let cast = cast_orthogonals(r_sq, my_occ, other_occ);

            for sq in Square::from_bb(cast.0 & mask & pin_ray) {
                self.moves.push(Move::new(r_sq, sq, 0));
            }

            for sq in Square::from_bb(cast.1 & mask & pin_ray) {
                self.moves.push(Move::new(r_sq, sq, Move::get_capture()));
            }
        }
    }

    fn push_queen_moves(
        &mut self,
        state: &BoardState,
        queens_bb: BitBoard,
        pin_ray: BitBoard,
        mask: BitBoard,
    ) {
        let side = state.turn;
        let my_occ = state.occupied[side];
        let other_occ = state.occupied[side.other()];

        for q_sq in Square::from_bb(queens_bb) {
            let cast = cast_all(q_sq, my_occ, other_occ);

            for sq in Square::from_bb(cast.0 & mask & pin_ray) {
                self.moves.push(Move::new(q_sq, sq, 0));
            }

            for sq in Square::from_bb(cast.1 & mask & pin_ray) {
                self.moves.push(Move::new(q_sq, sq, Move::get_capture()));
            }
        }
    }
}

impl Board {
    pub fn perft_divide(&mut self, depth: i32) -> String {
        let moves = self.moves();
        let mut string_moves: Vec<(Move, String)> =
            moves.iter().copied().map(|x| (x, x.encode())).collect();
        string_moves.sort_by(|a, b| a.1.cmp(&b.1));

        let mut ret = String::new();
        let mut total = 0;
        for (m, s) in string_moves {
            self.push(m);
            let val = self.perft(depth - 1);
            total += val;
            self.pop();
            ret.push_str(&fmt::format(format_args!("{}: {}\n", s, val)));
        }

        ret.push('\n');
        ret.push_str(&fmt::format(format_args!("Nodes searched: {}", total)));
        ret
    }

    pub fn perft(&mut self, depth: i32) -> i64 {
        if depth <= 0 {
            return 1;
        }

        let moves = Vec::from(self.moves());
        let mut num_nodes = 0;
        for m in moves {
            self.push(m);
            num_nodes += self.perft(depth - 1);
            self.pop();
        }

        num_nodes
    }
}

/// (Moves, Captures)
fn cast_rays(
    square: Square,
    my_occ: BitBoard,
    other_occ: BitBoard,
    directions: &[Shift],
) -> (BitBoard, BitBoard) {
    let mut ret_move: BitBoard = 0;
    let mut ret_capture: BitBoard = 0;
    for &dir in directions {
        for units in 1..8_u8 {
            let Some(next_sq) = square.try_shifted(dir, units) else {
                break;
            };
            if next_sq.to_bb() & my_occ != 0 {
                break;
            }
            if next_sq.to_bb() & other_occ != 0 {
                ret_capture |= next_sq.to_bb();
                break;
            }
            ret_move |= next_sq.to_bb();
        }
    }

    (ret_move, ret_capture)
}

/// (Moves, Captures)
fn cast_between(from: Square, to: Square) -> BitBoard {
    let mut ret: BitBoard = 0;
    let dir = from.dir(to);

    for units in 1..from.dist(to) {
        let next_sq = from.shifted(dir, units);
        ret |= next_sq.to_bb();
    }

    ret
}

/// (Moves, Captures)
fn cast_all(square: Square, my_occ: BitBoard, other_occ: BitBoard) -> (BitBoard, BitBoard) {
    cast_rays(square, my_occ, other_occ, &SHIFTS)
}

/// (Moves, Captures)
fn cast_orthogonals(square: Square, my_occ: BitBoard, other_occ: BitBoard) -> (BitBoard, BitBoard) {
    cast_rays(square, my_occ, other_occ, &SHIFTS[..=Shift::West as usize])
}

/// (Moves, Captures)
fn cast_diagonals(square: Square, my_occ: BitBoard, other_occ: BitBoard) -> (BitBoard, BitBoard) {
    cast_rays(square, my_occ, other_occ, &SHIFTS[Shift::NorthEast as usize..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perft() {
        let mut board =
            Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1")
                .unwrap();
        let perft_nodes = board.perft(4);
        assert2::assert!(perft_nodes == 4085603);
    }

    #[test]
    fn starting_pos() {
        let mut board = Board::new();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);
        assert2::assert!(k_moves.count() == 0);

        assert2::assert!(moves.len() == 20);
    }

    #[test]
    fn king_moves() {
        let mut board = Board::from_fen("2r1r3/8/8/8/8/3K4/3P4/8 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        assert2::assert!(moves.len() == 1);

        let mut board = Board::from_fen("8/7R/1k6/8/1QBN4/8/1K6/8 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        assert2::assert!(moves.len() == 0);

        let mut board = Board::from_fen("8/3K3R/1k6/8/1QB5/8/8/8 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        assert2::assert!(moves.len() == 1);

        let mut board = Board::from_fen("4K3/8/8/8/4R3/3RkR2/8/8 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        assert2::assert!(moves.len() == 1);

        let mut board = Board::from_fen("8/8/1Q6/2Q1r3/3k4/6Q1/8/3KQ3 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 0);
    }

    #[test]
    fn castling_queen_side() {
        let mut board =
            Board::from_fen("r3kbnr/pppppppp/8/8/8/8/PPPPPPPP/R3KBNR w KQkq - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 2);

        let mut board =
            Board::from_fen("r3kbnr/pppppppp/8/8/8/8/PPPPPPPP/R3KBNR w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 1);

        let mut board =
            Board::from_fen("r3kbnr/pppppppp/8/8/8/8/PPPPPPPP/R3KBNR b KQkq - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 2);
    }

    #[test]
    fn castling_king_side() {
        let mut board =
            Board::from_fen("rnbqk2r/pppppppp/8/8/8/8/PPPPPPPP/RNBQK2R w KQ - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 2);

        let mut board =
            Board::from_fen("rnbqk2r/pppppppp/8/8/8/8/PPPPPPPP/RNBQK2R b kq - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 2);

        let mut board =
            Board::from_fen("rnbqk2r/pppppppp/8/8/8/8/PPPPPPPP/RNBQK2R b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 1);
    }

    #[test]
    fn castling_through_check() {
        let mut board = Board::from_fen("4k3/8/8/8/5q2/8/8/4K2R w K - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 2);

        let mut board = Board::from_fen("4k3/8/8/8/8/8/4p3/R3K2R w KQ - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 3);

        let mut board = Board::from_fen("r3k2r/4R3/8/8/8/8/8/R3K2R b KQkq - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 3);
    }

    #[test]
    fn castling_blockers() {
        let mut board = Board::from_fen("r1N1k1pr/8/8/8/8/8/8/Rp2K1NR w KQkq - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 5);

        let mut board = Board::from_fen("r1N1k1pr/8/8/8/8/8/8/Rp2K1NR b KQkq - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let k_sq =
            Square((board.state.pieces[PieceType::King as usize] & my_occ).trailing_zeros() as u8);
        let k_moves = moves.iter().filter(|m| m.first() == k_sq);

        assert2::assert!(k_moves.count() == 4);
    }

    #[test]
    fn basic_pawn_moves() {
        let mut board = Board::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 2);

        let mut board = Board::from_fen("4k1n1/7P/8/8/8/8/8/4K3 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 8);

        let mut board = Board::from_fen("4k3/8/4p3/3R1B2/8/8/8/4K3 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 3);
    }

    #[test]
    fn pawn_pins_checks() {
        let mut board = Board::from_fen("4k3/8/4p3/3R1B2/8/8/4R3/4K3 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 1);

        let mut board = Board::from_fen("4k3/8/4p3/3R1B2/4r3/8/4R3/4K3 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 3);

        let mut board = Board::from_fen("3k4/4p3/5B2/8/8/8/8/4K3 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 1);

        let mut board = Board::from_fen("4k3/8/8/8/8/5q2/4P3/5K2 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 0);

        let mut board = Board::from_fen("4k3/8/8/8/2q5/5q1R/4P3/5K2 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 0);
    }

    #[test]
    fn pawn_ep() {
        // Basic EP
        let mut board = Board::from_fen("4k3/8/8/4Pp2/8/8/8/4K3 w - f6 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 2);

        // EP pin
        let mut board = Board::from_fen("8/8/7Q/8/4Pp2/6P1/8/2k3K1 b - e3 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 1);

        // EP check push
        let mut board = Board::from_fen("4k3/8/6b1/8/3pP3/8/2K5/8 b - d3 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 1);

        // EP check capture
        let mut board = Board::from_fen("4k3/8/4p3/3pP3/2K5/8/8/8 w - d6 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 1);

        // EP check invalid capture
        let mut board = Board::from_fen("4k3/8/4q3/3pP3/4K3/8/8/8 w - d6 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 0);

        // EP discovered check
        let mut board = Board::from_fen("8/8/8/8/2k1Pp1Q/6P1/8/4K3 b - e3 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let p_sq =
            Square((board.state.pieces[PieceType::Pawn as usize] & my_occ).trailing_zeros() as u8);
        let p_moves = moves.iter().filter(|m| m.first() == p_sq);

        assert2::assert!(p_moves.count() == 2);
    }

    #[test]
    fn knights() {
        let mut board = Board::from_fen("4k3/8/8/4N3/8/8/P7/4K3 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let n_sq = Square(
            (board.state.pieces[PieceType::Knight as usize] & my_occ).trailing_zeros() as u8,
        );
        let n_moves = moves.iter().filter(|m| m.first() == n_sq);

        assert2::assert!(n_moves.count() == 8);

        let mut board = Board::from_fen("4k3/4q3/8/4N3/8/8/8/4K3 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let n_sq = Square(
            (board.state.pieces[PieceType::Knight as usize] & my_occ).trailing_zeros() as u8,
        );
        let n_moves = moves.iter().filter(|m| m.first() == n_sq);

        assert2::assert!(n_moves.count() == 0);

        let mut board = Board::from_fen("4k3/8/8/8/4N3/6q1/8/4K3 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let n_sq = Square(
            (board.state.pieces[PieceType::Knight as usize] & my_occ).trailing_zeros() as u8,
        );
        let n_moves = moves.iter().filter(|m| m.first() == n_sq);

        assert2::assert!(n_moves.count() == 2);

        let mut board = Board::from_fen("4k3/8/8/8/4N3/6q1/5R2/4K3 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let n_sq = Square(
            (board.state.pieces[PieceType::Knight as usize] & my_occ).trailing_zeros() as u8,
        );
        let n_moves = moves.iter().filter(|m| m.first() == n_sq);

        assert2::assert!(n_moves.count() == 7);
    }

    #[test]
    fn bishops() {
        let mut board = Board::from_fen("r1N1k3/1b6/8/8/8/8/8/4K3 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let b_sq = Square(
            (board.state.pieces[PieceType::Bishop as usize] & my_occ).trailing_zeros() as u8,
        );
        let b_moves = moves.iter().filter(|m| m.first() == b_sq);

        assert2::assert!(b_moves.count() == 8);

        let mut board = Board::from_fen("4k3/8/5N1r/2r5/3b4/2r1r3/8/3K4 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let b_sq = Square(
            (board.state.pieces[PieceType::Bishop as usize] & my_occ).trailing_zeros() as u8,
        );
        let b_moves = moves.iter().filter(|m| m.first() == b_sq);

        assert2::assert!(b_moves.count() == 1);

        let mut board = Board::from_fen("8/8/8/3k4/3b4/3R4/8/3K4 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let b_sq = Square(
            (board.state.pieces[PieceType::Bishop as usize] & my_occ).trailing_zeros() as u8,
        );
        let b_moves = moves.iter().filter(|m| m.first() == b_sq);

        assert2::assert!(b_moves.count() == 0);

        let mut board = Board::from_fen("8/8/1k1b4/8/8/1R6/8/3K4 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let b_sq = Square(
            (board.state.pieces[PieceType::Bishop as usize] & my_occ).trailing_zeros() as u8,
        );
        let b_moves = moves.iter().filter(|m| m.first() == b_sq);

        assert2::assert!(b_moves.count() == 1);
    }

    #[test]
    fn rooks() {
        let mut board = Board::from_fen("8/8/8/8/3kr3/8/8/3K4 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let r_sq =
            Square((board.state.pieces[PieceType::Rook as usize] & my_occ).trailing_zeros() as u8);
        let r_moves = moves.iter().filter(|m| m.first() == r_sq);

        assert2::assert!(r_moves.count() == 10);

        let mut board = Board::from_fen("3Q4/3Q4/3r4/8/3k4/8/8/3K4 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let r_sq =
            Square((board.state.pieces[PieceType::Rook as usize] & my_occ).trailing_zeros() as u8);
        let r_moves = moves.iter().filter(|m| m.first() == r_sq);

        assert2::assert!(r_moves.count() == 2);

        let mut board = Board::from_fen("8/8/1Q6/2Q1r3/3k4/6Q1/8/3KQ3 b - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[1];

        let r_sq =
            Square((board.state.pieces[PieceType::Rook as usize] & my_occ).trailing_zeros() as u8);
        let r_moves = moves.iter().filter(|m| m.first() == r_sq);

        assert2::assert!(r_moves.count() == 1);
    }

    #[test]
    fn queens() {
        let mut board = Board::from_fen("4k3/2r5/4b3/4QN2/8/2R3r1/8/3K4 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let q_sq =
            Square((board.state.pieces[PieceType::Queen as usize] & my_occ).trailing_zeros() as u8);
        let q_moves = moves.iter().filter(|m| m.first() == q_sq);

        assert2::assert!(q_moves.count() == 17);

        let mut board = Board::from_fen("4K3/8/8/4Q3/8/4r3/8/4k3 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let q_sq =
            Square((board.state.pieces[PieceType::Queen as usize] & my_occ).trailing_zeros() as u8);
        let q_moves = moves.iter().filter(|m| m.first() == q_sq);

        assert2::assert!(q_moves.count() == 4);

        let mut board = Board::from_fen("4K3/8/4R3/4Q3/8/4r3/8/4k3 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let q_sq =
            Square((board.state.pieces[PieceType::Queen as usize] & my_occ).trailing_zeros() as u8);
        let q_moves = moves.iter().filter(|m| m.first() == q_sq);

        assert2::assert!(q_moves.count() == 22);

        let mut board = Board::from_fen("4k3/8/8/8/3Qr3/8/8/4K3 w - - 0 1").unwrap();
        let moves = Vec::from(board.moves());
        let my_occ = board.state.occupied[0];

        let q_sq =
            Square((board.state.pieces[PieceType::Queen as usize] & my_occ).trailing_zeros() as u8);
        let q_moves = moves.iter().filter(|m| m.first() == q_sq);

        assert2::assert!(q_moves.count() == 2);
    }
}
