import math

import chess
import numpy as np
import torch
from chess import Board


def auto_swap_board(board: Board) -> Board:
    if not board.turn:
        board.apply_mirror()

    return board


def board_to_tensor(board: Board) -> torch.Tensor:
    """Assumes board is oriented the way the model expects it to be (white's turn)"""

    x = torch.zeros(12, 8, 8, dtype=torch.float32)
    for sq, p in board.piece_map().items():
        channel = (p.piece_type - 1) + ((not p.color) * 6)
        x[channel, chess.square_rank(sq), chess.square_file(sq)] = 1.0

    return x


def board_to_bitboards(board: chess.Board) -> tuple[int, ...]:
    return (
        board.pawns & board.occupied_co[chess.WHITE],
        board.knights & board.occupied_co[chess.WHITE],
        board.bishops & board.occupied_co[chess.WHITE],
        board.rooks & board.occupied_co[chess.WHITE],
        board.queens & board.occupied_co[chess.WHITE],
        board.kings & board.occupied_co[chess.WHITE],
        board.pawns & board.occupied_co[chess.BLACK],
        board.knights & board.occupied_co[chess.BLACK],
        board.bishops & board.occupied_co[chess.BLACK],
        board.rooks & board.occupied_co[chess.BLACK],
        board.queens & board.occupied_co[chess.BLACK],
        board.kings & board.occupied_co[chess.BLACK],
    )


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
