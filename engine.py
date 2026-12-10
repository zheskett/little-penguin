import torch
from chess import Board, Move

from network import ChessNet
from translation import board_to_tensor


def get_move(board: Board, network: ChessNet, device: torch.device) -> Move:
    legal_moves = board.legal_moves
    count = legal_moves.count()
    if count == 0:
        return Move.null()

    batch_tensor = torch.empty(count, 12, 8, 8, dtype=torch.float32)
    draw_mask: list[int] = []
    legal_move_list = list(legal_moves)
    for i, move in enumerate(legal_move_list):
        board.push(move)

        # Short circuits at check to avoid overcalculation
        if board.is_check() and board.is_checkmate():
            board.pop()
            return move

        if _is_draw(move, board):
            draw_mask.append(i)

        board_tensor = board_to_tensor(board)
        if not board.turn:
            # Swap colors, then flip board
            board_tensor = board_tensor.roll(6, dims=0).flip(1)

        batch_tensor[i] = board_tensor
        board.pop()

    with torch.inference_mode():
        res_tensor = network(batch_tensor.to(device))

    if len(draw_mask) > 0:
        res_tensor[draw_mask] = 0.0

    min_pos = int(torch.argmin(res_tensor).item())
    best_move = legal_move_list[min_pos]

    return best_move


def _is_draw(move: Move, board: Board):
    return (
        board.is_stalemate()
        or board.is_insufficient_material()
        or board.can_claim_fifty_moves()
        or board.can_claim_threefold_repetition()
    )
