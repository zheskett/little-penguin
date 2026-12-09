import os
from pathlib import Path
from typing import override

import chess
import h5py
import numpy as np
from datasets import load_dataset
from torch.utils.data import Dataset, Sampler
from tqdm import tqdm

from translation import *

OUTPUT_DIR = "data"
OUTPUT_NAME = "dataset.h5"

BATCH_SIZE = 4096
MAX_ITEMS = 4096 * 4096


class PositionSet(Dataset[tuple[torch.Tensor, torch.Tensor]]):
    def __init__(self, filepath: Path) -> None:
        super().__init__()

        self.filepath = filepath
        self.h5file = None

        with h5py.File(filepath, "r") as f:
            self.length = f["board"].shape[0]  # pyright: ignore

    def _open_file(self):
        self.h5file = h5py.File(self.filepath, "r")

    @override
    def __getitem__(self, idxs):
        if self.h5file is None:
            self._open_file()

        board_tensor = torch.from_numpy(self.h5file["board"][idxs]).to(torch.float32)  # pyright: ignore
        win_vector_tensor = torch.from_numpy(self.h5file["win_vector"][idxs])  # pyright: ignore

        return board_tensor, win_vector_tensor

    def __len__(self):
        return self.length


class ChunkBatchSampler(Sampler):
    def __init__(
        self, dataset, batch_size: int = BATCH_SIZE, shuffle: bool = False
    ) -> None:
        super().__init__()
        self.dataset = dataset
        self.shuffle = shuffle
        self.batch_size = batch_size

    @override
    def __iter__(self):
        batches = len(self)
        num_elms = len(self.dataset)

        iter_list = torch.randperm(batches).tolist() if self.shuffle else range(batches)
        for idx in iter_list:
            s = int(idx) * self.batch_size
            yield slice(s, min(s + self.batch_size, num_elms))

    def __len__(self):
        return (len(self.dataset) + self.batch_size - 1) // self.batch_size


def generate_dataset():
    raw = (
        load_dataset("mateuszgrzyb/lichess-stockfish-normalized", split="train")
        .select(range(MAX_ITEMS))
        .shuffle(seed=67)
        .flatten_indices()
        .batch(BATCH_SIZE, drop_last_batch=True)
    )

    os.makedirs(OUTPUT_DIR, exist_ok=True)
    filepath = os.path.join(OUTPUT_DIR, OUTPUT_NAME)
    with h5py.File(filepath, "w") as f:
        board_set = f.create_dataset(
            "board",
            (0, 12, 8, 8),
            np.uint8,
            maxshape=(None, 12, 8, 8),
            chunks=(4096, 12, 8, 8),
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
            board_short_tensors = np.fromiter(
                map(board_to_np, boards), dtype=(np.uint8, (12, 8, 8)), count=count
            )

            board_set.resize(board_set.shape[0] + count, axis=0)
            board_set[-count:] = board_short_tensors
            win_vector_set.resize(win_vector_set.shape[0] + count, axis=0)
            win_vector_set[-count:] = vectors


if __name__ == "__main__":
    generate_dataset()
