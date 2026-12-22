# Design

## Context

See `proposal.md` for motivation. The input is `day-4/input.txt`, 3954 barcodes of length 2–8 over `r`, `o`, `y`, `g`, `b`, `v`, `?`. This is the repository's first Rust day; the user explicitly requested Rust for day 4.

## Goals / Non-Goals

**Goals:**
- A Cargo package in `day-4/` using only the Rust standard library
- Shared library code computing the minimum instruction count for a barcode (reused by part 2)
- A binary for part 1 that sums the minimum counts over all barcodes and prints the total
- Unit tests covering the puzzle examples

**Non-Goals:**
- No external crates
- No CLI argument parsing, configuration, or error recovery beyond clear file/input error messages
- No tests beyond the library unit tests

## Decisions

| Decision | Choice | Rationale | Alternatives Considered |
|---|---|---|---|
| Language | Rust (Cargo package, edition 2021) | Explicitly requested by the user; std-only keeps setup trivial | Python (previous days' choice, but user asked for Rust) |
| Layout | `day-4/Cargo.toml` with `src/lib.rs` (shared `min_instructions`) and `src/bin/barcode-instructions.rs` (part 1) | Mirrors the repository's one-executable-per-part convention while sharing the core algorithm between part 1 and part 2 | Two fully independent binaries (code duplication); single binary printing both answers (breaks one-script-per-part convention) |
| Input path | Resolve `input.txt` next to `Cargo.toml` via `CARGO_MANIFEST_DIR` | Works regardless of the working directory (`cargo run` from repo root or from `day-4/`) | Relative `day-4/input.txt` from repo root (breaks if run elsewhere) |
| Algorithm | For `k` from 1 to length: for each readable position `i`, check that all readable positions with the same `i % k` share the same color; first valid `k` wins | Correct and O(L·U) worst case with early exit; barcodes are tiny (length 2–8) | Checking all periods and constructing strings (unnecessary allocation) |
| Error handling | Print a clear message to stderr and exit non-zero on missing/unreadable file, empty input, or invalid characters | Matches earlier days' minimal error handling | Panics — less user-friendly |

## Risks / Trade-offs

- **[Build artifacts]** `cargo build` creates `day-4/target/` with large artifacts. **Mitigation:** `day-4/.gitignore` excludes `/target`.
- **[Toolchain availability]** Building requires a Rust toolchain. **Mitigation:** rustup-installed stable toolchain; std-only means no network needed to build once Rust is present.
