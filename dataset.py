import math

import numpy as np
from datasets import load_dataset

MAX_ITEMS = 4096


def to_win_vector(cp: int | None, mate: int | None) -> np.float32:
    if mate is not None:
        return np.sign(mate, dtype=np.float32)

    cp = max(-10000, min(10000, int(cp or 0)))
    # https://lichess.org/page/accuracy
    return np.float32(2.0 / (1.0 + math.exp(-0.00368208 * cp)) - 1.0)


def generate_dataset():
    raw = load_dataset("mateuszgrzyb/lichess-stockfish-normalized", split="train")

    for i in raw.take(MAX_ITEMS).iter(4096):
        print(i)


if __name__ == "__main__":
    generate_dataset()
