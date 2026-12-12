use std::collections::{HashMap, HashSet};

fn walk_the_side(
    corner: u32,
    next_to_corner: u32,
    conn: &HashMap<u32, Vec<u32>>,
    max_length: u32,
) -> (u32, u32, Vec<u32>) {
    let mut cur_node: u32 = corner;
    let mut next_node: u32 = next_to_corner;
    let mut side: Vec<u32> = Vec::new();
    side.push(cur_node);

    // Then walk a side, to work out the length
    let mut length: u32 = 1;
    loop {
        side.push(next_node);
        length += 1;
        if length >= max_length {
            return (length, next_node, side);
        }

        let next_conns = &conn[&next_node];
        if next_conns.len() == 2 {
            // opposite corner, done!
            return (length, next_node, side);
        }
        for next_conn in next_conns {
            if next_conn != &cur_node && conn[next_conn].len() < 4 {
                cur_node = next_node;
                next_node = *next_conn;
                break;
            }
        }
    }
}

fn walk_through_the_cube(
    start_node: u32,
    conn: &HashMap<u32, Vec<u32>>,
    max_length: u32,
) -> (u32, Vec<u32>) {
    let mut banlist: HashSet<u32> = HashSet::new();

    let mut cur_node: u32 = start_node;
    let mut next_node: u32 = 0;
    let mut row: Vec<u32> = Vec::new();
    row.push(cur_node);

    // cur_node starts at the side. The correct next is the one with 4 connections.
    // The others we add to banlist, to allow us to move forward
    for &c in &conn[&cur_node] {
        if conn[&c].len() == 3 {
            banlist.insert(c);
        } else if conn[&c].len() == 4 {
            next_node = c;
        }
    }

    let mut length: u32 = 2;
    while length < max_length {
        row.push(next_node);
        let mut new_next_node: u32 = 0;
        for &c in &conn[&next_node] {
            // not going back
            if c == cur_node {
                continue;
            }

            // We examine all connection of potential next, to see if linked to banned.
            // If so, we add to banned, if not, it is the next
            let mut is_banned = false;
            for &cc in &conn[&c] {
                if banlist.contains(&cc) {
                    is_banned = true;
                    break;
                }
            }
            if is_banned {
                banlist.insert(c);
            } else {
                new_next_node = c;
            }
        }
        if new_next_node == 0 {
            println!("Something is seriously off")
        }
        assert_ne!(new_next_node, 0);
        cur_node = next_node;
        next_node = new_next_node;
        length += 1;
    }

    return (next_node, row);
}

pub fn solve() {
    let input: &str = include_str!("../input/day06.txt");

    let mut conn: HashMap<u32, Vec<u32>> = HashMap::new();

    for row in input.trim().lines() {
        let parts: Vec<&str> = row.split('-').collect();
        let light: u32 = parts[0].parse().unwrap();
        for other_light_str in parts[1].split(',') {
            let other_light = other_light_str.parse().unwrap();
            conn.entry(light).or_default().push(other_light);
            conn.entry(other_light).or_default().push(light);
        }
    }

    // Spotting a corner
    let mut corner: u32 = 0;
    let (mut next_to_corner, mut next_to_corner2): (u32, u32) = (0, 0);
    for (node, conns) in conn.iter() {
        if conns.len() == 2 {
            corner = *node;
            next_to_corner = conns[0];
            next_to_corner2 = conns[1];
            break;
        }
    }
    println!("Corner: {corner}");

    // finding the length
    let (length, next_node, _) = walk_the_side(corner, next_to_corner, &conn, 100000000);
    println!("Length: {length} to: {next_node}");

    let max_length = length / 2 + 1;
    let (half_way, mid_side_node, _) = walk_the_side(corner, next_to_corner, &conn, max_length);
    println!("Half-way: {half_way} node: {mid_side_node}");

    let (mid_node, _) = walk_through_the_cube(mid_side_node, &conn, max_length);
    println!("Day 6 solution 1: {mid_node}");

//====================================================================//

    let (_, _, side1) = walk_the_side(corner, next_to_corner, &conn, length);

    let mut grid: Vec<Vec<u32>> = vec![side1.clone()];
    let mut visited: HashSet<u32> = side1.into_iter().collect();

    for r in 1..(length as usize) {
        let mut next_row = Vec::with_capacity(length as usize);
        for c in 0..(length as usize) {
            let above = grid[r - 1][c];
            let &below = conn[&above]
                .iter()
                .find(|&&n| !visited.contains(&n))
                .unwrap();
            next_row.push(below);
            visited.insert(below);
        }
        grid.push(next_row);
    }

    let mut pos: HashMap<u32, (i64, i64)> = HashMap::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &light) in row.iter().enumerate() {
            if matches!(light, 1 | 2 | 3 | 2026) {
                pos.insert(light, (r as i64, c as i64));
            }
        }
    }

    let (r1, c1) = pos[&1];
    let (r2, c2) = pos[&2];
    let (r3, c3) = pos[&3];
    let (r_target, c_target) = pos[&2026];

    // All 8 symmetries (4 rotations x 2 flips)
    let transforms: [(i64, i64, i64, i64); 8] = [
        (1, 0, 0, 1),
        (0, -1, 1, 0),
        (-1, 0, 0, -1),
        (0, 1, -1, 0),
        (-1, 0, 0, 1),
        (1, 0, 0, -1),
        (0, 1, 1, 0),
        (0, -1, -1, 0),
    ];

    for (a, b, d, e) in transforms {
        let map_pt = |r: i64, c: i64| {
            (
                47 + a * (r - r1) + b * (c - c1),
                30 + d * (r - r1) + e * (c - c1),
            )
        };

        if map_pt(r2, c2) == (29, 59) && map_pt(r3, c3) == (56, 35) {
            let (x, y) = map_pt(r_target, c_target);
            println!("Day 6 solution 2: {},{}", x, y);
            break;
        }
    }
}
