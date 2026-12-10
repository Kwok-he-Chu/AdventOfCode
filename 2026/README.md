# Advent of Code 2026 - Rust Edition

Rust-based solutions for Advent of Code 2026, with automatic input fetching from https://adventofcode.com. 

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
cargo run -- 1    # Runs day 1...
cargo run -- 2
cargo run -- 3
cargo run         # Defaults to Day01.rs
```

## How It Works

1. Each day's solution lives in `src/solutions/day{day_number}.rs`
2. Run the day with the CLI argument
3. The `AocHttpClient` automatically:
   - Fetches input from adventofcode.com using your Advent of Code session token
   - Caches it locally (won't refetch)
   - Returns the input as a string to parse
