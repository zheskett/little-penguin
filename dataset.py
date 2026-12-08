from datasets import load_dataset

MAX_ITEMS = 4096


def generate_dataset():
    raw = load_dataset("mateuszgrzyb/lichess-stockfish-normalized", split="train")

    for i in raw.take(MAX_ITEMS).iter(4096):
        print(i)


if __name__ == "__main__":
    generate_dataset()
