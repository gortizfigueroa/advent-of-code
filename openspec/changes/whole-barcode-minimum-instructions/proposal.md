# Proposal

## Why

The document given in `day-4/input.txt` is not a list of barcodes at all — removing all newlines leaves one single, very long barcode (20000 characters). A companion program to the existing part-1 binary is needed: concatenate all lines (ignoring whitespace) and find the fewest instructions that cause the printer to eventually produce that single giant barcode. This completes the day 4 challenge, in Rust as requested.

## What Changes

- Create a second Rust binary in the `day-4/` Cargo package that:
  - Reads `day-4/input.txt` and removes all whitespace/newlines to obtain one long barcode
  - Reuses the shared `min_instructions` function to find the smallest instruction sequence length whose repetition matches every readable color at its position
  - Prints the minimum number of instructions as a single integer
- Reuses the package, error handling and tests from part 1; adds unit tests for the part-2 example.

## Capabilities

### New Capabilities

- `whole-barcode-minimum-instructions`: Capability for computing the shortest repeating instruction sequence that prints a single whitespace-concatenated barcode with unknown (`?`) positions.

### Modified Capabilities

*(None — this is a separate behavior, not a change to an existing spec.)*

## Impact

- New binary `whole-barcode-minimum-instructions` in the `day-4/` Cargo package.
- No existing code, APIs, or dependencies are affected.
- Requires a Rust toolchain (standard library only — no external crates).
