mod aoc_http_client;
mod solutions;

use solutions::{day01, day02, day03, day04, day05, day06, day07, day08 /* day09 */};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let day = if args.len() > 1 {
        args[1].parse::<u32>().unwrap_or(1)
    } else {
        1
    };

    match day {
        1 => day01::run(),
        2 => day02::run(),
        3 => day03::run(),
        4 => day04::run(),
        5 => day05::run(),
        6 => day06::run(),
        7 => day07::run(),
        8 => day08::run(),
        //9 => day09::run(),
        _ => {
            println!("Day {} not implemented yet", day);
        }
    };
}
