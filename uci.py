import sys

from chess import Board


def send_uci(s: str):
    sys.stdout.write(f"{s}\n")
    sys.stdout.flush()


def uci_loop():
    board = Board()

    while True:
        tokens = sys.stdin.readline().strip().split()
        if len(tokens) == 0:
            continue

        cmd = tokens[0]
        tokens = tokens[1:]

        if tokens[0] == "uci":
            send_uci("id name Little Penguin")
            send_uci("id author Zachary Heskett")
            send_uci("uciok")

        elif cmd == "quit":
            return
        elif cmd == "isready":
            send_uci("readyok")
        elif cmd == "ucinewgame":
            board.reset()
