use crate::aoc_http_client::AocHttpClient;

struct Day08 {
    seed: String,
    password_start: usize,
    password_length: usize,
}

impl Day08 {
    fn try_new() -> Self {
        let client = AocHttpClient::new(8, 2026).expect("Failed to create client");
        let input = client
            .retrieve_file()
            .expect("Failed to retrieve file")
            .trim_end()
            .to_string();

        //         input = "Seed: abcde
        // Password start: 60
        // Password length: 8"
        //             .to_string();

        let mut lines = input.lines();

        let seed = lines
            .next()
            .unwrap()
            .split_once(':')
            .unwrap()
            .1
            .trim()
            .to_string();

        let password_start = lines
            .next()
            .unwrap()
            .split_once(':')
            .unwrap()
            .1
            .trim()
            .parse::<usize>()
            .unwrap();

        let password_length = lines
            .next()
            .unwrap()
            .split_once(':')
            .unwrap()
            .1
            .trim()
            .parse::<usize>()
            .unwrap();

        return Day08 {
            seed: seed,
            password_start: password_start,
            password_length: password_length,
        };
    }

    fn find_password(&self) -> String {
        let mut seed = self.seed.clone();

        let mut step = 1;

        while seed.len() < self.password_start + self.password_length {
            let reversed: String = seed[step - 1..step - 1 + step].chars().rev().collect();

            seed.push_str(&reversed);
            step += 1;
        }

        return seed
            .chars()
            .skip(self.password_start - 1)
            .take(self.password_length)
            .collect();
    }

    fn part1(&self) -> String {
        return self.find_password();
    }

    fn find_char(index: usize, seed: &[u8], lengths: &[usize]) -> char {
        let mut index = index;

        while index >= seed.len() {
            let mut step = 1;

            while step < lengths.len() && lengths[step] <= index {
                step += 1;
            }

            let previous_len = lengths[step - 1];
            let offset = index - previous_len;

            index = (step - 1) + (step - 1 - offset);
        }

        return seed[index] as char;
    }

    fn part2(&self) -> String {
        let current_index = self.password_start + 100_000_000_000_000;
        let total_length = current_index + self.password_length;

        let mut lengths = vec![self.seed.len()];
        let mut step = 1;

        for _ in 0.. {
            let previous = *lengths.last().unwrap();

            if previous >= total_length {
                break;
            }

            lengths.push(previous + step);
            step += 1;
        }

        let seed = self.seed.as_bytes();
        let mut result = String::new();

        for i in (current_index - 1)..(total_length - 1) {
            result.push(Self::find_char(i, seed, &lengths));
        }

        return result;
    }
}

pub fn run() {
    let day = Day08::try_new();
    println!("Day 08 - Part 1: {}", day.part1());
    println!("Day 08 - Part 2: {}", day.part2());
}
