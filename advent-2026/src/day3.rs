use std::collections::HashSet;

#[allow(dead_code)]
pub fn run() {
    let input = include_str!("../files/day3.txt");
    let lines: Vec<String> = input.split("\n").map(|s| s.to_string()).collect();

    let mut by_row = vec![HashSet::new(); lines.len()];

    // Get coordinates for non-empty.
    for (i, line) in lines.iter().enumerate() {
        for (j, c) in line.chars().enumerate() {
            if c == '#' {
                by_row[i].insert(j);
            }
        }
    }

    let mut total = 0;
    for (t, raw_row) in by_row.iter().enumerate() {
        let mut row: Vec<usize> = raw_row.iter().copied().collect();
        row.sort();

        // Choose top-left and top-right coords
        for (l_idx, l) in row.iter().enumerate() {
            for r in row.iter().skip(l_idx + 1) {
                let sqr_len = r - l;
                if t + sqr_len >= by_row.len() {
                    break;
                }

                let bot_row = &by_row[t + sqr_len];
                if bot_row.get(&l).is_some() && bot_row.get(&r).is_some() {
                    total += 1;
                }
            }
        }
    }
    println!("First Day 3 Answer: {total}");
}
