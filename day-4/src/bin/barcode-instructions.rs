use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn input_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("input.txt")
}

fn main() -> ExitCode {
    let path = input_path();
    let contents = match fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(err) => {
            eprintln!("Error: could not read {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
    };
    let barcodes: Vec<&str> = contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if barcodes.is_empty() {
        eprintln!("Error: input file is empty");
        return ExitCode::FAILURE;
    }
    for (idx, barcode) in barcodes.iter().enumerate() {
        if let Some(c) = day4::find_invalid_char(barcode) {
            eprintln!("Error: invalid character {c:?} on line {}", idx + 1);
            return ExitCode::FAILURE;
        }
    }
    let total: usize = barcodes
        .iter()
        .map(|barcode| day4::min_instructions(barcode))
        .sum();
    println!("{total}");
    ExitCode::SUCCESS
}
