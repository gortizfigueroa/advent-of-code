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
    let barcode: String = contents.split_whitespace().collect();
    if barcode.is_empty() {
        eprintln!("Error: input file is empty");
        return ExitCode::FAILURE;
    }
    if let Some(c) = day4::find_invalid_char(&barcode) {
        eprintln!("Error: invalid character {c:?} in barcode");
        return ExitCode::FAILURE;
    }
    println!("{}", day4::min_instructions(&barcode));
    ExitCode::SUCCESS
}
