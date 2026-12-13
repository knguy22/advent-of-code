use std::collections::HashSet;

#[allow(dead_code)]
pub fn run() {
    let input = include_str!("../files/day5.txt");
    let buttons: Vec<String> = input
        .split(" ")
        .map(|s| s.chars().filter(|&c| c != '\n').collect())
        .collect();

    let mut visited = HashSet::new();
    dfs(&buttons, &mut visited, 0, 0, true);
    let answer_1: u32 = visited.iter().sum();
    println!("Day 5 Answer 1: {}", answer_1);

    visited.clear();
    dfs(&buttons, &mut visited, 0, 0, false);
    let answer_2: u32 = visited.iter().sum();
    println!("Day 5 Answer 2: {}", answer_2);
}

fn dfs(buttons: &[String], visited: &mut HashSet<u32>, val: u32, depth: u32, max_depth_3: bool) {
    if !max_depth_3 && visited.get(&val).is_some() { return }
    visited.insert(val);
    if depth == 3 && max_depth_3 { return }
    for button in buttons {
        dfs(buttons, visited, dispatch_with_guard(button, val), depth + 1, max_depth_3);
    }
}

fn dispatch_with_guard(button: &str, val: u32) -> u32 {
    let new_val = dispatch(button, val);
    return if new_val <= 9999 {new_val} else {val}
}

fn dispatch(button: &str, mut val: u32) -> u32 {
    if button == "[bksp]" {
        return val / 10
    }
    else if button == "[oct]" {
        let mut new_val = 0;
        let mut i = 0;
        while val > 0 {
            new_val += (val % 8) * 10_u32.pow(i); // power 10 to convert
            val /= 8;
            i += 1;
        }
        return new_val
    }
    // [A->B]
    match button.find("->") {
        Some(idx) => {
            let a: u32 = button[1..idx].parse().unwrap();
            let b: u32 = button[(idx + 2)..(button.len() - 1)].parse().unwrap();
            if val == 0 && a == 0 {return b}

            let mut new_val = 0;
            let mut i = 0;
            while val > 0 {
                let used = if val % 10 == a {b} else {val % 10};
                new_val += used * 10_u32.pow(i);
                val /= 10;
                i += 1;
            }
            return new_val
        }
        None => ()
    }

    // [/A]
    if button.find('/').is_some() {
        let a: u32 = button[2..(button.len() - 1)].parse().unwrap();
        return val / a
    }

    // [*A]
    if button.find('*').is_some() {
        let a: u32 = button[2..(button.len() - 1)].parse().unwrap();
        return val * a
    }

    // [A]
    let a: u32 = button[1..(button.len() - 1)].parse().unwrap_or_else(|_| panic!("expected [A]; got {button}"));
    (val * 10) + a
}

