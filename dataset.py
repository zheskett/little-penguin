import os
from pathlib import Path
from typing import override

import chess
import h5py
import numpy as np
from datasets import load_dataset
from torch.utils.data import Dataset, Sampler
from tqdm import tqdm

import config as C
from translation import *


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

        board_tensor = torch.from_numpy(self.h5file["board"][idxs])  # pyright: ignore
        win_vector_tensor = torch.from_numpy(self.h5file["win_vector"][idxs])  # pyright: ignore

        return board_tensor, win_vector_tensor

    def __len__(self):
        return self.length


class ChunkBatchSampler(Sampler):
    def __init__(
        self,
        dataset,
        batch_size: int = C.DATASET_BATCH_SIZE,
        shuffle: bool = False,
        use_range: list[int] | None = None,
    ) -> None:
        super().__init__()
        self.dataset = dataset
        self.shuffle = shuffle
        self.batch_size = batch_size
        self.num_elms = len(self.dataset)

        total_batches = (len(self.dataset) + self.batch_size - 1) // self.batch_size
        if use_range is None:
            self.use_range = list(range(total_batches))
        else:
            self.use_range = use_range

        self.num_batches = len(self.use_range)

    @override
    def __iter__(self):
        perm = (
            torch.randperm(self.num_batches).tolist()
            if self.shuffle
            else range(self.num_batches)
        )
        iter_list = [self.use_range[i] for i in perm]

        for idx in iter_list:
            s = int(idx) * self.batch_size
            yield slice(s, min(s + self.batch_size, self.num_elms))

    def __len__(self):
        return self.num_batches


def _generate_dataset():
    raw = (
        load_dataset("mateuszgrzyb/lichess-stockfish-normalized", split="train")
        .select(range(C.MAX_DATASET_SIZE))
        .shuffle(seed=67)
        .flatten_indices(num_proc=7)
        .batch(C.DATASET_BATCH_SIZE, drop_last_batch=True)
    )

    os.makedirs(C.DATASET_OUTPUT_DIR, exist_ok=True)
    filepath = os.path.join(C.DATASET_OUTPUT_DIR, C.DATASET_OUTPUT_NAME)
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

            raw_boards = [chess.Board(fen) for fen in fens]
            vectors = np.fromiter(
                map(to_win_vector, cps, mates, (b.turn for b in raw_boards)),
                dtype=np.float32,
                count=count,
            )
            boards = [auto_swap_board(b) for b in raw_boards]
            board_short_tensors = np.fromiter(
                map(board_to_np, boards), dtype=(np.uint8, (12, 8, 8)), count=count
            )

            board_set.resize(board_set.shape[0] + count, axis=0)
            board_set[-count:] = board_short_tensors
            win_vector_set.resize(win_vector_set.shape[0] + count, axis=0)
            win_vector_set[-count:] = vectors


if __name__ == "__main__":
    _generate_dataset()
