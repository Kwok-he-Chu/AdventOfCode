use crate::aoc_http_client::AocHttpClient;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Node {
    id: u32,
}

#[derive(Debug, Clone)]
struct Edge {
    from: Node,
    to: Node,
}

struct Graph {
    nodes: HashSet<Node>,
    edges: Vec<Edge>,
    neighbours: HashMap<Node, Vec<Node>>,
}

impl Graph {
    fn new() -> Self {
        Graph {
            nodes: HashSet::new(),
            edges: Vec::new(),
            neighbours: HashMap::new(),
        }
    }

    fn add_node(&mut self, id: u32) {
        self.nodes.insert(Node { id });
    }

    fn add_edge(&mut self, from_id: u32, to_id: u32) {
        let from = Node { id: from_id };
        let to = Node { id: to_id };

        self.add_node(from_id);
        self.add_node(to_id);

        self.edges.push(Edge { from, to });

        self.neighbours
            .entry(from)
            .or_insert_with(Vec::new)
            .push(to);
        self.neighbours
            .entry(to)
            .or_insert_with(Vec::new)
            .push(from);
    }

    fn parse_input(input: &str) -> Self {
        let mut graph = Graph::new();

        for line in input.lines() {
            let trimmed_string: Vec<&str> = line.split('-').collect();

            if trimmed_string.len() == 2 {
                if let Ok(from) = trimmed_string[0].trim().parse::<u32>() {
                    graph.add_node(from);

                    let nodes = trimmed_string[1].split(',');

                    for destination in nodes {
                        if let Ok(to) = destination.trim().parse::<u32>() {
                            graph.add_edge(from, to);
                        }
                    }
                }
            }
        }

        return graph;
    }

    fn bfs(&self, start: Node, target: Node) -> usize {
        let mut distances = HashMap::new();
        let mut queue = VecDeque::new();

        distances.insert(start, 0);
        queue.push_back(start);

        while let Some(node) = queue.pop_front() {
            let distance = distances[&node];

            if node == target {
                return distance;
            }

            if let Some(neighbors) = self.neighbours.get(&node) {
                for neighbor in neighbors {
                    if !distances.contains_key(neighbor) {
                        distances.insert(*neighbor, distance + 1);
                        queue.push_back(*neighbor);
                    }
                }
            }
        }

        panic!("Node not found.");
    }
}

struct Day06 {
    graph: Graph,
}

impl Day06 {
    fn try_new() -> Self {
        let client = AocHttpClient::new(6, 2026).expect("Failed to create client");
        let mut input = client
            .retrieve_file()
            .expect("Failed to retrieve file")
            .trim_end()
            .to_string();

        // input = "7-8
        // 6-9,8
        // 1-4,6
        // 5-7,6,2
        // 9-2,4
        // 3-1
        // 8-3"
        // .to_string();

        let graph = Graph::parse_input(&input);
        // for node in &graph.nodes {
        //     println!("Node {}: center {}", node.id, graph.bfs(*node));
        // }
        // for (node, neighbors) in &graph.neighbours {
        //     println!("{} -> {:?}", node.id, neighbors);
        // }

        return Day06 { graph };
    }

    fn part1(&self) -> u64 {
        let mut edges = self.graph.neighbours.clone();

        while edges.len() > 1 {
            let result: Vec<Node> = edges
                .iter()
                .filter(|(_, neighbors)| neighbors.len() != 4)
                .map(|(node, _)| *node)
                .collect();

            for source in result {
                if let Some(targets) = edges.remove(&source) {
                    for destination in targets {
                        if let Some(neighbors) = edges.get_mut(&destination) {
                            neighbors.retain(|neighbor| *neighbor != source);
                        }
                    }
                }
            }
        }

        let sum = edges.keys().next().expect("error not found").id as u64;

        return sum;
    }

    fn part2(&self) -> (i32, i32) {
        let target = Node { id: 2026 };

        let d1 = self.graph.bfs(Node { id: 1 }, target) as i32; // number of edges away from light 1
        let d2 = self.graph.bfs(Node { id: 2 }, target) as i32; // number of edges away from light 2
        let d3 = self.graph.bfs(Node { id: 3 }, target) as i32; // numbee of edges away from light 3

        // try every possible coordinate horizontally, and vertically
        for x in 0..=(47 + d1) {
            for y in 0..=(30 + d1) {
                // manhattan distance
                if (x - 47).abs() + (y - 30).abs() == d1
                    && (x - 29).abs() + (y - 59).abs() == d2
                    && (x - 56).abs() + (y - 35).abs() == d3
                {
                    return (x, y);
                }
            }
        }
        return (-1, -1);
    }
}

pub fn run() {
    let day = Day06::try_new();
    println!("Day 06 - Part 1: {}", day.part1());
    let p = day.part2();
    println!("Day 06 - Part 2: {}, {}", p.0, p.1);
}
