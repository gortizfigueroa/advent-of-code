#!/usr/bin/env python3
"""Rearrange the robot's program for furthest moves and print the total distance traveled."""

import sys
from collections import Counter

INPUT_FILE = "day-2/input.txt"
COLORS = "roygbv"


def step_from(pos, target):
    step = (target - pos % 6) % 6
    return 6 if step == 0 else step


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

    remaining = Counter(program)
    pos = 0  # waypoint index on the repeating roygbv cycle; index 0 is red
    total = 0
    for _ in program:
        best_target = None
        best_step = -1
        for t, color in enumerate(COLORS):
            if remaining[color] > 0:
                step = step_from(pos, t)
                if step > best_step:
                    best_step = step
                    best_target = t
        remaining[COLORS[best_target]] -= 1
        pos += best_step
        total += best_step

    print(total)


if __name__ == "__main__":
    main()
