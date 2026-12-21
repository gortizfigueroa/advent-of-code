# Design

## Context

See `proposal.md` for motivation. The input is `day-2/input.txt`, a plain text file with a single line of color letters (1062 instructions). No external dependencies or existing code are involved.

## Goals / Non-Goals

**Goals:**
- A single Python 3 script using only the standard library
- The script reads `input.txt`, simulates the robot from a red waypoint, sums the distance per instruction, and prints the total
- The script is placed in the `day-2/` directory alongside the input file

**Non-Goals:**
- This is not a reusable library or module — it is a standalone utility script
- No CLI argument parsing, configuration, or error recovery beyond basic file-not-found handling
- No tests or test framework (the script is simple enough to verify by running it against the puzzle's examples)

## Decisions

| Decision | Choice | Rationale | Alternatives Considered |
|---|---|---|---|
| Language | Python 3 | Pre-installed, zero setup, ideal for quick simulation scripts | Bash (fragile string indexing), Go/Rust (overkill for a single pass) |
| Approach | Track robot waypoint index on the infinite `roygbv` cycle; for instruction color `t` at position `i`, distance is `(t - i mod 6) mod 6`, or `6` when the colors match, then advance by that distance | Single pass, O(n) with O(1) per instruction; matches every worked example in the puzzle | Brute-force scanning forward for the next waypoint of each color — O(n) per instruction and unnecessary since the cycle is periodic |
| Error handling | Minimal — clear message on missing file or unexpected characters, exit | Script is a quick utility | Silent failure |

## Risks / Trade-offs

- **[Large input]** An O(n) single pass handles the ~1000-instruction program trivially; even million-instruction programs stay fast. **Mitigation:** none needed.
- **[Platform]** Python 3 must be available. **Mitigation:** Nearly universal on Linux/macOS.
