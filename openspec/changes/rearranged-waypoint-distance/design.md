# Design

## Context

See `proposal.md` for motivation. The input is `day-2/input.txt`, a plain text file with a single line of color letters (1062 instructions). An existing script `day-2/robot-waypoint-distance.py` follows the program as given; this script rearranges it first.

## Goals / Non-Goals

**Goals:**
- A single Python 3 script using only the standard library
- The script reads `input.txt`, greedily rearranges the colors for furthest moves, simulates from a red waypoint, and prints the total distance
- The script is placed in the `day-2/` directory alongside the input file

**Non-Goals:**
- This is not a reusable library or module — it is a standalone utility script
- No CLI argument parsing, configuration, or error recovery beyond basic file-not-found handling
- No tests or test framework (the script is simple enough to verify by running it against the puzzle's examples)

## Decisions

| Decision | Choice | Rationale | Alternatives Considered |
|---|---|---|---|
| Language | Python 3 | Pre-installed, zero setup, ideal for quick simulation scripts | Bash (fragile), Go/Rust (overkill for a single pass) |
| Approach | Count each color, then for each of the n moves scan the six colors, pick the available color with the furthest distance from the current waypoint `(t - i mod 6) mod 6` (6 when it matches), consume it, advance, and sum | O(6n) single pass; distances per waypoint are distinct per color so the furthest choice is unique and deterministic | Trying all permutations — factorial blowup; sorting colors globally first — breaks the per-move furthest rule |
| Error handling | Minimal — clear message on missing file or unexpected characters, exit | Mirror the existing script's approach | Silent failure |

## Risks / Trade-offs

- **[Large input]** O(6n) handles the ~1000-instruction program instantly. **Mitigation:** none needed.
- **[Platform]** Python 3 must be available. **Mitigation:** Nearly universal on Linux/macOS.
