# Spec Delta

## Purpose

Reads a list of integers from a text file, computes their frequency distribution, and derives the product of the three most frequent values.

## ADDED Requirements

### Requirement: Read integer list from file
The system SHALL read integers from a plain text file where each line contains exactly one integer.

#### Scenario: Read valid file
- **WHEN** the input file contains one integer per line
- **THEN** the system SHALL parse every line as an integer and produce a list of those integers

#### Scenario: Read empty file
- **WHEN** the input file is empty
- **THEN** the system SHALL produce an empty list

### Requirement: Compute frequency distribution
The system SHALL count the occurrences of each distinct integer in the list.

#### Scenario: Count frequencies of integers
- **WHEN** the integer list is `[1, 2, 2, 3, 3, 3]`
- **THEN** the frequency map SHALL be `{1: 1, 2: 2, 3: 3}`

#### Scenario: All integers are identical
- **WHEN** all integers in the list are the same value
- **THEN** the frequency map SHALL have one entry with a count equal to the list length

### Requirement: Select top three most frequent integers
The system SHALL identify the three integers with the highest frequency counts. Ties MAY be broken arbitrarily as long as the result is deterministic for a given input.

#### Scenario: Three distinct most frequent values exist
- **WHEN** the frequency map is `{1: 1, 2: 2, 3: 3, 4: 0}`
- **THEN** the selected integers SHALL be `[3, 2, 1]` in descending frequency order

#### Scenario: Fewer than three unique integers exist
- **WHEN** the frequency map contains only two distinct integers
- **THEN** the system SHALL select all available integers (two in this case)

#### Scenario: Empty input
- **WHEN** the integer list is empty
- **THEN** the system SHALL handle gracefully (no crash)

### Requirement: Multiply top three integers
The system SHALL compute the product of the three selected integers.

#### Scenario: Multiply three distinct integers
- **WHEN** the selected integers are `3`, `2`, and `1`
- **THEN** the product SHALL be `6`

#### Scenario: Multiply with fewer than three integers
- **WHEN** only two integers are selected (e.g., `2` and `3`)
- **THEN** the product SHALL be their product (`6`)