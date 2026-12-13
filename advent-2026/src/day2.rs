#[allow(dead_code)]
pub fn run() {
    let content = include_str!("../files/day2.txt");
    let color_order: String = String::from("roygbv");
    let distance = compute_distance(&color_order, &content);
    println!("Day 2, Part 1: {distance}");

    let best_color_order: String = String::from("rvbgyo"); // reverse order except r
    let best_content = reorder_content(&best_color_order, &content);
    let best_distance = compute_distance(&color_order, &best_content);
    println!("Day 2, Part 2: {best_distance}")
}

fn reorder_content(color_order: &str, content: &str) -> String {
    let mut new_content: Vec<char> = String::from(content).chars().collect();
    new_content.sort_by(|&a, &b| {
        let a_prio = color_order.find(a).unwrap_or(69);
        let b_prio = color_order.find(b).unwrap_or(69);
        return a_prio.cmp(&b_prio);
    });
    String::from_iter(new_content)
}

fn compute_distance(color_order: &str, content: &str) -> usize {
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

