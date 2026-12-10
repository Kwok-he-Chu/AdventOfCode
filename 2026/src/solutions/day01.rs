use crate::aoc_http_client::AocHttpClient;
use std::collections::HashMap;

struct Day01 {
    list: Vec<u64>,
}

impl Day01 {
    fn try_new() -> Self {
        let client = AocHttpClient::new(1, 2026).expect("Failed to create client");
        let input = client.retrieve_file().expect("Failed to retrieve file");

        let list: Vec<u64> = input
            .trim()
            .split('\n')
            .map(|s| s.parse().unwrap())
            .collect();

        return Day01 { list };
    }

    fn count_and_sort(&self) -> Vec<(u64, u64)> {
        let mut seen: HashMap<u64, u64> = HashMap::new();

        for &number in &self.list {
            seen.entry(number).and_modify(|x| *x += 1).or_insert(1);
        }

        let mut sorted: Vec<(u64, u64)> = seen.into_iter().collect();
        sorted.sort_by(|vec_a, vec_b| vec_b.1.cmp(&vec_a.1));

        return sorted;
    }

    fn part1(&self) -> u64 {
        let sorted = self.count_and_sort();
        return sorted
            .iter()
            .take(3)
            .fold(1, |current: u64, vec| current * vec.0);
    }

    fn part2(&self) -> u64 {
        let sorted = self.count_and_sort();
        return sorted
            .iter()
            .rev()
            .take(3)
            .fold(1, |current: u64, vec| current * vec.0);
    }
}

pub fn run() {
    let day = Day01::try_new();
    println!("Day 01 - Part 1: {}", day.part1());
    println!("Day 01 - Part 2: {}", day.part2());
}
