# Spec Delta

## Purpose

Counts grid-aligned squares in a tree map whose four corners are all trees.

## ADDED Requirements

### Requirement: Read forest map from file
The system SHALL read the forest map from a plain text file where each line is a row of cells, each cell either a tree (`#`) or ground (`.`).

#### Scenario: Read valid map
- **WHEN** the input file contains rows of `#` and `.` cells
- **THEN** the system SHALL parse every row as the map grid

#### Scenario: Read empty file
- **WHEN** the input file is empty
- **THEN** the system SHALL handle gracefully (no crash)

### Requirement: Count grid-aligned squares with tree corners
The system SHALL count every grid-aligned square of any side length whose four corner cells are all trees. Squares are grid-aligned: sides parallel to the grid, with equal row span and column span.

#### Scenario: Single square map
- **WHEN** the map is `#...#` with trees only at the four corners of the outer square
- **THEN** the count SHALL be `1`

#### Scenario: Five squares map
- **WHEN** the map is `#.#.#` rows at offsets 0, 2, 4 with trees at columns 0, 2, 4
- **THEN** the count SHALL be `5` (four small and one large)

#### Scenario: All trees map
- **WHEN** every cell of a 5x5 map is a tree
- **THEN** the count SHALL be `30`

### Requirement: Output the square count
The system SHALL output the total count as a single integer.

#### Scenario: Count printed as single integer
- **WHEN** the map has been analyzed
- **THEN** the total square count SHALL be printed as a single integer
