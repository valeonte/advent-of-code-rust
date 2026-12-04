use std::collections::HashMap;

fn step_and_loc(ch: char, cur_idx: i32) -> (i32, i32) {
    let char_map = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);
    let char_loc = char_map[&ch];
    let dist = if char_loc > cur_idx {
        char_loc - cur_idx
    } else {
        6 - cur_idx + char_loc
    };
    (dist, char_loc)
}

pub fn solve() {
    let input = include_str!("../input/day02.txt");
    let mut avail: HashMap<char, i32> = HashMap::new();

    let mut cur_idx = 0;
    let mut running_sum = 0;

    for ch in input.chars() {
        *avail.entry(ch).or_insert(0) += 1;
        let (dist, next_idx) = step_and_loc(ch, cur_idx);

        running_sum += dist;
        cur_idx = next_idx;
        // println!("Char {ch} - {char_loc} - {cur_idx} - {running_sum}")
    }

    println!("Day 2 solution 1: {running_sum}");

    let idx_map = HashMap::from([
        (0, 'r'),
        (1, 'o'),
        (2, 'y'),
        (3, 'g'),
        (4, 'b'),
        (5, 'v')
    ]);

    cur_idx = 0;
    running_sum = 0;
    loop {
        let mut moved = false;
        for i in 0..=5 {
            let mut new_idx = cur_idx - i;
            if new_idx < 0 { new_idx += 6; }

            let best_char = idx_map[&new_idx];

            if avail.get(&best_char).copied().unwrap_or(0) == 0 {
                continue;
            }
            let (dist, next_idx) = step_and_loc(best_char, cur_idx);

            running_sum += dist;
            cur_idx = next_idx;
            moved = true;
            *avail.entry(best_char).or_insert(0) -= 1;
            break
        }
        if !moved { break }
    }

    println!("Day 2 solution 2: {running_sum}");
}
