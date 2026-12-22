# Tasks

## 1. Rust Package and Part 1 Implementation

- [x] 1.1 Create the `day-4/` Cargo package (`Cargo.toml`, `.gitignore` excluding `/target`, `day-4/input.txt`) with a shared library exposing `min_instructions(barcode: &str) -> usize`
- [x] 1.2 Implement `min_instructions` to find the smallest `k >= 1` whose repeated instructions match every readable color at its position, with unit tests covering the puzzle examples (`rgbrgbrgbr`→3, `?rv`→2, `o??v???y`→5, `??bg?v??`→4, `??b?????`→1, `???`→1)
- [x] 1.3 Implement the `barcode-instructions` binary: read `day-4/input.txt`, ignore blank lines, validate characters, sum the minimum counts, print a single integer — verify with `cargo test`, run against the puzzle example list (→ 16) and the real input (→ 7897)
