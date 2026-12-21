# Tasks

## 1. Script Implementation

- [x] 1.1 Create `day-3/rotated-squares.py` — read the forest map from `day-3/input.txt` (rows of `#` and `.`), handle missing file gracefully, and verify the script runs without errors on the existing input
- [x] 1.2 Implement rotated square counting: for every unordered pair of trees as a square side, build both squares on either side and check the other two corners are trees, deduplicate squares by corner set, print the total — verify by running the script against the puzzle's example maps (six-squares map → 6, five-squares rotated map → 5, all-trees 7x7 → 196) and confirming the output on the real input is a single integer
