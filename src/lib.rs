use std::fmt::Display;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub const YEAR: u16 = 2026;

pub fn input_path(day: u8) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"))
}

pub fn example_path(day: u8) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join("examples")
        .join(format!("day{day:02}.txt"))
}

pub fn read_input(day: u8) -> String {
    let path = input_path(day);
    fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "Failed to read input for day {day:02} at {}: {err}\n\
             Save your puzzle input there or run `cargo run -- new {day}`.",
            path.display()
        )
    })
}

pub fn read_example(day: u8) -> String {
    let path = example_path(day);
    fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "Failed to read example input for day {day:02} at {}: {err}",
            path.display()
        )
    })
}

pub fn run<T1, T2, F1, F2>(day: u8, input: &str, part1: F1, part2: F2)
where
    T1: Display,
    T2: Display,
    F1: FnOnce(&str) -> Option<T1>,
    F2: FnOnce(&str) -> Option<T2>,
{
    println!("=== Advent of Code {YEAR} - Day {day:02} ===");
    run_part(1, input, part1);
    run_part(2, input, part2);
}

fn run_part<T, F>(part: u8, input: &str, solver: F)
where
    T: Display,
    F: FnOnce(&str) -> Option<T>,
{
    let start = Instant::now();
    let result = solver(input);
    let elapsed = start.elapsed();

    match result {
        Some(answer) => println!("Part {part}: {answer} ({})", format_duration(elapsed)),
        None => println!("Part {part}: not solved yet"),
    }
}

fn format_duration(duration: Duration) -> String {
    let micros = duration.as_micros();
    if micros < 1_000 {
        format!("{micros}µs")
    } else if micros < 1_000_000 {
        format!("{:.2}ms", duration.as_secs_f64() * 1_000.0)
    } else {
        format!("{:.2}s", duration.as_secs_f64())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durations() {
        assert_eq!(format_duration(Duration::from_micros(42)), "42µs");
        assert_eq!(format_duration(Duration::from_micros(12_340)), "12.34ms");
        assert_eq!(format_duration(Duration::from_millis(1_500)), "1.50s");
    }
}
