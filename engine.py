import math

import torch
from chess import Board, Move

from network import ChessNet
from translation import board_to_tensor
from util import auto_inv


def get_move(
    board: Board, network: ChessNet, device: torch.device, depth: int = 1
) -> Move:
    legal_moves = board.legal_moves
    count = legal_moves.count()
    if count == 0:
        return Move.null()

    alpha = -math.inf
    beta = math.inf
    best_move = Move.null()

    for move in legal_moves:
        best_val = -math.inf
        board.push(move)

        val = mini_max(board, network, device, depth - 1, True, alpha, beta)
        if val > best_val:
            best_val = val
            best_move = move

        alpha = max(alpha, best_val)
        board.pop()

    return best_move


def mini_max(
    board: Board,
    network: ChessNet,
    device: torch.device,
    depth: int = 1,
    maximize: bool = True,
    alpha: float = -math.inf,
    beta: float = math.inf,
) -> float:
    # Should only happen on 1-ply
    if depth == 0:
        return auto_inv(single_heuristic(board, network, device), maximize)

    if depth == 1:
        return auto_inv(batch_heuristic(board, network, device), maximize)

    return 0.0


def single_heuristic(board: Board, network: ChessNet, device: torch.device) -> float:
    if board.is_checkmate():
        return -1.0

    if _is_draw(board):
        return 0.0

    board_tensor = board_to_tensor(board, board.turn)

    with torch.inference_mode():
        heuristic = network(board_tensor.to(device))

    return heuristic.item()


def batch_heuristic(board: Board, network: ChessNet, device: torch.device) -> float:

    legal_moves = board.legal_moves
    count = legal_moves.count()
    batch_tensor = torch.empty(count, 12, 8, 8, dtype=torch.float32)
    draw_mask: list[int] = []
    for i, move in enumerate(legal_moves):
        board.push(move)

        if board.is_checkmate():
            board.pop()
            return -1.0

        if _is_draw(board):
            draw_mask.append(i)

        board_tensor = board_to_tensor(board, board.turn)

        batch_tensor[i] = board_tensor
        board.pop()

    with torch.inference_mode():
        res_tensor = network(batch_tensor.to(device))

    if len(draw_mask) > 0:
        res_tensor[draw_mask] = 0.0

    return torch.min(res_tensor).item()


def _is_draw(board: Board):
    return (
        board.is_stalemate()
        or board.is_insufficient_material()
        or board.can_claim_fifty_moves()
        or board.can_claim_threefold_repetition()
    )
