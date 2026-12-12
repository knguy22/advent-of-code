use std::fs;
use std::cmp::max;
use itertools::Itertools;

const INPUT_PATH: &str = "./files/day2.txt";

#[allow(dead_code)]
pub fn run() {
    let content: String = fs::read_to_string(INPUT_PATH).unwrap();
    let color_order: String = String::from("roygbv");
    let distance = compute_distance(&color_order, &content);
    println!("First Day 2 Answer: {distance}");

    let best_distance = best_content_distance(&color_order, &content);
    println!("Second Day 2 Answer: {best_distance}")
}

fn best_content_distance(color_order: &String, content: &str) -> usize {
    let mut best_distance = 0;
    for perm in color_order.chars().permutations(color_order.len()).unique() {
        let order_perm = perm.iter().collect::<String>();
        let tmp_content = reorder_content(&order_perm, content);
        let tmp_distance = compute_distance(&color_order, &tmp_content);
        best_distance = max(best_distance, tmp_distance);
    }
    best_distance
}

fn reorder_content(color_order: &String, content: &str) -> String {
    let mut new_content: Vec<char> = String::from(content).chars().collect();
    new_content.sort_by(|&a, &b| {
        let a_prio = color_order.find(a).unwrap_or(69);
        let b_prio = color_order.find(b).unwrap_or(69);
        return a_prio.cmp(&b_prio);
    });
    String::from_iter(new_content)
}

fn compute_distance(color_order: &String, content: &str) -> usize {
    let mut distance: usize = 0;
    let mut curr_idx: usize = 0;

    for c in content.chars() {
        // must advance at least 1 distance per color/char, can't stay same place
        for i in 1..(color_order.len() + 1) {
            let cand_idx = (curr_idx + i) % color_order.len();
            if color_order.chars().nth(cand_idx).unwrap() == c {
                distance += i;
                curr_idx = cand_idx;
                break;
            }
        }
    }
    distance
}

