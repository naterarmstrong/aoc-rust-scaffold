use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const DAY_TEMPLATE: &str = include_str!("../templates/day.rs");

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("new") => match args.get(1) {
            Some(day_arg) => match parse_day(day_arg) {
                Ok(day) => scaffold_day(day),
                Err(msg) => {
                    eprintln!("Error: {msg}");
                    ExitCode::FAILURE
                }
            },
            None => {
                eprintln!("Error: missing day number.");
                print_usage();
                ExitCode::FAILURE
            }
        },
        Some("list") => list_days(),
        Some("-h" | "--help" | "help") | None => {
            print_usage();
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("Error: unknown command `{other}`.");
            print_usage();
            ExitCode::FAILURE
        }
    }
}

fn parse_day(raw: &str) -> Result<u8, String> {
    let trimmed = raw.strip_prefix("day").unwrap_or(raw);
    let day: u8 = trimmed
        .parse()
        .map_err(|_| format!("`{raw}` is not a valid day number (expected 1-25)"))?;
    if !(1..=25).contains(&day) {
        return Err(format!("day must be between 1 and 25, got {day}"));
    }
    Ok(day)
}

fn scaffold_day(day: u8) -> ExitCode {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let bin_dir = root.join("src").join("bin");
    let day_file = bin_dir.join(format!("day{day:02}.rs"));
    let input_file = aoc_rust::input_path(day);

    if let Err(err) = fs::create_dir_all(&bin_dir) {
        eprintln!("Failed to create {}: {err}", bin_dir.display());
        return ExitCode::FAILURE;
    }

    if let Some(parent) = input_file.parent()
        && let Err(err) = fs::create_dir_all(parent)
    {
        eprintln!("Failed to create {}: {err}", parent.display());
        return ExitCode::FAILURE;
    }

    if day_file.exists() {
        println!("Skipped {} (already exists)", day_file.display());
    } else {
        let content = DAY_TEMPLATE.replace("{{DAY}}", &day.to_string());
        if let Err(err) = fs::write(&day_file, content) {
            eprintln!("Failed to write {}: {err}", day_file.display());
            return ExitCode::FAILURE;
        }
        println!("Created {}", day_file.display());
    }

    if input_file.exists() {
        println!("Skipped {} (already exists)", input_file.display());
    } else {
        if let Err(err) = fs::write(&input_file, "") {
            eprintln!("Failed to write {}: {err}", input_file.display());
            return ExitCode::FAILURE;
        }
        println!("Created {}", input_file.display());
    }

    println!();
    println!("Next steps:");
    println!("  1. Paste your puzzle input into inputs/day{day:02}.txt");
    println!("  2. Run tests: cargo test --bin day{day:02}");
    println!("  3. Run day:   cargo run --bin day{day:02}");

    ExitCode::SUCCESS
}

fn list_days() -> ExitCode {
    let bin_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("bin");

    let entries = match fs::read_dir(&bin_dir) {
        Ok(entries) => entries,
        Err(err) => {
            eprintln!("Failed to read {}: {err}", bin_dir.display());
            return ExitCode::FAILURE;
        }
    };

    let mut days: Vec<u8> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            let stem = name.strip_prefix("day")?.strip_suffix(".rs")?;
            stem.parse::<u8>().ok()
        })
        .collect();

    days.sort_unstable();

    if days.is_empty() {
        println!("No days scaffolded yet. Run `cargo run -- new 1` to create day 1.");
        return ExitCode::SUCCESS;
    }

    println!("Advent of Code {} days:", aoc_rust::YEAR);
    for day in days {
        let input_file = aoc_rust::input_path(day);
        let input_status = match fs::metadata(&input_file) {
            Ok(meta) if meta.len() > 0 => "input ready",
            Ok(_) => "input empty",
            Err(_) => "input missing",
        };
        println!("  day{day:02}  (src/bin/day{day:02}.rs, {input_status})");
    }

    ExitCode::SUCCESS
}

fn print_usage() {
    println!("Advent of Code {} Rust Scaffold", aoc_rust::YEAR);
    println!();
    println!("Usage:");
    println!("  cargo run -- new <day>      Create src/bin/dayXX.rs and inputs/dayXX.txt");
    println!("  cargo run -- list           List scaffolded days");
    println!();
    println!("Running & testing a day:");
    println!("  cargo run --bin day01       Run day 1 (add --release for optimized builds)");
    println!("  cargo test --bin day01      Run unit tests for day 1");
    println!("  cargo test                  Run all tests");
}
