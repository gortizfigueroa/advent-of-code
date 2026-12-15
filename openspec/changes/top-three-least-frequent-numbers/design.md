# Design

## Context

See `proposal.md` for motivation. The input is `day-1/input.txt`, a plain text file with one integer per line (approximately 2000 entries). No external dependencies or existing code are involved. An existing script `day-1/top-three-frequent.py` solves the inverse problem (three most frequent) — this script mirrors its approach for the least frequent.

## Goals / Non-Goals

**Goals:**
- A single Python 3 script using only the standard library
- The script reads `input.txt`, computes frequencies, finds the bottom 3, multiplies them, and prints the result
- The script is placed in the `day-1/` directory alongside the input file
- Handle ties deterministically (e.g., sorted by value when frequencies are equal)

**Non-Goals:**
- This is not a reusable library or module — it is a standalone utility script
- No CLI argument parsing, configuration, or error recovery beyond basic file-not-found handling
- No tests or test framework (the script is simple enough to verify by running it)

## Decisions

| Decision | Choice | Rationale | Alternatives Considered |
|---|---|---|---|
| Language | Python 3 | Pre-installed on most systems, zero setup, ideal for quick numeric scripts. Python's `collections.Counter` makes frequency counting trivial. | Bash (awk/sort/uniq — fragile for large numbers), Go/Rust (overkill for ~2000 lines, need compilation) |
| Approach | Read all lines, parse ints, use `Counter.most_common()` with negation to find least common, multiply | Straightforward inversion of the existing approach. `Counter.most_common()` with a reversed key gives the least common directly. | Sorting by frequency manually — `Counter.most_common()` already provides sorted results; negating the count or using `sorted(counter, key=counter.get)` are equivalent. |
| Tie-breaking | Sort by value ascending when frequencies tie | Produces deterministic output without extra complexity. | Arbitrary order — less predictable for the user. |
| Error handling | Minimal — print a clear message on missing file or unparseable lines, exit | Mirror the existing script's approach; robust error handling would add noise. | Silent failure, exceptions — better to be explicit. |

## Risks / Trade-offs

- **[Large input]** If the input file grew to millions of lines, an in-memory approach might use significant RAM. **Mitigation**: Not relevant for ~2000 lines; counterexample is trivial to handle if needed later.
- **[Platform]** Python 3 must be available. **Mitigation**: Nearly universal on Linux/macOS; on Windows users can install it or use WSL.