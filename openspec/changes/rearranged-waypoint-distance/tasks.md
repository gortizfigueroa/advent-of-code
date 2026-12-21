# Tasks

## 1. Script Implementation

- [x] 1.1 Create `day-2/rearranged-waypoint-distance.py` — read the original program from `day-2/input.txt` (single line of color letters), handle missing file gracefully, and verify the script runs without errors on the existing input
- [x] 1.2 Implement the greedy rearrangement (at each move pick the available instruction color causing the furthest travel from the current waypoint, consuming one instruction of that color), simulate the rearranged program from a red waypoint on the repeating `roygbv` cycle, print the total distance — verify by running the script against the puzzle's example programs (`rybryb` → 32, `vrvbvg` → 33, `groovyyoyo` → 55, `roygbvroygbvroygbv` → 103) and confirming the output on the real input is a single integer
