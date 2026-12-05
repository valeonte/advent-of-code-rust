use std::collections::BTreeSet;

// A square is its top left node, and its side length
fn get_node_squares(
    node: (usize, usize), nodes: &BTreeSet<(usize, usize)>, max_dim: usize
) -> Vec<((usize, usize), usize)> {
    let mut ret: Vec<((usize, usize), usize)> = Vec::new();
    for side in 1..(max_dim - node.0) {
        if nodes.contains(&(node.0 + side, node.1)) &&
        nodes.contains(&(node.0, node.1 + side)) &&
        nodes.contains(&(node.0 + side, node.1 + side)) {
            ret.push((node, side));
        }
    }

    ret
}


// A square is its top left node, and its side part1 and side part2
// *---
//    |      <-- This has part1 == 3, part2 == 2. Simple case is part1 == side, part2 == 0
//    *
fn get_node_squares2(
    node: (usize, usize), nodes: &BTreeSet<(usize, usize)>, max_dim: usize
) -> Vec<((usize, usize), usize, usize)> {
    let mut ret: Vec<((usize, usize), usize, usize)> = Vec::new();
    for part1 in 1..(max_dim - node.0) {
        for part2 in 0..(max_dim - node.1) {
            let node2 = (node.0 + part1, node.1 + part2);

            if part2 > node2.0 { continue; }
            let node3 = (node2.0 - part2, node2.1 + part1);

            if part1 > node3.0 || part2 > node3.1 { continue; }
            let node4 = (node3.0 - part1, node3.1 - part2);

            if nodes.contains(&node2) && nodes.contains(&node3) && nodes.contains(&node4) {
                ret.push((node, part1, part2));
            }
        }
    }

    ret
}

pub fn solve() {
    let input: &str = include_str!("../input/day03.txt");
    let mut nodes: BTreeSet<(usize, usize)> = BTreeSet::new();
     let mut max_dim: usize = 0;

    for (row_idx, line) in input.lines().enumerate() {
        if max_dim == 0 { max_dim = line.len(); }
        for (col_idx, ch) in line.chars().enumerate() {
            if ch != '.' {
                nodes.insert((row_idx, col_idx));
            }
        }
    }

    let mut square_count: usize = 0;
    for &node in nodes.iter() {
        for sq in get_node_squares(node, &nodes, max_dim) {
            println!("sq: {sq:#?}");
            square_count += 1;
        }
    }

    println!("Day 3 solution 1: {square_count}");


    let mut square_count2: usize = 0;
    for &node in nodes.iter() {
        for sq in get_node_squares2(node, &nodes, max_dim) {
            println!("sq: {sq:#?}");
            square_count2 += 1;
        }
    }

    println!("Day 3 solution 2: {square_count2}");
}
