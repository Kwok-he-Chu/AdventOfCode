use crate::aoc_http_client::AocHttpClient;

pub fn run(_input: &str) -> (u64, u64) {
    let client = AocHttpClient::new(1, 2026).expect("Failed to create client");
    let input = client.retrieve_file().expect("Failed to retrieve file");

    println!("{}", input);

    let part1: u64 = 0;
    let part2: u64 = 0;

    println!("Day 01 - Part 1: {}", part1);
    println!("Day 01 - Part 2: {}", part2);

    (part1, part2)
}
