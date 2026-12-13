use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::BinaryHeap;
use std::cmp::Reverse;
use std::u32;

type Graph = HashMap<u32, HashSet<u32>>;

#[allow(dead_code)]
pub fn run() {
    let input = include_str!("../files/day6.txt");
    let graph = parse(&input);
    let answer_1 = part_1(&graph);
    println!("Day 6, Part 1: {}", answer_1);
}

fn part_1(graph: &Graph) -> u32 {
    let mut least_dist = u32::MAX;
    let mut least_src = u32::MAX;
    for (&src, _) in graph.iter() {
        let curr_dist = dijkstra(&graph, src);
        if curr_dist < least_dist {
            least_dist = curr_dist;
            least_src = src;
        }
    }
    least_src
}

fn parse(input: &str) -> Graph {
    let mut graph = HashMap::new();
    // A-B,C,D
    for line in input.lines().map(|s| s.to_string()) {
        let dash_idx = line.find('-').unwrap();
        let node: u32 = line[0..dash_idx].parse().unwrap();
        let conns: Vec<u32> = line[(dash_idx + 1)..].split(',').map(|c| c.parse().unwrap()).collect();

        for conn in conns {
            graph.entry(node).or_insert(HashSet::new()).insert(conn);
            graph.entry(conn).or_insert(HashSet::new()).insert(node);
        }
    }
    graph
}

fn dijkstra(graph: &Graph, src: u32) -> u32 {
    let mut heap = BinaryHeap::new();
    let mut dist = HashMap::new();

    // init
    for dst in graph.get(&src).unwrap() {
        heap.push(Reverse((1, dst)));
    }

    while let Some(Reverse((curr_dist, curr))) = heap.pop() {
        let best_dist = dist.entry(curr).or_insert(u32::MAX);
        if *best_dist <= curr_dist {continue}
        *best_dist = curr_dist;

        for dst in graph.get(&curr).unwrap() {
            heap.push(Reverse((curr_dist + 1, dst)));
        }
    }

    dist.iter().fold(0, |acc, (_node, dist)| acc + dist)
}

