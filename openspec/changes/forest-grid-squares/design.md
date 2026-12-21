# Design

## Context

See `proposal.md` for motivation. The input is `day-3/input.txt`, a 141x141 grid of trees (`#`) and ground (`.`). No external dependencies or existing code are involved.

## Goals / Non-Goals

**Goals:**
- A single Python 3 script using only the standard library
- The script reads the map, counts grid-aligned squares with tree corners, prints the count
- The script is placed in the `day-3/` directory alongside the input file

**Non-Goals:**
- This is not a reusable library or module — it is a standalone utility script
- No CLI argument parsing, configuration, or error recovery beyond basic file-not-found handling
- No tests or test framework (the script is simple enough to verify by running it against the puzzle's examples)

## Decisions

| Decision | Choice | Rationale | Alternatives Considered |
|---|---|---|---|
| Language | Python 3 | Pre-installed, zero setup, ideal for quick grid scripts | Bash (awk fragile), Go/Rust (overkill) |
| Approach | For every row pair at distance `d`, count column pairs `c, c+d` where all four corner cells are trees | A square needs equal row and column span `d`, so fixing the row pair fixes the side length; O(R²·C) single pass over the 141x141 map | Checking every cell as a top-left corner with every side length — same complexity, more index math |
| Error handling | Minimal — clear message on missing file or empty input, exit | Mirror existing scripts' approach | Silent failure |

## Risks / Trade-offs

- **[Large input]** O(R²·C) is ~5.5M cell checks for 141x141; runs in seconds. **Mitigation:** none needed.
- **[Platform]** Python 3 must be available. **Mitigation:** Nearly universal on Linux/macOS.
