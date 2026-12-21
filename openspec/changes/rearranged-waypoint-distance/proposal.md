# Proposal

## Why

The robot's program from `day-2/input.txt` does not take the robot far enough, and some keyboard keys are broken, so the Elves can only rearrange the colors of the existing program. A companion script to the existing `robot-waypoint-distance.py` is needed: instead of following the program as given, rearrange its colors so that every instruction makes the robot move as far as possible (the Elves' trick), then compute the total distance the rearranged program causes the robot to travel starting from a red waypoint. This completes the day 2 challenge.

## What Changes

- Create a new script in the `day-2/` directory that:
  - Reads the original program from `day-2/input.txt` (single line of color letters)
  - Rearranges the colors greedily: whenever the robot is about to move, pick the available instruction color that would cause it to move the furthest from its current waypoint (distance 6 when the instruction color matches the current waypoint color, then 5, 4, and so on), consuming one instruction of that color
  - Simulates the rearranged program starting at a red waypoint on the repeating `roygbv` cycle
  - Outputs the total distance as a single integer
- The script mirrors the existing `robot-waypoint-distance.py` approach: Python 3 with standard library, same input path, minimal error handling.

## Capabilities

### New Capabilities

- `rearranged-waypoint-distance`: Capability for rearranging a robot's colored waypoint instructions so each move travels as far as possible from the robot's current waypoint, then computing the total travel distance of the rearranged program from a red start.

### Modified Capabilities

*(None — this is a separate behavior, not a change to an existing spec.)*

## Impact

- A new script `day-2/rearranged-waypoint-distance.py` will be added.
- No existing code, APIs, or dependencies are affected.
- Requires Python 3 (standard library only — no external dependencies).
