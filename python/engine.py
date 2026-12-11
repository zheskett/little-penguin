import math

import torch
from chess import Board, Move

import config as C
from network import ChessNet
from translation import board_to_tensor
from util import auto_inv


def get_move(
    board: Board, network: ChessNet, device: torch.device, depth: int = 1
) -> Move:
    legal_moves = board.legal_moves

    alpha = -math.inf
    beta = math.inf
    best_move = Move.null()
    best_val = -math.inf

    for move in legal_moves:
        board.push(move)

        val = mini_max(board, network, device, depth - 1, False, alpha, beta)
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
    maximize: bool = False,
    alpha: float = -math.inf,
    beta: float = math.inf,
) -> float:
    if board.is_checkmate():
        return auto_inv(-C.MATE_VALUE, not maximize)

    if is_draw(board):
        return 0.0

    # Should only happen on 1-ply
    if depth == 0:
        return auto_inv(single_heuristic(board, network, device), not maximize)

    if depth == 1:
        return auto_inv(batch_heuristic(board, network, device), maximize)

    best_val = auto_inv(math.inf, maximize)
    legal_moves = board.legal_moves
    for move in legal_moves:
        board.push(move)

        val = mini_max(board, network, device, depth - 1, not maximize, alpha, beta)
        best_val = max(best_val, val) if maximize else min(best_val, val)
        if maximize:
            alpha = max(alpha, best_val)
        else:
            beta = min(beta, best_val)

        board.pop()

        if beta <= alpha:
            break

    return best_val


def single_heuristic(board: Board, network: ChessNet, device: torch.device) -> float:
    if board.is_checkmate():
        return -C.MATE_VALUE

    if is_draw(board):
        return 0.0

    board_tensor = board_to_tensor(board, board.turn)

    with torch.inference_mode():
        heuristic = network(board_tensor.unsqueeze(0).to(device))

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
            return -C.MATE_VALUE

        if is_draw(board):
            draw_mask.append(i)

        board_tensor = board_to_tensor(board, board.turn)

        batch_tensor[i] = board_tensor
        board.pop()

    with torch.inference_mode():
        res_tensor = network(batch_tensor.to(device))
        if len(draw_mask) > 0:
            res_tensor[draw_mask] = 0.0

    return torch.min(res_tensor).item()


def is_draw(board: Board):
    return (
        board.is_stalemate()
        or board.is_insufficient_material()
        or board.is_fifty_moves()
        or board.is_repetition(2)
    )
