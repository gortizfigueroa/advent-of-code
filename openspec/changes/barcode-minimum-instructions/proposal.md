# Proposal

## Why

The `day-4/input.txt` file contains a list of damaged shipping-container barcodes, one per line. Each barcode is a string over the six colors (`r`, `o`, `y`, `g`, `b`, `v`) where `?` marks an illegible color. The barcode printer charges per instruction and repeats the instruction sequence to produce the desired length, so a script is needed to compute the fewest instructions required to reprint each barcode (matching every readable color at its position) and sum them. This solves the first part of the Advent of Code day 4 challenge.

## What Changes

- Create a Rust program in `day-4/` that:
  - Reads the barcode list from `day-4/input.txt` (one barcode per line)
  - For each barcode, finds the smallest instruction-sequence length `k` such that repeating those `k` instructions produces a string matching every non-`?` color at its position
  - Sums the minimum instruction counts across all barcodes and prints the total as a single integer
- Follows the repository's day-by-day layout (one executable per puzzle part, input next to the code), implemented in Rust (a Cargo package in `day-4/`) as explicitly requested.

## Capabilities

### New Capabilities

- `barcode-minimum-instructions`: Capability for computing the shortest repeating instruction sequence that can print a damaged barcode with unknown (`?`) positions, and summing it over a list of barcodes.

### Modified Capabilities

*(None — no existing specs to modify.)*

## Impact

- New Cargo package `day-4/` with `Cargo.toml`, `day-4/input.txt`, shared library code and a binary for part 1.
- No existing code, APIs, or dependencies are affected.
- Requires a Rust toolchain (standard library only — no external crates).
