# Spec Delta

## Purpose

Counts squares at any rotation in a tree map whose four corners are all trees.

## ADDED Requirements

### Requirement: Read forest map from file
The system SHALL read the forest map from a plain text file where each line is a row of cells, each cell either a tree (`#`) or ground (`.`).

#### Scenario: Read valid map
- **WHEN** the input file contains rows of `#` and `.` cells
- **THEN** the system SHALL parse every row as the map grid

#### Scenario: Read empty file
- **WHEN** the input file is empty
- **THEN** the system SHALL handle gracefully (no crash)

### Requirement: Count squares at any rotation with tree corners
The system SHALL count every square at any rotation whose four corner cells are all trees. Grid-aligned squares are included.

#### Scenario: Rotated square map
- **WHEN** trees sit at the four corners of a rotated square (e.g. `.#...` / `....#` / `.....` / `#....` / `...#.`)
- **THEN** the count SHALL include that rotated square

#### Scenario: Six squares map
- **WHEN** trees sit at rows and columns 0, 3, 6 of a 7x7 map
- **THEN** the count SHALL be `6` (four small grid-aligned, a medium rotated, and a large grid-aligned)

#### Scenario: Five squares rotated map
- **WHEN** the map is `#.###` / `.##.#` / `##.##` / `.#.#.` / `.##.#`
- **THEN** the count SHALL be `5`

#### Scenario: All trees map
- **WHEN** every cell of a 7x7 map is a tree
- **THEN** the count SHALL be `196`

### Requirement: Output the square count
The system SHALL output the total count as a single integer.

#### Scenario: Count printed as single integer
- **WHEN** the map has been analyzed
- **THEN** the total square count SHALL be printed as a single integer
