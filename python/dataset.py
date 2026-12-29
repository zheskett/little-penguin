import os
import random
import zlib
from itertools import batched, groupby
from pathlib import Path
from typing import override

import chess
import config as C
import h5py
import numpy as np
from datasets import load_dataset
from torch.utils.data import Dataset, Sampler
from tqdm import tqdm
from translation import *


class PositionSet(Dataset[tuple[torch.Tensor, torch.Tensor, torch.Tensor]]):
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

        part_board_tensor = torch.from_numpy(self.h5file["board"][idxs])  # pyright: ignore
        flags_tensor = torch.from_numpy(self.h5file["flags"][idxs])  # pyright: ignore
        full_board_tensor = torch.cat(
            [part_board_tensor, from_flags(flags_tensor)], dim=1
        )
        win_vectors_tensor = torch.from_numpy(self.h5file["win_vectors"][idxs])  # pyright: ignore
        moves_tensor = torch.from_numpy(self.h5file["moves"][idxs])  # pyright: ignore

        return full_board_tensor, win_vectors_tensor, moves_tensor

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
    random.seed(67)
    raw = load_dataset(
        "Lichess/chess-position-evaluations", split="train", streaming=True
    ).filter(
        lambda x: zlib.crc32(x["fen"].encode()) % C.DATASET_CUT == 0,
        with_indices=False,
        batched=False,
    )
    groups = (list(g) for _, g in groupby(raw, key=lambda x: x["fen"]))
    groups = _shuffled(groups, C.DATASET_BATCH_SIZE * C.SHUFFLE_BATCHES)

    os.makedirs(C.DATASET_OUTPUT_DIR, exist_ok=True)
    filepath = os.path.join(C.DATASET_OUTPUT_DIR, C.DATASET_OUTPUT_NAME)
    with h5py.File(filepath, "w") as f:
        board_set = f.create_dataset(
            "board",
            (0, 12, 8, 8),
            np.uint8,
            maxshape=(None, 12, 8, 8),
            chunks=(C.DATASET_BATCH_SIZE, 12, 8, 8),
            compression="lzf",
        )
        flags_set = f.create_dataset(
            "flags",
            (0, 2),
            np.uint8,
            maxshape=(None, 2),
            chunks=(C.DATASET_BATCH_SIZE, 2),
            compression="lzf",
        )
        win_vector_set = f.create_dataset(
            "win_vectors",
            (0, C.MAX_FENS),
            np.float32,
            maxshape=(None, C.MAX_FENS),
            chunks=(C.DATASET_BATCH_SIZE, C.MAX_FENS),
            compression="lzf",
        )
        move_set = f.create_dataset(
            "moves",
            (0, C.MAX_FENS),
            np.uint16,
            maxshape=(None, C.MAX_FENS),
            chunks=(C.DATASET_BATCH_SIZE, C.MAX_FENS),
            compression="lzf",
        )

        prog_bar = tqdm(
            batched(groups, C.DATASET_BATCH_SIZE),
            desc="Writing Batches",
            leave=True,
            colour="yellow",
        )
        for i, batch in enumerate(prog_bar):
            final_boards = []
            final_vectors = []
            final_moves = []
            final_flags = []
            for row in batch:
                assert (
                    isinstance(row, list) and len(row) > 0 and isinstance(row[0], dict)
                )
                fen: str = row[0]["fen"]
                board = chess.Board(fen)
                deepest = max(row, key=lambda x: x["depth"])
                options = (
                    list(g)
                    for _, g in groupby(
                        filter(
                            lambda x: x["depth"] >= deepest["depth"] - C.DEPTH_LEEWAY,
                            row,
                        ),
                        key=lambda x: x["depth"],
                    )
                )

                best_opt = max(
                    options, key=lambda x: (min(len(x), C.MAX_FENS), x[0]["depth"])
                )
                row = sorted(
                    best_opt,
                    key=lambda x: to_win_vector(x["cp"], x["mate"], board.turn),
                    reverse=True,
                )
                try:
                    parsed = [board.parse_uci(v["line"].split(" ")[0]) for v in row]
                except ValueError:
                    continue
                vectors = np.full(C.MAX_FENS, -1.0, dtype=np.float32)
                moves = np.zeros(C.MAX_FENS, dtype=np.uint16)

                # Need to de-dup lines, only pick best line
                made: set[np.uint16] = set()
                sub = 0
                for i, (v, move) in enumerate(zip(row, parsed)):
                    if i - sub >= C.MAX_FENS:
                        break

                    move = move if board.turn else mirror_move(move)
                    idx = to_policy_idx(move)
                    if idx in made:
                        sub += 1
                        continue

                    made.add(idx)
                    vectors[i - sub] = to_win_vector(v["cp"], v["mate"], board.turn)
                    moves[i - sub] = idx

                board_tensor = board_to_np(auto_swap_board(board))
                # Applied after swap
                flags = to_flags(board)

                final_boards.append(board_tensor)
                final_vectors.append(vectors)
                final_moves.append(moves)
                final_flags.append(flags)

            count = len(final_boards)
            board_set.resize(board_set.shape[0] + count, axis=0)
            board_set[-count:] = final_boards
            flags_set.resize(flags_set.shape[0] + count, axis=0)
            flags_set[-count:] = final_flags
            win_vector_set.resize(win_vector_set.shape[0] + count, axis=0)
            win_vector_set[-count:] = final_vectors
            move_set.resize(move_set.shape[0] + count, axis=0)
            move_set[-count:] = final_moves


def _shuffled(items, size):
    for block in batched(items, size):
        block = list(block)
        random.shuffle(block)
        yield from block


if __name__ == "__main__":
    _generate_dataset()
