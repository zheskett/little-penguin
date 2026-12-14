import sys
from pathlib import Path

from PIL import Image


def convert(path: Path):
    img = Image.open(path).convert("RGB")
    pixels = img.load()
    assert pixels is not None
    w, h = img.size

    point_list: list[tuple[int, int]] = []
    for y in range(h):
        for x in range(w):
            px = pixels[x, y]
            assert isinstance(px, tuple)
            r, g, b = px

            if sum((r, g, b)) > 0:
                point_list.append((x, w - y - 1))

    point_list = sorted(point_list, key=lambda x: (x[1], x[0]))
    line_list: list[tuple[tuple[int, int], tuple[int, int]]] = []
    ct_pt: tuple[int, int] | None = None
    on_line = 0
    for pt in point_list:
        if ct_pt is None:
            ct_pt = pt
            on_line = 0
            continue

        if pt[1] != ct_pt[1] or pt[0] > ct_pt[0] + on_line + 1:
            line_list.append((ct_pt, (ct_pt[0] + on_line + 1, ct_pt[1] + 1)))
            ct_pt = pt
            on_line = 0
            continue

        on_line += 1

    if ct_pt is not None:
        line_list.append((ct_pt, (ct_pt[0] + on_line + 1, ct_pt[1] + 1)))
        ct_pt = None

    new_pt_list = []
    for p in point_list:
        for y in range(4):
            for x in range(4):
                new_pt_list.append((p[0] + x / 4.0, p[1] + y / 4.0))

    with open("../output_log.txt", "w") as f:
        # f.write(f"static PAWN_COORDS: [(f64, f64); {len(new_pt_list)}] = [")
        # f.writelines(f"({p[0] / 1.0}, {p[1] / 1.0})," for p in new_pt_list)
        # f.write("];")
        # f.flush()

        f.write(f"const PIECE_COORDS: [((f64, f64), (f64, f64)); {len(line_list)}] = [")
        f.writelines(
            f"(({l[0][0] / 1.0},{l[0][1] / 1.0}),({l[1][0] / 1.0},{l[1][1] / 1.0})),"
            for l in line_list
        )
        f.write("];")
        f.flush()


if __name__ == "__main__":
    convert(Path(sys.argv[1]))
