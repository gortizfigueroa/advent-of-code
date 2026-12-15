# Proposal

## Why

The `day-1/input.txt` file contains a list of integers with varying frequencies. A companion script to the existing `top-three-frequent.py` is needed: instead of finding the three most common integers, find the three **least common** (rarest) integers and compute their product. This completes the frequency analysis of the day 1 input.

## What Changes

- Create a new script in the `day-1/` directory that:
  - Reads integers from `day-1/input.txt` (one per line)
  - Counts the frequency of each integer
  - Identifies the three **least common** integers (lowest frequency)
  - Multiplies those three integers together
  - Outputs the result
- The script mirrors the existing `top-three-frequent.py` approach: Python 3 with standard library, minimal error handling, same input path.

## Capabilities

### New Capabilities

- `least-frequent-numbers`: Capability for reading a list of integers, computing frequency distributions, finding the bottom N least frequent values, and performing arithmetic on them. Complements the existing `top-frequent-numbers` capability.

### Modified Capabilities

*(None — this is a separate behavior, not a change to an existing spec.)*

## Impact

- A new script `day-1/three-least-frequent.py` will be added.
- No existing code, APIs, or dependencies are affected.
- Requires Python 3 (standard library only — no external dependencies).