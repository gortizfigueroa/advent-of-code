# Proposal

## Why

The `day-2/input.txt` file contains the robot's program: a long series of color letters (`r`, `o`, `y`, `g`, `b`, `v`) telling the robot which color of waypoint to go to next. A script is needed to simulate the robot following the waypoints and compute the total distance it travels, starting from a red waypoint. This solves the Advent of Code day 2 challenge.

## What Changes

- Create a new script in the `day-2/` directory that:
  - Reads the program from `day-2/input.txt` (a single line of color letters)
  - Simulates the robot starting at a red waypoint on the repeating `roygbv` waypoint cycle
  - For each instruction, moves the robot to the very next waypoint of the indicated color and adds the distance traveled
  - Outputs the total distance as a single integer
- The script follows the existing day-1 pattern: Python 3 with standard library only, same input path style, minimal error handling.

## Capabilities

### New Capabilities

- `robot-waypoint-distance`: Capability for simulating a robot that follows colored waypoint instructions on a repeating six-color waypoint cycle and computing the total travel distance from a given starting waypoint color.

### Modified Capabilities

*(None — no existing specs to modify.)*

## Impact

- A new script `day-2/robot-waypoint-distance.py` will be added.
- No existing code, APIs, or dependencies are affected.
- Requires Python 3 (standard library only — no external dependencies).
