#[allow(dead_code)]
pub fn run() {
    let input = include_str!("../files/day4.txt");

    let lines: Vec<String> = input.split("\n").map(|s| s.to_string()).collect();
    let answer_1 = lines.iter().fold(0, |acc, line| acc + minimized_len(line));
    println!("First day 4 answer: {answer_1}");

    let long_code: String = input.chars().filter(|c| *c != '\n').collect();
    let answer_2 = minimized_len(&long_code);
    println!("Second day 4 answer: {answer_2}");
}

fn minimized_len(code: &str) -> usize {
    for size in 1..code.len() {
        if pattern_fits(code, size) {return size}
    }
    code.len()
}

fn pattern_fits(code: &str, size: usize) -> bool {
    let mut slots = vec!['?'; size];
    for (i, c) in code.chars().enumerate() {
        if c == '?' {continue;}
        if slots[i % size] != '?' && slots[i % size] != c {
            return false;
        }
        slots[i % size] = c;
    }
    true
}

