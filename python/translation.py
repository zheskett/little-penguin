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
        return np.float32(1.0 if mate > 0 else 0.0)

    cp = (cp or 0) * (1 if turn else -1)
    cp = max(-10000, min(10000, cp))
    # https://lichess.org/page/accuracy
    return np.float32(1.0 / (1.0 + math.exp(-0.00368208 * cp)))


def to_flags(board: Board) -> np.ndarray:
    flag_list = [0]
    flag_list[0] = (
        flag_list[0] if not board.has_queenside_castling_rights(chess.WHITE) else 1
    )
    flag_list[0] = (
        flag_list[0]
        if not board.has_kingside_castling_rights(chess.WHITE)
        else flag_list[0] | (1 << 1)
    )
    flag_list[0] = (
        flag_list[0]
        if not board.has_queenside_castling_rights(chess.BLACK)
        else flag_list[0] | (1 << 2)
    )
    flag_list[0] = (
        flag_list[0]
        if not board.has_kingside_castling_rights(chess.BLACK)
        else flag_list[0] | (1 << 3)
    )
    flag_list.append(int(board.ep_square if board.ep_square is not None else 64))
    return np.array(flag_list, dtype=np.uint8)


def from_flags(flags: torch.Tensor) -> torch.Tensor:
    ret = torch.zeros(flags.shape[0], 2, 8, 8, dtype=torch.uint8)
    castling = flags[:, 0].long()
    has_wqs = (castling & 1 != 0).nonzero().squeeze(1)
    has_wks = (castling & 2 != 0).nonzero().squeeze(1)
    has_bqs = (castling & 4 != 0).nonzero().squeeze(1)
    has_bks = (castling & 8 != 0).nonzero().squeeze(1)
    ret[has_wqs, 0, 0, 0] = 1
    ret[has_wks, 0, 0, 7] = 1
    ret[has_bqs, 0, 7, 0] = 1
    ret[has_bks, 0, 7, 7] = 1

    ep = flags[:, 1].long()
    has_ep = (ep != 64).nonzero().squeeze(1)
    sqs = ep[has_ep]
    ret[has_ep, 1, sqs // 8, sqs % 8] = 1

    return ret


def to_policy_idx(move: Move) -> np.uint16:
    plane = _get_move_dir(move)
    if move.promotion != None and move.promotion != chess.QUEEN:
        shift = 0
        if plane == 35:
            shift = -1
        elif plane == 28:
            shift = 1
        plane = 64 + (int(move.promotion) - 2) * 3 + (shift + 1)

    return np.uint16(plane * 64 + int(move.from_square))


def _get_move_dir(move: Move) -> int:
    file = chess.square_file(move.from_square)
    rank = chess.square_rank(move.from_square)
    to_file = chess.square_file(move.to_square)
    to_rank = chess.square_rank(move.to_square)
    dir = (to_file - file, to_rank - rank)
    # North
    if dir[1] > 0 and dir[0] == 0:
        return (dir[1] - 1) + (7 * 0)
    # East
    if dir[0] > 0 and dir[1] == 0:
        return (dir[0] - 1) + (7 * 1)
    # South
    if dir[1] < 0 and dir[0] == 0:
        return (abs(dir[1]) - 1) + (7 * 2)
    # West
    if dir[0] < 0 and dir[1] == 0:
        return (abs(dir[0]) - 1) + (7 * 3)
    # NorthEast
    if dir[0] > 0 and dir[1] > 0 and dir[0] == dir[1]:
        return dir[1] - 1 + (7 * 4)
    # NorthWest
    if dir[0] < 0 and dir[1] > 0 and -dir[0] == dir[1]:
        return dir[1] - 1 + (7 * 5)
    # SouthEast
    if dir[0] > 0 and dir[1] < 0 and dir[0] == -dir[1]:
        return abs(dir[1]) - 1 + (7 * 6)
    # SouthWest
    if dir[0] < 0 and dir[1] < 0 and dir[0] == dir[1]:
        return abs(dir[1]) - 1 + (7 * 7)

    if dir[0] == 1 and dir[1] == 2:
        return 56
    if dir[0] == 2 and dir[1] == 1:
        return 57
    if dir[0] == 2 and dir[1] == -1:
        return 58
    if dir[0] == 1 and dir[1] == -2:
        return 59
    if dir[0] == -1 and dir[1] == -2:
        return 60
    if dir[0] == -2 and dir[1] == -1:
        return 61
    if dir[0] == -2 and dir[1] == 1:
        return 62
    if dir[0] == -1 and dir[1] == 2:
        return 63

    assert False, "Unreachable"


def mirror_move(move: Move):
    return Move(
        chess.square_mirror(move.from_square),
        chess.square_mirror(move.to_square),
        promotion=move.promotion,
    )
