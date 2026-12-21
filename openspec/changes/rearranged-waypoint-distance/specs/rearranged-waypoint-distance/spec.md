# Spec Delta

## Purpose

Rearranges a robot's colored waypoint instructions so that every move travels as far as possible from the robot's current waypoint, then computes the total distance the rearranged program causes the robot to travel starting from a red waypoint.

## ADDED Requirements

### Requirement: Read original program from file
The system SHALL read the robot's original program from a plain text file containing a single line of color letters (`r`, `o`, `y`, `g`, `b`, `v`).

#### Scenario: Read valid program
- **WHEN** the input file contains one line of color letters
- **THEN** the system SHALL parse the line as the instruction sequence and preserve each color's total count

#### Scenario: Read empty file
- **WHEN** the input file is empty
- **THEN** the system SHALL handle gracefully (no crash)

### Requirement: Rearrange instructions for furthest moves
The system SHALL rearrange the colors greedily: whenever the robot is about to move from its current waypoint, it SHALL pick the available instruction color that would cause it to move the furthest, consuming one instruction of that color. From a given waypoint each color yields a distinct distance, so the furthest choice is unique.

#### Scenario: Furthest move from orange waypoint
- **WHEN** the robot is at an orange waypoint
- **THEN** an available `o` instruction SHALL be preferred (distance 6), otherwise the next-best available color by distance (5, then 4, and so on)

#### Scenario: Example program rybryb
- **WHEN** the original program is `rybryb`
- **THEN** the rearranged program SHALL be `rrbbyy` with total distance `32`

#### Scenario: Example program vrvbvg
- **WHEN** the original program is `vrvbvg`
- **THEN** the rearranged program SHALL be `rvvvbg` with total distance `33`

#### Scenario: Example program groovyyoyo
- **WHEN** the original program is `groovyyoyo`
- **THEN** the rearranged total distance SHALL be `55`

#### Scenario: Example program roygbvroygbvroygbv
- **WHEN** the original program is `roygbvroygbvroygbv`
- **THEN** the rearranged total distance SHALL be `103`

### Requirement: Compute total travel distance of rearranged program
The system SHALL start the robot at a red waypoint on the repeating `roygbv` cycle, execute every rearranged instruction exactly once (moving to the very next waypoint of the indicated color), sum the distances, and output the total as a single integer.

#### Scenario: All instructions consumed exactly once
- **WHEN** the original program contains n color letters
- **THEN** the rearranged program SHALL use every letter exactly once, and the total distance SHALL be printed as a single integer
