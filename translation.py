import math

import chess
import numpy as np
import torch
from chess import WHITE, Board, Color, Move


def auto_swap_board(board: Board) -> Board:
    if not board.turn:
        board.apply_mirror()

    return board


def board_to_tensor(board: Board, turn: Color) -> torch.Tensor:
    """Re-orients to be from white's perspective always"""

    x = torch.zeros(12, 8, 8, dtype=torch.float32)
    for sq, p in board.piece_map().items():
        channel = (p.piece_type - 1) + ((p.color != turn) * 6)
        x[channel, chess.square_rank(sq), chess.square_file(sq)] = 1.0

    return x if turn else x.flip(1)


def board_to_np(board: Board) -> np.ndarray:
    return board_to_tensor(board, WHITE).to(torch.uint8).numpy()


def to_win_vector(
    cp: int | None, mate: int | None, turn: chess.Color = chess.WHITE
) -> np.float32:
    if mate is not None:
        mate = mate * (1 if turn else -1)
        return np.sign(mate, dtype=np.float32)

    cp = (cp or 0) * (1 if turn else -1)
    cp = max(-10000, min(10000, cp))
    # https://lichess.org/page/accuracy
    return np.float32(2.0 / (1.0 + math.exp(-0.00368208 * cp)) - 1.0)


def mirror_move(move: Move):
    return Move(
        chess.square_mirror(move.from_square),
        chess.square_mirror(move.to_square),
        promotion=move.promotion,
    )
