use std::collections::HashSet;

#[allow(dead_code)]
pub fn run() {
    let input = include_str!("../files/day3.txt");
    let lines: Vec<String> = input.split("\n").map(|s| s.to_string()).collect();

    let mut by_row = vec![HashSet::new(); lines.len()];
    let mut coords = HashSet::new();
    let mut coords_vec = Vec::new();

    // Get coordinates for non-empty.
    for (i, line) in lines.iter().enumerate() {
        for (j, c) in line.chars().enumerate() {
            if c == '#' {
                by_row[i].insert(j);
                coords_vec.push((i, j));
                coords.insert((i, j));
            }
        }
    }

    let first_answer = count_squares(&coords, &coords_vec, &lines, true);
    println!("First Day 3 Answer: {first_answer}");

    let second_answer = count_squares(&coords, &coords_vec, &lines, false);
    println!("Second Day 3 Answer: {second_answer}");
}

fn count_squares(coords: &HashSet<(usize, usize)>, coords_vec: &[(usize, usize)], lines: &[String], no_rotate: bool) -> usize {
    let mut squares = HashSet::new();
    let dims = (lines.len(), lines[0].len());
    for (i, top_left) in coords_vec.iter().enumerate() {
        for top_right in coords_vec.iter().skip(i + 1) {
            if no_rotate && !(top_left.0 == top_right.0 && top_left.1 < top_right.1) {continue}

            let delta_1 = delta(top_left.0, top_left.1, top_right.0, top_right.1);

            let delta_2 = rotate(delta_1);
            let bot_right = match apply_delta(top_right.0, top_right.1, delta_2, dims) {
                Some(val) => val,
                None => continue
            };
            if coords.get(&bot_right).is_none() {continue}

            let delta_3 = rotate(delta_2);
            let bot_left = match apply_delta(bot_right.0, bot_right.1, delta_3, dims) {
                Some(val) => val,
                None => continue
            };
            if coords.get(&bot_left).is_none() {continue}

            let mut square: [(usize, usize); 4] = [*top_left, *top_right, bot_left, bot_right];
            square.sort();
            squares.insert((square[0], square[1], square[2], square[3]));
        }
    }

    squares.len()
}

fn delta(i: usize, j: usize, i2: usize, j2: usize) -> (i32, i32) {
    (i2 as i32 - i as i32, j2 as i32 - j as i32)
}

fn apply_delta(i: usize, j: usize, delta: (i32, i32), dims: (usize, usize)) -> Option<(usize, usize)> {
    let new_i = match usize::try_from(i as i32 + delta.0) {
        Ok(val) => val,
        Err(_) => return None
    };

    let new_j = match usize::try_from(j as i32 + delta.1) {
        Ok(val) => val,
        Err(_) => return None
    };

    if new_i >= dims.0 || new_j >= dims.1 {
        return None;
    }
    Some((new_i, new_j))
}

fn rotate(delta: (i32, i32)) -> (i32, i32) {
    (-delta.1, delta.0)
}
