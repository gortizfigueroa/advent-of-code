# Spec Delta

## Purpose

Computes the shortest repeating instruction sequence that can print a damaged barcode, where unreadable positions (`?`) may be any color, and sums the minimum lengths over a list of barcodes.

## ADDED Requirements

### Requirement: Read barcode list from file
The system SHALL read barcodes from a plain text file with one barcode per line. Each barcode is a non-empty string of color letters (`r`, `o`, `y`, `g`, `b`, `v`) and question marks (`?`). Blank lines SHALL be ignored.

#### Scenario: Read valid list
- **WHEN** the input file contains one barcode per line
- **THEN** the system SHALL parse every non-empty line as a barcode

#### Scenario: Read empty file
- **WHEN** the input file is empty
- **THEN** the system SHALL report an error and exit with a non-zero status

#### Scenario: Invalid character
- **WHEN** a line contains a character outside the six colors and `?`
- **THEN** the system SHALL report an error naming the invalid character and exit with a non-zero status

### Requirement: Compute minimum instruction count per barcode
The system SHALL find the smallest `k >= 1` such that repeating the `k` instructions and truncating to the barcode length matches every non-`?` character at its position. Positions in the same residue class modulo `k` MUST agree on any readable colors.

#### Scenario: Periodic barcode
- **WHEN** the barcode is `rgbrgbrgbr`
- **THEN** the minimum instruction count SHALL be `3` (e.g. `rgb`)

#### Scenario: Wildcard allows shorter sequence
- **WHEN** the barcode is `?rv`
- **THEN** the minimum instruction count SHALL be `2` (e.g. `vr`)

#### Scenario: Mixed known and unknown
- **WHEN** the barcode is `o??v???y`
- **THEN** the minimum instruction count SHALL be `5`

#### Scenario: Another mixed barcode
- **WHEN** the barcode is `??bg?v??`
- **THEN** the minimum instruction count SHALL be `4`

#### Scenario: Single known color
- **WHEN** the barcode is `??b?????`
- **THEN** the minimum instruction count SHALL be `1` (e.g. `b`)

#### Scenario: Fully illegible barcode
- **WHEN** the barcode is `???`
- **THEN** the minimum instruction count SHALL be `1`

### Requirement: Sum minimum instruction counts
The system SHALL print the sum of the minimum instruction counts of all barcodes as a single integer.

#### Scenario: Puzzle example total
- **WHEN** the barcodes are `rgbrgbrgbr`, `?rv`, `o??v???y`, `??bg?v??`, `??b?????`, `???`
- **THEN** the printed total SHALL be `16`
