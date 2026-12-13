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
        let size_works = (0..size)
            .all( |offset| {
                let mut key_union: u32 = 0;
                for key in code.chars().skip(offset).step_by(size) {
                    key_union |= to_key(key);
                    if key_union.count_ones() > 1 {return false}
                }
                true
            });
        if size_works {
            return size
        }
    }
    code.len()
}

fn to_key(color: char) -> u32 {
    match color {
        'r' => 1 << 0,
        'o' => 1 << 1,
        'y' => 1 << 2,
        'g' => 1 << 3,
        'b' => 1 << 4,
        'v' => 1 << 5,
        '?' | '\n' => 0,
        _ => unreachable!()
    }
}

