# Proposal

## Why

The `day-3/input.txt` file contains a map of all the trees in the area: a grid where each position either contains a tree (`#`) or just ground (`.`). A script is needed to count the number of times that four trees occur exactly at the four corners of a grid-aligned square. This solves the first part of the Advent of Code day 3 challenge.

## What Changes

- Create a new script in the `day-3/` directory that:
  - Reads the forest map from `day-3/input.txt` (rows of `#` and `.`)
  - Counts every grid-aligned square (any side length) whose four corner cells are all trees
  - Outputs the count as a single integer
- The script follows the existing day-1/day-2 pattern: Python 3 with standard library only, same input path style, minimal error handling.

## Capabilities

### New Capabilities

- `forest-grid-squares`: Capability for counting grid-aligned squares in a tree map whose four corners are trees.

### Modified Capabilities

*(None — no existing specs to modify.)*

## Impact

- A new script `day-3/grid-squares.py` will be added.
- No existing code, APIs, or dependencies are affected.
- Requires Python 3 (standard library only — no external dependencies).
