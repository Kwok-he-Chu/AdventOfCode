use crate::aoc_http_client::AocHttpClient;

struct Day04 {
    list: Vec<String>,
}

impl Day04 {
    fn try_new() -> Self {
        let client = AocHttpClient::new(4, 2026).expect("Failed to create client");
        let mut input = client
            .retrieve_file()
            .expect("Failed to retrieve file")
            .trim_end()
            .to_string();

        //         input = "rgbrgbrgbr
        // ?rv
        // o??v???y
        // ??bg?v??
        // ??b?????
        // ???".to_string();

        let list: Vec<String> = input
            .trim()
            .split('\n')
            .map(|s| s.parse().unwrap())
            .collect();

        Day04 { list }
    }

    fn is_valid_barcode(barcode: &str, length: usize) -> bool {
        let chars: Vec<char> = barcode.chars().collect();
        let mut found = vec!['?'; length];

        for i in 0..chars.len() {
            let current_index = i % length;

            if (chars[i] == '?') {
                continue;
            }

            if (found[current_index] != '?' && found[current_index] != chars[i]) {
                return false;
            }

            found[current_index] = chars[i];
        }

        return true;
    }

    fn part1(&self) -> u64 {
        let mut sum: u64 = 0;

        for barcode in &self.list {
            for length in 1..=barcode.chars().count() {
                if Self::is_valid_barcode(barcode, length) {
                    sum += length as u64;
                    break;
                }
            }
        }

        return sum;
    }

    fn part2(&self) -> u64 {
        let mut sum: u64 = 0;
        let barcode: String = self.list.join("");

        for len in 1..=barcode.chars().count() {
            if Self::is_valid_barcode(&barcode, len) {
                sum += len as u64;
                break;
            }
        }

        return sum;
    }
}

pub fn run() {
    let day = Day04::try_new();
    println!("Day 04 - Part 1: {}", day.part1());
    println!("Day 04 - Part 2: {}", day.part2());
}
