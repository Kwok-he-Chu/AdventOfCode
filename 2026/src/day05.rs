use std::collections::{HashSet, VecDeque};

use crate::aoc_http_client::AocHttpClient;

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Octal,
    Backspace,
}

struct Day05 {
    buttons: Vec<Button>,
}

impl Day05 {
    fn try_new() -> Self {
        let client = AocHttpClient::new(5, 2026).expect("Failed to create client");
        let input = client
            .retrieve_file()
            .expect("Failed to retrieve file")
            .trim_end()
            .to_string();

        //input = "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string();

        let buttons: Vec<Button> = input.split_whitespace().map(Self::parse_input).collect();
        return Day05 { buttons };
    }

    fn parse_input(input: &str) -> Button {
        let input = input.trim_matches(['[', ']']);
        match input {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ if input.starts_with('*') => Button::Multiply(input[1..].parse().unwrap()),
            _ if input.starts_with('/') => Button::Divide(input[1..].parse().unwrap()),
            _ if input.contains("->") => {
                let (from, to) = input.split_once("->").unwrap();
                Button::Replace {
                    from: from.parse().unwrap(),
                    to: to.parse().unwrap(),
                }
            }
            _ => Button::Append(input.parse().unwrap()),
        }
    }

    fn execute(button: &Button, value: u64) -> u64 {
        match button {
            Button::Append(a) => format!("{}{}", value, a).parse().unwrap(),
            Button::Multiply(a) => value * a,
            Button::Divide(a) => value / a,
            Button::Replace { from, to } => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Octal => {
                let octal = format!("{:o}", value);
                return octal.parse().unwrap();
            }
            Button::Backspace => value / 10,
        }
    }

    fn part1(&self) -> u64 {
        let mut result = HashSet::new();

        result.insert(0);

        for button_first in &self.buttons {
            let node_first = Self::execute(button_first, 0);
            result.insert(node_first);

            for button_second in &self.buttons {
                let node_second = Self::execute(button_second, node_first);
                result.insert(node_second);

                for button_third in &self.buttons {
                    let node_third = Self::execute(button_third, node_second);
                    result.insert(node_third);
                }
            }
        }

        let sum = result.iter().sum();
        return sum;
    }

    fn part2(&self) -> u64 {
        let mut result = HashSet::new();
        let mut queue = VecDeque::new();

        result.insert(0);
        queue.push_back(0);

        while let Some(value) = queue.pop_front() {
            for button in &self.buttons {
                let mut current = Self::execute(button, value);

                if current.to_string().len() > 4 {
                    current = value;
                }

                if result.insert(current) {
                    queue.push_back(current);
                }
            }
        }

        let sum = result.iter().sum();
        return sum;
    }
}

pub fn run() {
    let day = Day05::try_new();
    println!("Day 05 - Part 1: {}", day.part1());
    println!("Day 05 - Part 2: {}", day.part2());
}
