from typing import Any

import torch


def get_device_name() -> str:
    dev_name = "cpu"
    if torch.cuda.is_available():
        dev_name = "cuda"
    elif torch.mps.is_available():
        dev_name = "mps"

    return dev_name


def identity_fn(x: Any) -> Any:
    return x
