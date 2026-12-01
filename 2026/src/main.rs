mod aoc_http_client;
mod day01;
mod day02;
mod day03;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let day = if args.len() > 1 {
        args[1].parse::<u32>().unwrap_or(1)
    } else {
        1
    };

    let input = "";

    match day {
        1 => day01::run(input),
        // 2 => day02::run(input),
        // 3 => day03::run(input),
        _ => {
            println!("Day {} not implemented yet", day);
            (0u64, 0u64)
        }
    };
}
