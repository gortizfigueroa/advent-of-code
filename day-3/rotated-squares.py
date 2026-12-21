#!/usr/bin/env python3
"""Count squares at any rotation whose four corners are trees in the forest map."""

import sys

INPUT_FILE = "day-3/input.txt"


def main():
    try:
        with open(INPUT_FILE) as f:
            grid = [line.rstrip("\n") for line in f]
    except FileNotFoundError:
        print(f"Error: {INPUT_FILE} not found", file=sys.stderr)
        sys.exit(1)

    grid = [row for row in grid if row != ""]
    if not grid:
        print("Error: input file is empty", file=sys.stderr)
        sys.exit(1)

    rows = grid
    R, C = len(rows), len(rows[0])

    treeset = set()
    for r in range(R):
        row = rows[r]
        for c in range(C):
            if row[c] == "#":
                treeset.add((r, c))

    pts = sorted(treeset)
    n = len(pts)
    seen = set()
    for i in range(n):
        A = pts[i]
        for j in range(i + 1, n):
            B = pts[j]
            v = (B[0] - A[0], B[1] - A[1])
            w = (-v[1], v[0])
            C1 = (B[0] + w[0], B[1] + w[1])
            D1 = (A[0] + w[0], A[1] + w[1])
            if C1 in treeset and D1 in treeset:
                seen.add(frozenset((A, B, C1, D1)))
            w2 = (v[1], -v[0])
            C2 = (B[0] + w2[0], B[1] + w2[1])
            D2 = (A[0] + w2[0], A[1] + w2[1])
            if C2 in treeset and D2 in treeset:
                seen.add(frozenset((A, B, C2, D2)))

    print(len(seen))


if __name__ == "__main__":
    main()
