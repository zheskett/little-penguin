from typing import override

import config as C
import torch
from torch import nn


class ResidualBlock(nn.Module):
    def __init__(self, size: int = C.NETWORK_BLOCK_CHANNELS):
        super().__init__()
        self.adjustment = nn.Sequential(
            nn.Conv2d(size, size, 3, padding=1, bias=False),
            nn.BatchNorm2d(size),
            nn.SiLU(),
            nn.Conv2d(size, size, 3, padding=1, bias=False),
            nn.BatchNorm2d(size),
        )
        self.final = nn.SiLU()

    @override
    def forward(self, x: torch.Tensor) -> torch.Tensor:
        return self.final(x + self.adjustment(x))


class ChessNet(nn.Module):
    def __init__(self):
        super().__init__()
        self.fc = nn.Sequential(
            nn.Conv2d(14, C.NETWORK_BLOCK_CHANNELS, 3, padding=1, bias=False),
            nn.BatchNorm2d(C.NETWORK_BLOCK_CHANNELS),
            nn.SiLU(),
            *[
                ResidualBlock(C.NETWORK_BLOCK_CHANNELS)
                for _ in range(C.NETWORK_BLOCK_NUM)
            ],
            nn.Conv2d(C.NETWORK_BLOCK_CHANNELS, 32, 3, padding=1, bias=False),
            nn.BatchNorm2d(32),
            nn.SiLU(),
            nn.Flatten(),
            nn.Linear(32 * 8 * 8, 128),
            nn.SiLU(),
            nn.Linear(128, 1),
        )

    @override
    def forward(self, x: torch.Tensor) -> torch.Tensor:
        return self.fc(x).squeeze(-1)
