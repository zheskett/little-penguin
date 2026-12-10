import chess
import torch
from chess import Board, Move

from network import ChessNet
from translation import auto_swap_board, board_to_tensor


def get_move(board: Board, network: ChessNet, device: torch.device) -> Move:
    was_black = not board.turn
    auto_swap_board(board)
    legal_moves = board.legal_moves
    count = legal_moves.count()
    if count == 0:
        return Move.null()

    batch_tensor = torch.empty(count, 12, 8, 8, device=device, dtype=torch.float32)
    legal_move_list = list(legal_moves)
    draw_mask = torch.zeros(count, dtype=torch.bool, device=device)
    for i, move in enumerate(legal_move_list):
        board.push(move)
        if board.is_checkmate():
            board.pop()
            if was_black:
                return Move(
                    chess.square_mirror(move.from_square),
                    chess.square_mirror(move.to_square),
                    promotion=move.promotion,
                )
            return move

        if (
            board.is_stalemate()
            or board.is_insufficient_material()
            or board.can_claim_threefold_repetition()
            or board.can_claim_fifty_moves()
        ):
            draw_mask[i] = True

        # Need to mirror again to be one white side
        batch_tensor[i] = board_to_tensor(board.mirror()).to(device)
        board.pop()

    with torch.no_grad():
        res_tensor = network(batch_tensor)

    res_tensor[draw_mask] = 0.0
    min_pos = int(torch.argmin(res_tensor).item())
    best_move = legal_move_list[min_pos]

    if was_black:
        return Move(
            chess.square_mirror(best_move.from_square),
            chess.square_mirror(best_move.to_square),
            promotion=best_move.promotion,
        )
    return best_move
