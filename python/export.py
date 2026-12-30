import os

import torch
from network import ChessNet


def export():
    network = ChessNet()
    base_dir = os.path.dirname(os.path.abspath(__file__))
    network_path = os.path.join(base_dir, "../networks/chess_net.pt")
    network.load_state_dict(
        torch.load(network_path, map_location="cpu", weights_only=True)
    )
    network.eval()

    x = torch.zeros((1, 14, 8, 8), dtype=torch.float32)
    with torch.inference_mode():
        print("Zero Score: ", network(x))

    torch.onnx.export(
        network,
        (x,),
        "../networks/penguin.onnx",
        input_names="boards",
        output_names=["evals", "moves"],
        dynamo=True,
        external_data=False,
        dynamic_shapes=({0: torch.export.Dim("batch", min=1)},),
    )


if __name__ == "__main__":
    export()
