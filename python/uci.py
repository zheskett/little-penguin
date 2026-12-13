# Largely inspired by https://github.com/thefcraft/torchchess-elo800

import os
import sys

import config as C
import torch
from chess import Board
from engine import get_move
from network import ChessNet
from util import get_device_name


def send_uci(s: str):
    sys.stdout.write(f"{s}\n")
    sys.stdout.flush()
    if C.LOG:
        with open("log.txt", "a") as f:
            f.write(f"{s}\n")
            f.flush()


def position_cmd(tokens: list[str], board: Board):
    board.reset()
    if len(tokens) == 0:
        return

    offset = 0

    if tokens[0] == "startpos":
        offset = 1
    elif tokens[0] == "fen":
        fen = " ".join(tokens[1:7])
        board.set_fen(fen)
        offset = 7

    if offset >= len(tokens):
        return

    if tokens[offset] == "moves":
        for i in range(offset + 1, len(tokens)):
            board.push_uci(tokens[i])

    if board.can_claim_draw():
        board.clear_stack()

    return board


# Largely adapted from https://github.com/thefcraft/torchchess-elo800
def uci_loop():
    device = torch.device(get_device_name())
    network = ChessNet().to(device)
    base_dir = os.path.dirname(os.path.abspath(__file__))
    network_path = os.path.join(base_dir, C.NETWORK_OUTPUT_DIR, C.NETWORK_OUTPUT_NAME)
    network.load_state_dict(
        torch.load(network_path, map_location=device, weights_only=True)
    )
    network.eval()
    board = Board()

    while True:
        try:
            tokens = sys.stdin.readline().strip().split()
            if len(tokens) == 0:
                continue

            cmd = tokens[0]
            tokens = tokens[1:]

            if cmd == "uci":
                send_uci("id name little penguin")
                send_uci("id author zachary heskett")
                send_uci("uciok")

            elif cmd == "quit":
                return
            elif cmd == "isready":
                send_uci("readyok")
            elif cmd == "ucinewgame":
                board.reset()
            elif cmd == "position":
                position_cmd(tokens, board)
            elif cmd == "go":
                send_uci(f"bestmove {get_move(board, network, device, C.DEPTH).uci()}")
        except Exception as e:  # noqa: BLE001
            with open("error_log.txt", "a") as f:
                f.write(f"{e.with_traceback(None)}\n")
                f.flush()


if __name__ == "__main__":
    uci_loop()
