from typing import Protocol, Self

import torch


class SupportsNeg(Protocol):
    def __neg__(self) -> Self: ...


def get_device_name() -> str:
    dev_name = "cpu"
    if torch.cuda.is_available():
        dev_name = "cuda"
    elif torch.mps.is_available():
        dev_name = "mps"

    return dev_name


def auto_inv[T: SupportsNeg](x: T, inv: bool) -> T:
    return -x if inv else x
