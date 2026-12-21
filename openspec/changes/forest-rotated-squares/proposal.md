# Proposal

## Why

The afforestation protocols don't actually require trees to be planted in a grid-aligned way, so squares might be rotated. A companion script to the existing `grid-squares.py` is needed: instead of counting only grid-aligned squares, count squares at any rotation whose four corners are trees, using the same `day-3/input.txt` map. This completes the day 3 challenge.

## What Changes

- Create a new script in the `day-3/` directory that:
  - Reads the forest map from `day-3/input.txt` (rows of `#` and `.`)
  - Counts every square at any rotation (including grid-aligned) whose four corner cells are all trees
  - Outputs the count as a single integer
- The script mirrors the existing `grid-squares.py` approach: Python 3 with standard library, same input path, minimal error handling.

## Capabilities

### New Capabilities

- `forest-rotated-squares`: Capability for counting squares at any rotation in a tree map whose four corners are trees.

### Modified Capabilities

*(None — this is a separate behavior, not a change to an existing spec.)*

## Impact

- A new script `day-3/rotated-squares.py` will be added.
- No existing code, APIs, or dependencies are affected.
- Requires Python 3 (standard library only — no external dependencies).
