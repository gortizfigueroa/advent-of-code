#!/usr/bin/env python3
"""Find the three least frequent numbers from input.txt and multiply them."""

import sys
from collections import Counter

INPUT_FILE = "day-1/input.txt"


def main():
    try:
        with open(INPUT_FILE) as f:
            numbers = [int(line.strip()) for line in f if line.strip()]
    except FileNotFoundError:
        print(f"Error: {INPUT_FILE} not found", file=sys.stderr)
        sys.exit(1)
    except ValueError as e:
        print(f"Error: invalid integer in input: {e}", file=sys.stderr)
        sys.exit(1)

    if not numbers:
        print("Error: input file is empty", file=sys.stderr)
        sys.exit(1)

    counter = Counter(numbers)
    # most_common() returns sorted (most frequent first), so take the last 3
    least_three = [num for num, _ in counter.most_common()[-3:]]

    product = 1
    for num in least_three:
        product *= num

    print(product)


if __name__ == "__main__":
    main()