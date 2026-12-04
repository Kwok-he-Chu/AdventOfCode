use std::collections::HashSet;

use crate::aoc_http_client::AocHttpClient;

struct Day03 {
    grid: Vec<Vec<char>>,
}

impl Day03 {
    fn try_new() -> Self {
        let client = AocHttpClient::new(3, 2026).expect("Failed to create client");
        let mut input = client
            .retrieve_file()
            .expect("Failed to retrieve file")
            .trim_end()
            .to_string();

        //         input = "#####
        // #####
        // #####
        // #####
        // #####".to_string();

        //         input = "#######
        // #######
        // #######
        // #######
        // #######
        // #######
        // #######"
        //             .to_string();

        let mut grid = Self::parse_input_to_grid(&input);

        Day03 { grid }
    }

    fn find(grid: &[Vec<char>], x: usize, y: usize) -> Option<char> {
        return grid.get(y)?.get(x).copied();
    }

    fn find_square(start: (usize, usize), end: (usize, usize)) -> Vec<(usize, usize)> {
        let mut result = Vec::new();

        for y in start.1..=end.1 {
            for x in start.0..=end.0 {
                result.push((x, y));
            }
        }

        return result;
    }

    fn parse_input_to_grid(input: &str) -> Vec<Vec<char>> {
        input.lines().map(|line| line.chars().collect()).collect()
    }

    fn part1(&self) -> u64 {
        let mut sum: u64 = 0;
        for y in 0..self.grid.len() {
            for x in 0..self.grid[y].len() {
                if !(Self::find(&self.grid, x, y) == Some('#')) {
                    continue;
                }

                for b in y + 1..self.grid.len() {
                    for a in x + 1..self.grid[b].len() {
                        // square, not rectangles-check :)
                        if a - x != b - y {
                            continue;
                        }

                        let square = [(x, y), (a, y), (x, b), (a, b)];

                        // if square has all '#' in the grid, then sum+1
                        if square
                            .iter()
                            .all(|&(sx, sy)| Self::find(&self.grid, sx, sy) == Some('#'))
                        {
                            sum += 1;
                        }
                    }
                }
            }
        }

        return sum;
    }

    fn part2(&self) -> u64 {
        let mut squares = HashSet::new();

        // compute a 2d grid with # only,
        // todo: move this to separate util function so I can reuse where c = 'any char'
        let coordinates: Vec<(isize, isize)> = self
            .grid
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter(|(_, &c)| c == '#')
                    .map(move |(x, _)| (x as isize, y as isize))
            })
            .collect();

        for &(x, y) in &coordinates {
            for &(a, b) in &coordinates {
                if x == a && y == b {
                    continue;
                }

                let dx = a - x;
                let dy = b - y;

                // calculate the other 2 corners
                let c = (x - dy, y + dx);
                let d = (a - dy, b + dx);

                // check if coords are within grid bvounds
                // TODO: move this to separate util function later
                // if c.0 < 0 || c.1 < 0 || d.0 < 0 || d.1 < 0 {
                //     continue;
                // }

                let (cx, cy) = (c.0 as usize, c.1 as usize);
                let (dx, dy) = (d.0 as usize, d.1 as usize);

                // check if both corners are a square == '#'
                if Self::find(&self.grid, cx, cy) == Some('#')
                    && Self::find(&self.grid, dx, dy) == Some('#')
                {
                    let mut square = [
                        (x as usize, y as usize),
                        (a as usize, b as usize),
                        (cx, cy),
                        (dx, dy),
                    ];

                    // sort coords so we dont count the smae square twice
                    square.sort();
                    squares.insert(square);
                }
            }
        }

        return squares.len() as u64;
    }
}

pub fn run() {
    let day = Day03::try_new();
    println!("Day 03 - Part 1: {}", day.part1());
    println!("Day 03 - Part 2: {}", day.part2());
}
