# Tasks

## 1. Script Implementation

- [x] 1.1 Create `day-3/grid-squares.py` — read the forest map from `day-3/input.txt` (rows of `#` and `.`), handle missing file gracefully, and verify the script runs without errors on the existing input
- [x] 1.2 Implement grid-aligned square counting: for every row pair at distance `d`, count column pairs `c, c+d` where all four corner cells are trees, print the total — verify by running the script against the puzzle's example maps (five-square map → 5, all-trees 5x5 → 30) and confirming the output on the real input is a single integer
