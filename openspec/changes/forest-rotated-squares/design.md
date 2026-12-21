# Design

## Context

See `proposal.md` for motivation. The input is `day-3/input.txt`, a 141x141 grid of trees (`#`) and ground (`.`) with 1466 trees. An existing script `day-3/grid-squares.py` counts grid-aligned squares only; this script counts rotated squares as well.

## Goals / Non-Goals

**Goals:**
- A single Python 3 script using only the standard library
- The script reads the map, counts squares at any rotation with tree corners, prints the count
- The script is placed in the `day-3/` directory alongside the input file

**Non-Goals:**
- This is not a reusable library or module — it is a standalone utility script
- No CLI argument parsing, configuration, or error recovery beyond basic file-not-found handling
- No tests or test framework (the script is simple enough to verify by running it against the puzzle's examples)

## Decisions

| Decision | Choice | Rationale | Alternatives Considered |
|---|---|---|---|
| Language | Python 3 | Pre-installed, zero setup, ideal for quick grid scripts | Bash/Go/Rust overkill |
| Approach | Collect tree cells, then for every unordered pair of trees as a square side, build both squares on either side using the perpendicular vector and check the other two corners are trees; deduplicate squares by their corner set | O(T²) pair scan with set lookups; 1466 trees finish in seconds; dedupe by corner set counts each square once across its four sides | Enumerating side vectors per cell — O(R·C·W²) far larger; trying all permutations |
| Error handling | Minimal — clear message on missing file or empty input, exit | Mirror existing scripts' approach | Silent failure |

## Risks / Trade-offs

- **[Many trees]** If the tree count grew to tens of thousands, the pairwise scan would slow quadratically. **Mitigation:** 1466 trees run in ~1–2 seconds; acceptable for the fixed map size.
- **[Platform]** Python 3 must be available. **Mitigation:** Nearly universal on Linux/macOS.
