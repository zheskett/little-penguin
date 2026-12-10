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
    for i, move in enumerate(legal_move_list):
        board.push(move)
        # Need to mirror again to be one white side
        batch_tensor[i] = board_to_tensor(board.mirror()).to(device)
        board.pop()

    with torch.no_grad():
        res_tensor = network(batch_tensor)

    min_pos = int(torch.argmin(res_tensor).item())
    best_move = legal_move_list[min_pos]

    if was_black:
        return Move(
            chess.square_mirror(best_move.from_square),
            chess.square_mirror(best_move.to_square),
            promotion=best_move.promotion,
        )
    return best_move
