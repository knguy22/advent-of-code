use std::fs;
use std::collections::HashMap;
use std::vec::Vec;

const INPUT_PATH: &str = "./files/day1.txt";

#[allow(dead_code)]
pub fn run() {
    let content: String = fs::read_to_string(INPUT_PATH).unwrap();
    let mut id_cnt = HashMap::new();

    // Count appearances of each id
    for line in content.lines() {
        let id = line.parse::<u32>().unwrap();
        let curr_val = match id_cnt.get(&id) {
            Some(val) => *val,
            None => 0
        };
        id_cnt.insert(id, curr_val + 1);
    }

    // Determine the three most common ids via sorting
    let mut id_vec = Vec::new();
    for (id, cnt) in &id_cnt {
        id_vec.push((cnt, id));
    }
    id_vec.sort();

    let least_common = id_vec[0].1 * id_vec[1].1 * id_vec[2].1;

    id_vec.reverse();
    let most_common = id_vec[0].1 * id_vec[1].1 * id_vec[2].1;

    println!("First Day 1 Answer (most common): {most_common}");
    println!("Second Day 1 Answer (least common): {least_common}");
}


