#!/usr/bin/env python3
"""Simulate the robot following colored waypoints and print the total distance traveled."""

import sys

INPUT_FILE = "day-2/input.txt"
COLORS = "roygbv"


def main():
    try:
        with open(INPUT_FILE) as f:
            program = f.read().strip()
    except FileNotFoundError:
        print(f"Error: {INPUT_FILE} not found", file=sys.stderr)
        sys.exit(1)

    if not program:
        print("Error: input file is empty", file=sys.stderr)
        sys.exit(1)

    invalid = sorted(set(program) - set(COLORS))
    if invalid:
        print(f"Error: invalid color letter(s) in input: {', '.join(invalid)}", file=sys.stderr)
        sys.exit(1)

    pos = 0  # waypoint index on the repeating roygbv cycle; index 0 is red
    total = 0
    for ch in program:
        target = COLORS.index(ch)
        step = (target - pos % 6) % 6
        if step == 0:
            step = 6
        pos += step
        total += step

    print(total)


if __name__ == "__main__":
    main()
