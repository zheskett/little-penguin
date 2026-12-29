import os
from pathlib import Path

import config as C
import rich
import torch
from dataset import ChunkBatchSampler, PositionSet
from network import ChessNet
from torch import nn
from torch.utils.data import DataLoader
from tqdm import tqdm
from util import get_device_name


def train_start():
    device = torch.device(get_device_name())
    rich.print(f"Using device: [cyan]{device.type}[/cyan]")
    on_cuda = device.type == "cuda"
    network = ChessNet().to(device)

    pos_set = PositionSet(
        Path(os.path.join(C.DATASET_OUTPUT_DIR, C.DATASET_OUTPUT_NAME))
    )

    num_batches = (len(pos_set) + C.DATASET_BATCH_SIZE - 1) // C.DATASET_BATCH_SIZE
    num_t_batches = int((1.0 - C.VALIDATION_SPLIT) * num_batches)

    random_chunk_perm = torch.randperm(num_batches).tolist()
    t_chunks = random_chunk_perm[:num_t_batches]
    v_chunks = random_chunk_perm[num_t_batches:]

    t_loader = DataLoader(
        pos_set,
        sampler=ChunkBatchSampler(pos_set, shuffle=True, use_range=t_chunks),
        pin_memory=on_cuda,
        num_workers=4,
        persistent_workers=True,
        batch_size=None,
    )
    v_loader = DataLoader(
        pos_set,
        sampler=ChunkBatchSampler(pos_set, shuffle=False, use_range=v_chunks),
        pin_memory=on_cuda,
        num_workers=4,
        persistent_workers=True,
        batch_size=None,
    )

    train_loop(network, t_loader, v_loader, device)


def train_loop(
    network: ChessNet, t_loader: DataLoader, v_loader: DataLoader, device: torch.device
):
    on_cuda = device.type == "cuda"
    lr = C.LEARNING_RATE
    opt = torch.optim.Adam(network.parameters(), lr=lr)
    scheduler = torch.optim.lr_scheduler.ReduceLROnPlateau(opt, patience=5, factor=0.5)
    best_loss = float("inf")
    network_path = os.path.join(C.NETWORK_OUTPUT_DIR, C.NETWORK_OUTPUT_NAME)
    epoch_bar = tqdm(
        range(C.EPOCHS),
        desc="Training Network",
        leave=True,
        colour="cyan",
    )

    for epoch in epoch_bar:
        network.train()
        t_loss = 0.0
        for batch in tqdm(
            t_loader,
            desc=f"Epoch {epoch + 1} of {C.EPOCHS}",
            leave=False,
            colour="red",
        ):
            board_tensor, win_vector_tensor, _ = batch
            board_tensor = board_tensor.to(device, non_blocking=on_cuda).to(
                torch.float32
            )
            win_vector_tensor = win_vector_tensor.to(device, non_blocking=on_cuda)

            opt.zero_grad()
            with torch.autocast(device.type, dtype=torch.bfloat16, enabled=on_cuda):
                pred = network(board_tensor)
            loss = loss_fn(pred.float(), win_vector_tensor)
            loss.backward()
            opt.step()

            t_loss += loss.item()

        t_loss /= len(t_loader)

        v_loss = 0.0
        network.eval()
        with torch.no_grad():
            for batch in tqdm(v_loader, desc="Validation", leave=False, colour="green"):
                board_tensor, win_vector_tensor, _ = batch
                board_tensor = board_tensor.to(device, non_blocking=on_cuda).to(
                    torch.float32
                )
                win_vector_tensor = win_vector_tensor.to(device, non_blocking=on_cuda)
                with torch.autocast(device.type, dtype=torch.bfloat16, enabled=on_cuda):
                    pred = network(board_tensor)

                v_loss += loss_fn(pred.float(), win_vector_tensor).item()

        v_loss /= len(v_loader)

        if v_loss < best_loss:
            best_loss = v_loss
            os.makedirs(C.NETWORK_OUTPUT_DIR, exist_ok=True)
            torch.save(network.state_dict(), network_path)

        scheduler.step(v_loss)
        epoch_bar.set_postfix(
            best_v_loss=f"{best_loss:.3e}",
            t_loss=f"{t_loss:.3e}",
            v_loss=f"{v_loss:.3e}",
            lr=f"{opt.param_groups[0]['lr']:.1e}",
        )


def loss_fn(pred, target):
    y = target[:, 0]
    base_loss = nn.functional.binary_cross_entropy_with_logits(pred, y)
    # KL divergence
    return base_loss - -(torch.xlogy(y, y) + torch.xlogy(1 - y, 1 - y)).mean()


if __name__ == "__main__":
    train_start()
