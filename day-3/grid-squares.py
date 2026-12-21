#!/usr/bin/env python3
"""Count grid-aligned squares whose four corners are trees in the forest map."""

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

    total = 0
    for r1 in range(R):
        row1 = rows[r1]
        for r2 in range(r1 + 1, R):
            d = r2 - r1
            row2 = rows[r2]
            for c in range(C - d):
                if (row1[c] == "#" and row1[c + d] == "#"
                        and row2[c] == "#" and row2[c + d] == "#"):
                    total += 1

    print(total)


if __name__ == "__main__":
    main()
