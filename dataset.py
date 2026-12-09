import os
from pathlib import Path

import chess
import h5py
import numpy as np
from datasets import load_dataset
from torch.utils.data import Dataset
from tqdm import tqdm

from translation import *

OUTPUT_DIR = "data"
OUTPUT_NAME = "dataset.h5"


BATCH_SIZE = 4096
MAX_ITEMS = 4096 * 4096


def generate_dataset():
    raw = (
        load_dataset("mateuszgrzyb/lichess-stockfish-normalized", split="train")
        .select(range(MAX_ITEMS))
        .batch(BATCH_SIZE, drop_last_batch=True)
    )

    os.makedirs(OUTPUT_DIR, exist_ok=True)
    filepath = os.path.join(OUTPUT_DIR, OUTPUT_NAME)
    with h5py.File(filepath, "w") as f:
        board_set = f.create_dataset(
            "board",
            (0, 12),
            np.uint64,
            maxshape=(None, 12),
            chunks=(4096, 12),
            compression="lzf",
        )
        win_vector_set = f.create_dataset(
            "win_vector",
            (0,),
            np.float32,
            maxshape=(None,),
            chunks=(4096,),
            compression="lzf",
        )

        prog_bar = tqdm(raw, desc="Writing Batches", leave=True, colour="yellow")
        for i, batch in enumerate(prog_bar):
            assert isinstance(batch, dict)
            fens: list[str] = batch.get("fen") or []
            cps: list[int | None] = batch.get("cp") or []
            mates: list[int | None] = batch.get("mate") or []
            count = len(fens)

            boards = [auto_swap_board(chess.Board(fen)) for fen in fens]
            vectors = np.fromiter(
                map(to_win_vector, cps, mates, (b.turn for b in boards)),
                dtype=np.float32,
                count=count,
            )
            bit_boards = np.fromiter(
                map(board_to_bitboards, boards), dtype=(np.uint64, 12), count=count
            )

            board_set.resize(board_set.shape[0] + count, axis=0)
            board_set[-count:] = bit_boards
            win_vector_set.resize(win_vector_set.shape[0] + count, axis=0)
            win_vector_set[-count:] = vectors


class PositionSet(Dataset[torch.Tensor]):
    def __init__(self, filepath: Path) -> None:
        super().__init__()

        self.filepath = filepath
        self.h5file = None

        with h5py.File(filepath, "r") as f:
            self.length = f["board"].shape[0]  # pyright: ignore

    def open_file(self):
        self.h5file = h5py.File(self.filepath, "r")
        self.board_set = self.h5file["board"]
        self.win_vector_set = self.h5file["win_vector"]


if __name__ == "__main__":
    generate_dataset()
