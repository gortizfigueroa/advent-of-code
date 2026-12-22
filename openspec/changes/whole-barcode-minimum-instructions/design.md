# Design

## Context

See `proposal.md` for motivation. The input is `day-4/input.txt`, whose whitespace-stripped contents form a single 20000-character barcode (6557 readable colors, 13443 `?`). Part 1's Cargo package `day-4/` already provides `day4::min_instructions`.

## Goals / Non-Goals

**Goals:**
- A second binary `whole-barcode-minimum-instructions` in the existing `day-4/` Cargo package
- Reuse the shared `min_instructions` library function
- Unit tests covering the part-2 example and a reproduction/consistency check

**Non-Goals:**
- No external crates
- No CLI argument parsing or configuration
- No duplicate implementation of the period search

## Decisions

| Decision | Choice | Rationale | Alternatives Considered |
|---|---|---|---|
| Language | Rust (Cargo package, edition 2021) | Explicitly requested by the user; continues part 1's package | Python (previous days' choice) |
| Layout | New `src/bin/whole-barcode-minimum-instructions.rs` in `day-4/` | Mirrors one-executable-per-part convention while reusing `src/lib.rs` | Separate crate (duplicate code) |
| Input handling | `fs::read_to_string` then `split_whitespace().collect::<String>()` | Removes all newlines/whitespace exactly as the puzzle asks | Line-by-line trimming and joining — equivalent but noisier |
| Algorithm | Same `min_instructions`: for `k` in `1..=len`, check residue-class consistency of readable colors over the known positions only | 20000 length × 6557 known positions worst case with early exit; runs in milliseconds since the first valid `k` (1589) is found after most smaller `k` fail fast | Checking all pairs of conflicting colors (more complex); KMP-like prefix function (does not directly handle wildcards) |

## Risks / Trade-offs

- **[Complexity]** Worst case O(L·U) where U is the number of readable positions. **Mitigation:** early exit on the first inconsistent residue class makes the run fast; measured well under a second for L = 20000.
- **[Build artifacts]** `cargo build` creates `day-4/target/`. **Mitigation:** `day-4/.gitignore` excludes `/target`.
