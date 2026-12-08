import chess
import torch
from chess import Board


def board_to_tensor(board: Board) -> torch.Tensor:
    """Assumes board is oriented the way the model expects it to be (white's turn)"""

    x = torch.zeros(12, 8, 8, dtype=torch.float32)
    for sq, p in board.piece_map().items():
        channel = (p.piece_type - 1) + ((not p.color) * 6)
        x[channel, chess.square_rank(sq), chess.square_file(sq)] = 1.0

    return x
