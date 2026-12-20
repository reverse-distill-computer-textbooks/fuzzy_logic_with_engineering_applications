"""Integer grades 0..2; rows are sources, columns targets."""
from itertools import product


def compose(a, b):
    return tuple(max(min(a[2*i+k], b[2*k+j]) for k in range(2))
                 for i in range(2) for j in range(2))


def centroid(h, c):
    weights = [max(min(h, x), min(c, y))
               for x, y in zip((4, 3, 2, 1, 0), (0, 1, 2, 3, 4))]
    total = sum(weights)
    return (sum(i*w for i, w in enumerate(weights)), total) if total else None


def main():
    matrices = tuple(product(range(3), repeat=4))
    cuts = 0
    for a, b in product(matrices, repeat=2):
        out = compose(a, b)
        for i, j in product(range(2), repeat=2):
            for t in (1, 2):
                oracle = ((a[2*i] >= t and b[j] >= t) or
                          (a[2*i+1] >= t and b[2+j] >= t))
                assert (out[2*i+j] >= t) == oracle
                cuts += 1
    for h, c in product(range(5), repeat=2):
        cells = [(x, y) for x in range(5) for y in range(1, 5)
                 if (y <= h and x+y <= 4) or (y <= c and y <= x)]
        expected = (sum(x for x, _ in cells), len(cells)) if cells else None
        assert centroid(h, c) == expected
    num, den = centroid(1, 3)
    print(f"cuts={cuts} centroid_fixtures=25 example={num}/{den}")


if __name__ == "__main__":
    main()
