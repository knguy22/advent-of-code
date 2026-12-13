use std::collections::HashMap;
use std::vec::Vec;

#[allow(dead_code)]
pub fn run() {
    let content = include_str!("../files/day1.txt");
    let mut id_cnt = HashMap::new();

    // Count appearances of each id
    for line in content.lines() {
        let id: u32 = line.parse().unwrap();
        *id_cnt.entry(id).or_insert(0) += 1
    }

    // Determine the three most common ids via sorting
    let mut id_vec: Vec<(u32, u32)> = id_cnt.iter().map(|(&id, &cnt)| (cnt, id)).collect();
    id_vec.sort();
    let least_common = id_vec[0].1 * id_vec[1].1 * id_vec[2].1;
    id_vec.reverse();
    let most_common = id_vec[0].1 * id_vec[1].1 * id_vec[2].1;

    println!("Day 1, Part 1: {most_common}");
    println!("Day 1, Part 2: {least_common}");
}

