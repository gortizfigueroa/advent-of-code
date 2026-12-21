# Spec Delta

## Purpose

Simulates a robot following colored waypoint instructions on a repeating six-color waypoint cycle and computes the total distance traveled starting from a red waypoint.

## ADDED Requirements

### Requirement: Read robot program from file
The system SHALL read the robot's program from a plain text file containing a single line of color letters (`r`, `o`, `y`, `g`, `b`, `v`).

#### Scenario: Read valid program
- **WHEN** the input file contains one line of color letters
- **THEN** the system SHALL parse the line as the instruction sequence

#### Scenario: Read empty file
- **WHEN** the input file is empty
- **THEN** the system SHALL handle gracefully (no crash)

### Requirement: Follow waypoint instructions from a red start
The system SHALL start the robot at a red waypoint on the repeating `roygbv` waypoint cycle, where waypoints repeat with period six and the robot always moves to the very next waypoint of the indicated color.

#### Scenario: Instruction to adjacent color
- **WHEN** the robot is at a red waypoint and the instruction is `o`
- **THEN** the robot SHALL travel distance `1` to the next orange waypoint

#### Scenario: Instruction to same color
- **WHEN** the robot is at a red waypoint and the instruction is `r`
- **THEN** the robot SHALL travel distance `6` before it finds the next red waypoint

### Requirement: Compute total travel distance
The system SHALL sum the distance traveled for every instruction in the program and output the total as a single integer.

#### Scenario: Example program obbvb
- **WHEN** the program is `obbvb` starting at a red waypoint
- **THEN** the total distance SHALL be `16`

#### Scenario: Example program roygbv
- **WHEN** the program is `roygbv` starting at a red waypoint
- **THEN** the total distance SHALL be `11`

#### Scenario: Example program vbgyor
- **WHEN** the program is `vbgyor` starting at a red waypoint
- **THEN** the total distance SHALL be `30`

#### Scenario: Example program vvvvvv
- **WHEN** the program is `vvvvvv` starting at a red waypoint
- **THEN** the total distance SHALL be `35`
