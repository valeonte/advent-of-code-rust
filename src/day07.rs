
use std::collections::{HashMap, HashSet};

use regex::Regex;


pub fn solve() {
    let input: &str = include_str!("../input/day07.txt");

    let node_loc = Regex::new(r"^(\w+) is at (\d+),(\d+)$").unwrap();
    let node_rel = Regex::new(r"^(\w+) is (\+|-)(\d+),(\+|-)(\d+) from (\w+)$").unwrap();
    let node_bet = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

    let mut locations: HashMap<String, (i32, i32)> = HashMap::new();
    let mut processed: HashSet<usize> = HashSet::new();

    let (mut pass, mut changes): (u32, u32) = (0, 0);

    while pass == 0 || changes > 0 {
        pass += 1; changes = 0;
        for (rowno, row) in input.trim().lines().enumerate() {
            if let Some(loc) = node_loc.captures(row) {
                if locations.contains_key(&loc[1]) { continue; }
                let x: i32 = loc[2].parse().unwrap();
                let y: i32 = loc[3].parse().unwrap();
                locations.insert(loc[1].to_string(), (x, y));

                processed.insert(rowno);
                changes += 1;
            } else if let Some(loc) = node_rel.captures(row) {
                if locations.contains_key(&loc[1]) && locations.contains_key(&loc[6])
                   || !locations.contains_key(&loc[1]) && !locations.contains_key(&loc[6]) 
                { continue; }
                
                let mut dx: i32 = loc[3].parse().unwrap();
                if &loc[2] == "-" { dx = -dx; }
                let mut dy: i32 = loc[5].parse().unwrap();
                if &loc[4] == "-" { dy = -dy; }

                if locations.contains_key(&loc[6]) {
                    let x: i32 = locations[&loc[6]].0 + dx;
                    let y: i32 = locations[&loc[6]].1 + dy;
                    locations.insert(loc[1].to_string(), (x, y));
                } else if locations.contains_key(&loc[1]) {
                    let x: i32 = locations[&loc[1]].0 - dx;
                    let y: i32 = locations[&loc[1]].1 - dy;
                    locations.insert(loc[6].to_string(), (x, y));
                } else { continue; }

                processed.insert(rowno);
                changes += 1;
            } else if let Some(loc) = node_bet.captures(row) {
                if locations.contains_key(&loc[1])
                   && locations.contains_key(&loc[2])
                   && locations.contains_key(&loc[3])
                { continue; }
                if !locations.contains_key(&loc[1])
                   && locations.contains_key(&loc[2])
                   && locations.contains_key(&loc[3]) {

                    let (x1, y1) = (locations[&loc[2]].0, locations[&loc[2]].1);
                    let (x2, y2) = (locations[&loc[3]].0, locations[&loc[3]].1);

                    let x = x1 + (x2 - x1)/2;
                    let y = y1 + (y2 - y1)/2;

                    locations.insert(loc[1].to_string(), (x, y));
                } else if locations.contains_key(&loc[1])
                   && !locations.contains_key(&loc[2])
                   && locations.contains_key(&loc[3]) {

                    let (x0, y0) = (locations[&loc[1]].0, locations[&loc[1]].1);
                    let (x2, y2) = (locations[&loc[3]].0, locations[&loc[3]].1);

                    let x1 = x2 - 2*(x2 - x0);
                    let y1 = y2 - 2*(y2 - y0);

                    locations.insert(loc[2].to_string(), (x1, y1));
                } else if locations.contains_key(&loc[1])
                   && locations.contains_key(&loc[2])
                   && !locations.contains_key(&loc[3]) {

                    let (x0, y0) = (locations[&loc[1]].0, locations[&loc[1]].1);
                    let (x1, y1) = (locations[&loc[2]].0, locations[&loc[2]].1);

                    let x2 = x1 - 2*(x1 - x0);
                    let y2 = y1 - 2*(y1 - y0);

                    locations.insert(loc[3].to_string(), (x2, y2));
                } else { continue; }

                processed.insert(rowno);
                changes += 1;
            }
        }
        println!("Loop {pass}, {changes} changes");
    }

    println!("Day 7 solution 1: {},{}", locations["SHOVEL"].0, locations["SHOVEL"].1);

    println!("{} locations found from {}/{} lines", locations.len(), processed.len(), input.lines().count());



// 1. Collect all remaining equations (and verify every line matched a regex)
    #[derive(Clone)]
    struct Eq {
        terms: Vec<(String, i128)>,
        rhs_x: i128,
        rhs_y: i128,
    }

    let mut eqs: Vec<Eq> = Vec::new();
    let mut adj: HashMap<String, Vec<usize>> = HashMap::new();

    for (rowno, row) in input.trim().lines().enumerate() {
        if processed.contains(&rowno) {
            continue;
        }
        if let Some(loc) = node_rel.captures(row) {
            let mut dx: i128 = loc[3].parse().unwrap();
            if &loc[2] == "-" { dx = -dx; }
            let mut dy: i128 = loc[5].parse().unwrap();
            if &loc[4] == "-" { dy = -dy; }

            let raw = [(loc[1].to_string(), 1), (loc[6].to_string(), -1)];
            let (mut terms, mut rx, mut ry) = (Vec::new(), dx, dy);
            for (name, coeff) in raw {
                if let Some(&(kx, ky)) = locations.get(&name) {
                    rx -= coeff * (kx as i128);
                    ry -= coeff * (ky as i128);
                } else {
                    terms.push((name, coeff));
                }
            }
            if !terms.is_empty() {
                let eq_idx = eqs.len();
                for (name, _) in &terms {
                    adj.entry(name.clone()).or_default().push(eq_idx);
                }
                eqs.push(Eq { terms, rhs_x: rx, rhs_y: ry });
            }
        } else if let Some(loc) = node_bet.captures(row) {
            let raw = [
                (loc[1].to_string(), 2),
                (loc[2].to_string(), -1),
                (loc[3].to_string(), -1),
            ];
            let (mut terms, mut rx, mut ry) = (Vec::new(), 0, 0);
            for (name, coeff) in raw {
                if let Some(&(kx, ky)) = locations.get(&name) {
                    rx -= coeff * (kx as i128);
                    ry -= coeff * (ky as i128);
                } else {
                    terms.push((name, coeff));
                }
            }
            if !terms.is_empty() {
                let eq_idx = eqs.len();
                for (name, _) in &terms {
                    adj.entry(name.clone()).or_default().push(eq_idx);
                }
                eqs.push(Eq { terms, rhs_x: rx, rhs_y: ry });
            }
        } else {
            println!("UNMATCHED LINE {}: {}", rowno, row);
        }
    }

    // 2. BFS from "X"
    let mut var_idx: HashMap<String, usize> = HashMap::new();
    let mut used_eqs: HashSet<usize> = HashSet::new();
    let mut queue = std::collections::VecDeque::new();

    var_idx.insert("X".to_string(), 0);
    queue.push_back("X".to_string());

    while let Some(var) = queue.pop_front() {
        if let Some(eq_list) = adj.get(&var) {
            for &ei in eq_list {
                if used_eqs.insert(ei) {
                    for (other_var, _) in &eqs[ei].terms {
                        if !var_idx.contains_key(other_var) {
                            let next_id = var_idx.len();
                            var_idx.insert(other_var.clone(), next_id);
                            queue.push_back(other_var.clone());
                        }
                    }
                }
            }
        }
    }

    println!("X component: {} equations, {} unknowns", used_eqs.len(), var_idx.len());

    // 3. Rational RREF using (numerator, denominator) pairs so singular sub-blocks don't crash
    fn gcd(mut a: i128, mut b: i128) -> i128 {
        a = a.abs();
        b = b.abs();
        while b != 0 {
            let t = b;
            b = a % b;
            a = t;
        }
        a
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Rat(i128, i128); // (num, den > 0)
    
    impl Rat {
        fn new(n: i128, d: i128) -> Self {
            if n == 0 { return Rat(0, 1); }
            let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
            let g = gcd(n, d);
            Rat(n / g, d / g)
        }
        fn sub(self, o: Self) -> Self { Rat::new(self.0 * o.1 - o.0 * self.1, self.1 * o.1) }
        fn mul(self, o: Self) -> Self { Rat::new(self.0 * o.0, self.1 * o.1) }
        fn div(self, o: Self) -> Self { Rat::new(self.0 * o.1, self.1 * o.0) }
    }

    let n = var_idx.len();
    let mut mat: Vec<Vec<Rat>> = Vec::new();
    for &ei in &used_eqs {
        let mut r = vec![Rat(0, 1); n + 2];
        for (name, coeff) in &eqs[ei].terms {
            let idx = var_idx[name];
            r[idx] = Rat::new(r[idx].0 + coeff, 1);
        }
        r[n] = Rat::new(eqs[ei].rhs_x, 1);
        r[n + 1] = Rat::new(eqs[ei].rhs_y, 1);
        mat.push(r);
    }

    // Gauss-Jordan RREF skipping free-variable columns cleanly
    let mut pivot_row = 0;
    for col in 0..n {
        if let Some(found) = (pivot_row..mat.len()).find(|&r| mat[r][col].0 != 0) {
            mat.swap(pivot_row, found);
            let pval = mat[pivot_row][col];
            for j in col..=(n + 1) {
                mat[pivot_row][j] = mat[pivot_row][j].div(pval);
            }
            for i in 0..mat.len() {
                if i != pivot_row && mat[i][col].0 != 0 {
                    let factor = mat[i][col];
                    for j in col..=(n + 1) {
                        let sub_val = factor.mul(mat[pivot_row][j]);
                        mat[i][j] = mat[i][j].sub(sub_val);
                    }
                }
            }
            pivot_row += 1;
        }
    }

    // Row 0 must have 1 in col 0 ("X") and 0 in all other variable columns 1..n
    assert_eq!(mat[0][0], Rat(1, 1), "X is not uniquely determined");
    for col in 1..n {
        assert_eq!(mat[0][col].0, 0, "X still depends on free variable {}", col);
    }
    assert_eq!(mat[0][n].1, 1);
    assert_eq!(mat[0][n + 1].1, 1);

    println!("Day 7 solution 2: {},{}", mat[0][n].0, mat[0][n + 1].0);
}
