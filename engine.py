import chess
import torch
from chess import Board, Move

from network import ChessNet
from translation import board_to_tensor, mirror_move


def get_move(board: Board, network: ChessNet, device: torch.device) -> Move:
    mirrored = not board.turn
    work_board = board.mirror() if mirrored else board
    legal_moves = work_board.legal_moves
    count = legal_moves.count()
    if count == 0:
        return Move.null()

    batch_tensor = torch.empty(count, 12, 8, 8, device=device, dtype=torch.float32)
    legal_move_list = list(legal_moves)
    draw_mask = torch.zeros(count, dtype=torch.bool, device=device)
    for i, move in enumerate(legal_move_list):
        work_board.push(move)

        if work_board.is_checkmate():
            work_board.pop()
            if mirrored:
                return mirror_move(move)
            return move

        if _is_draw(move, work_board, board, mirrored):
            draw_mask[i] = True

        # Need to mirror again to be on white side
        batch_tensor[i] = board_to_tensor(work_board.mirror()).to(device)
        work_board.pop()

    with torch.no_grad():
        res_tensor = network(batch_tensor)

    res_tensor[draw_mask] = 0.0
    min_pos = int(torch.argmin(res_tensor).item())
    best_move = legal_move_list[min_pos]

    if mirrored:
        return mirror_move(best_move)
    return best_move


def _is_draw(move: Move, work_board: Board, orig_board: Board, mirrored: bool):
    is_draw = (
        work_board.is_stalemate()
        or work_board.is_insufficient_material()
        or work_board.can_claim_fifty_moves()
    )
    if not is_draw:
        # Need to test on original board instead of mirrored board to repetitions
        if mirrored:
            orig_move = Move(
                chess.square_mirror(move.from_square),
                chess.square_mirror(move.to_square),
                promotion=move.promotion,
            )
            orig_board.push(orig_move)
            is_draw = orig_board.can_claim_threefold_repetition()
            orig_board.pop()
        else:
            is_draw = work_board.can_claim_threefold_repetition()

    return is_draw
