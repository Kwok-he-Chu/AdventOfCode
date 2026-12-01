# Advent of Code 2026 - Rust Edition

A Rust-based solution framework for Advent of Code 2026, with automatic input fetching from adventofcode.com.

## Quick Start

### Prerequisites

Set your Advent of Code session token (from your browser cookies):
```bash
export AdventOfCodeSessionToken="your_session_token_here"
```

### Run a Day

```bash
cargo run -- <day_number>
```

**Examples:**
```bash
cargo run -- 1    # Run Day 1
cargo run -- 2
cargo run -- 3
cargo run         # Defaults to Day 1
```

## How It Works

1. Each day's solution lives in `src/dayXX.rs`
2. Run the day with the CLI argument
3. The `AocHttpClient` automatically:
   - Fetches input from adventofcode.com using your session token
   - Caches it locally (won't refetch)
   - Returns the input as a string to parse

## Project Structure

```
2026/
├── src/
│   ├── main.rs              (day dispatcher)
│   ├── aoc_http_client.rs   (HTTP client for AoC)
│   ├── day01.rs             (Day 1 solution)
│   ├── day02.rs             (Day 2 solution)
│   └── day03.rs             (Day 3 solution)
└── Cargo.toml
```

## Adding a New Day

1. Create `src/dayXX.rs` with a `run(input: &str) -> (u64, u64)` function
2. Add `mod dayXX;` in `src/main.rs`
3. Add a case in the match statement in `main()`

Each day returns `(part1_result, part2_result)` as `u64` values.
