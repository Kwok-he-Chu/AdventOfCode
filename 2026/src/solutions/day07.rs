use std::collections::HashMap;

use crate::aoc_http_client::AocHttpClient;

#[derive(Debug, Clone)]
enum NodeType {
    At { location: (i32, i32) },
    Between { name_a: String, name_b: String },
    From { location: (i32, i32), name: String },
}

#[derive(Debug, Clone)]
struct Node {
    name: String,
    node_type: NodeType,
}

impl Node {
    fn parse(line: &str) -> Option<Self> {
        let (name, remainder) = line.split_once(" is ")?;

        let name = name.trim().to_string();
        let remainder = remainder.trim();

        // input: Z is at 1,1
        if let Some(coords) = remainder.strip_prefix("at ") {
            let (x, y) = coords.split_once(',')?;

            return Some(Node {
                name,
                node_type: NodeType::At {
                    location: (x.trim().parse().ok()?, y.trim().parse().ok()?),
                },
            });
        }

        // input: Z is between A and B
        if let Some(names) = remainder.strip_prefix("between ") {
            let (a, b) = names.split_once(" and ")?;

            return Some(Node {
                name,
                node_type: NodeType::Between {
                    name_a: a.trim().to_string(),
                    name_b: b.trim().to_string(),
                },
            });
        }

        // input from: Z is +1,-1 from A
        if let Some((offset, source)) = remainder.split_once(" from ") {
            let (x, y) = offset.split_once(',')?;

            return Some(Node {
                name,
                node_type: NodeType::From {
                    location: (x.trim().parse().ok()?, y.trim().parse().ok()?),
                    name: source.trim().to_string(),
                },
            });
        }

        panic!("error parsing");
    }
}

struct Day07 {
    nodes: Vec<Node>,
}

impl Day07 {
    fn try_new() -> Self {
        let client = AocHttpClient::new(7, 2026).expect("Failed to create client");
        let input = client
            .retrieve_file()
            .expect("Failed to retrieve file")
            .trim_end()
            .to_string();

        //         input = "
        //         A is at 10606,13707
        // B is +17,-161 from A
        // C is -91,+60 from D
        // E is at 10379,13888
        // G is +0,-0 from H
        // SHOVEL is between F and C
        // F is at 9960,13817
        // D is between E and B
        //         ".to_string();

        let nodes: Vec<Node> = input
            .lines()
            .filter_map(|line| {
                //println!("Parsing: {:?}", line);
                Node::parse(line)
            })
            .collect();

        return Day07 { nodes };
    }

    // fn find_node(&self, name: &str) -> Option<&Node> {
    //     self.nodes.iter().find(|node| node.name == name)
    // }

    fn visit(&self, name: &str, seen: &mut HashMap<String, (i32, i32)>) -> Option<(i32, i32)> {
        if let Some(&location) = seen.get(name) {
            return Some(location);
        }

        let mut result = None;

        for node in &self.nodes {
            if node.name != name {
                continue;
            }

            match &node.node_type {
                NodeType::At { location } => {
                    result = Some(*location);
                }

                NodeType::Between { name_a, name_b } => {
                    let (ax, ay) = self.visit(name_a, seen).unwrap();
                    let (bx, by) = self.visit(name_b, seen).unwrap();

                    result = Some(((ax + bx) / 2, (ay + by) / 2));
                }

                NodeType::From { location, name } => {
                    let (x, y) = self.visit(name, seen).unwrap();

                    result = Some((x + location.0, y + location.1));
                }
            }

            break;
        }

        if let Some(location) = result {
            seen.insert(name.to_string(), location);
        }

        return result;
    }

    fn part1(&self) -> (i32, i32) {
        /*

                    [0] =
        {name:"A", node_type:At{location:(10606, 13707)}}
        name =
        "A"
        node_type =
        At{location:(10606, 13707)}
        [1] =
        {name:"E", node_type:At{location:(10379, 13888)}}
        [2] =
        {name:"SHOVEL", node_type:Between{name_a:"F", name_b:"C"}}
        [3] =
        {name:"F", node_type:At{location:(9960, 13817)}}
        [4] =
        {name:"D", node_type:Between{name_a:"E", name_b:"B"}}
        name =
        "D"
        node_type =
        Between{name_a:"E", name_b:"B"} */

        let mut seen = HashMap::new();

        return self.visit("SHOVEL", &mut seen).unwrap();
    }

    fn part2(&self) -> (i32, i32) {
        return (-1, -1);
    }
}

pub fn run() {
    let day = Day07::try_new();
    let a = day.part1();
    println!("Day 07 - Part 1: {},{}", a.0, a.1);
    let b = day.part2();
    println!("Day 07 - Part 2: {},{}", b.0, b.1);
}
