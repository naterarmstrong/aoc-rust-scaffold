# Advent of Code 2026 (Rust)

Minimal Rust scaffold for solving Advent of Code 2026 puzzles. Each day lives in its own file under `src/bin/dayXX.rs` and is automatically discovered by Cargo with no manual registration needed.

## Layout

```text
aoc-rust/
├── Cargo.toml
├── inputs/
│   ├── day01.txt           # Personal puzzle inputs (gitignored)
│   └── examples/           # Optional external example inputs (gitignored)
├── templates/
│   └── day.rs              # Template used when scaffolding a new day
└── src/
    ├── lib.rs              # Shared helpers (input reading, timed runner)
    ├── main.rs             # CLI helper (`new`, `list`)
    └── bin/
        └── day01.rs        # One standalone binary per day
```

## Usage

### Create a new day

```bash
cargo run -- new 2
```

This creates `src/bin/day02.rs` from `templates/day.rs` and an empty `inputs/day02.txt` (existing files are never overwritten).

### Run a day

```bash
cargo run --bin day01
cargo run --release --bin day01
```

### Run tests

```bash
cargo test --bin day01
cargo test
```

### List scaffolded days

```bash
cargo run -- list
```
