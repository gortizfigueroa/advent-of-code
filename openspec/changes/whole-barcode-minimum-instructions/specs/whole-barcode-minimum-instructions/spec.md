# Spec Delta

## Purpose

Computes the shortest repeating instruction sequence that prints one single long barcode formed by removing all whitespace/newlines from the input document, where unreadable positions (`?`) may be any color.

## ADDED Requirements

### Requirement: Read and concatenate document into one barcode
The system SHALL read the whole input file, remove all whitespace (newlines included), and treat the result as one barcode over `r`, `o`, `y`, `g`, `b`, `v` and `?`.

#### Scenario: Concatenate lines
- **WHEN** the input file contains multiple lines of barcode fragments
- **THEN** the system SHALL concatenate them, ignoring newlines and other whitespace, preserving order

#### Scenario: Empty document
- **WHEN** the input file is empty or whitespace-only
- **THEN** the system SHALL report an error and exit with a non-zero status

#### Scenario: Invalid character
- **WHEN** the document contains a character outside the six colors and `?`
- **THEN** the system SHALL report an error naming the invalid character and exit with a non-zero status

### Requirement: Compute minimum instructions for the single barcode
The system SHALL find the smallest `k >= 1` such that repeating the `k` instructions and truncating to the barcode length matches every non-`?` character at its position. Positions in the same residue class modulo `k` MUST agree on any readable colors.

#### Scenario: Puzzle part 2 example
- **WHEN** the document concatenates to `rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r` (length 70)
- **THEN** the minimum instruction count SHALL be `16`

#### Scenario: Consistency check
- **WHEN** the minimum `k` is found
- **THEN** repeating the chosen instructions SHALL reproduce every readable color of the barcode at its position, and no smaller `k` SHALL satisfy this

### Requirement: Output the instruction count
The system SHALL print the minimum number of instructions as a single integer.

#### Scenario: Count printed as single integer
- **WHEN** the barcode has been analyzed
- **THEN** the minimum instruction count SHALL be printed as a single integer
