use std::collections::HashMap;

pub fn solve() {
    let input = include_str!("../input/day01.txt");
    let mut counts: HashMap<&str, i32> = HashMap::new();
    
    for line in input.lines() {
        *counts.entry(line).or_insert(0) += 1;
    }

    let mut ranked: Vec<_> = counts.iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(a.1));

    let mut answer1 = 1;
    for (key, count) in ranked.into_iter().take(3) {
        println!("{key}: {count}");
        answer1 *= key.parse::<i32>().expect("expected an integer");
    }

    println!("Day 1 solution 1: {}", answer1);

    let mut ranked2: Vec<_> = counts.iter().collect();
    ranked2.sort_by(|a, b| b.1.cmp(a.1).reverse());

    let mut answer2 = 1;
    for (key, count) in ranked2.into_iter().take(3) {
        println!("{key}: {count}");
        answer2 *= key.parse::<i32>().expect("expected an integer");
    }

    println!("Day 1 solution 2: {}", answer2);
}
