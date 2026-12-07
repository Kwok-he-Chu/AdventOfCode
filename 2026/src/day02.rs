use crate::aoc_http_client::AocHttpClient;

struct Day02 {
    input: String,
}

impl Day02 {
    const COLORS: &str = "roygbv";

    fn try_new() -> Self {
        let client = AocHttpClient::new(2, 2026).expect("Failed to create client");
        let input = client
            .retrieve_file()
            .expect("Failed to retrieve file")
            .trim_end()
            .to_string();

        //let input = "vvvvvv".to_string();

        return Day02 { input };
    }

    fn find(start_index: u64, target: char) -> u64 {
        let colors_len = Self::COLORS.len() as u64;

        if Self::COLORS.chars().nth(start_index as usize) == Some(target) {
            return Self::COLORS.len() as u64;
        }

        for i in 0..colors_len {
            let index = (start_index + i) % colors_len;
            let letter = Self::COLORS
                .chars()
                .nth(index as usize)
                .unwrap_or_else(|| panic!("Index out of bounds"));

            if letter == target {
                return i;
            }
        }

        panic!("char '{}' not found", target);
    }

    fn part1(&self) -> u64 {
        let mut index: u64 = 0;
        let mut sum: u64 = 0;

        for c in self.input.chars() {
            sum += Self::find(index, c);
            index = sum % Self::COLORS.len() as u64;
        }

        return sum;
    }

    fn part2(&self) -> u64 {
        let mut index: u64 = 0;
        let mut sum: u64 = 0;
        let mut total = [0u64; 6];

        // count number of times that each color appears in our input
        for c in self.input.chars() {
            let color_index = Self::COLORS.chars().position(|x| x == c).unwrap();
            total[color_index] += 1;
        }

        // foreach color, check color with longest distance, remove it, once done.
        while total.iter().any(|&count| count > 0) {
            let mut current_index = index;
            let mut longest_distance = 0;

            for i in 0..6 {
                if total[i] == 0 {
                    continue;
                }

                let distance = Self::find(index, Self::COLORS.chars().nth(i).unwrap());

                if distance > longest_distance {
                    longest_distance = distance;
                    current_index = i as u64;
                }
            }

            total[current_index as usize] -= 1;
            index = (index + longest_distance) % 6;
            sum += longest_distance;
        }

        return sum;
    }
}

pub fn run() {
    let day = Day02::try_new();
    println!("Day 02 - Part 1: {}", day.part1());
    println!("Day 02 - Part 2: {}", day.part2());
}
