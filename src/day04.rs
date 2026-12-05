use std::collections::{BTreeSet, HashSet};
use itertools::Itertools;


#[allow(dead_code)]
fn check_instructions(instructions: &Vec<char>, barcode: &str) -> bool {
    let mut instr_idx = 0;

    for ch in barcode.chars() {
        if ch != '?' && ch != instructions[instr_idx] {
            return false;
        }
        instr_idx += 1;
        if instr_idx >= instructions.len() { instr_idx = 0; }
    }
    return true;
}


fn solve_barcode(barcode: &str) -> usize {
    let unique_colours: BTreeSet<char> = barcode.chars().filter(|&c| c != '?').collect();
    println!("Barcode: {barcode}");

    let mut cur_length = unique_colours.len();
    if cur_length < 2 {
        println!("Single character instruction");
        return 1;
    }

    loop {
        let mut found = true;
        let mut instructions: Vec<char> = vec!['?'; cur_length];
        for (i, ch) in barcode.chars().enumerate() {
            if ch == '?' { continue; }

            let instr_pos = i % cur_length;
            if instructions[instr_pos] == '?' {
                instructions[instr_pos] = ch;
            } else if instructions[instr_pos] != ch {
                println!("Mismatch at barcode idx {i}, cur_length {cur_length}, instr_pos {instr_pos}");
                found = false;
                break
            }
        }
        if found {
            let instruct: String = instructions.iter().collect();
            println!("Found instructions {instruct}");
            return cur_length;
        }

        cur_length += 1;
    }
}


pub fn solve() {
    let input: &str = include_str!("../input/day04.txt");

    let mut ret: usize = 0;

    for barcode in input.lines() {
        ret += solve_barcode(barcode);
    }

    println!("Day 4 solution 1: {ret}");

    let big_barcode: String = input.lines().collect();
    println!("Big barcode: {big_barcode}");
    ret = solve_barcode(&big_barcode);

    println!("Day 4 solution 2: {ret}");
}


#[allow(dead_code)]
pub fn solve_old() {
    let input: &str = include_str!("../input/day04.txt");

    let mut ret: usize = 0;

    for barcode in input.lines() {
        let unique_colours: BTreeSet<char> = barcode.chars().filter(|&c| c != '?').collect();
        // println!("Barcode: {barcode}, unique colours: {unique_colours:#?}");

        let mut cur_length = unique_colours.len();
        if cur_length < 2 {
            ret += 1;
            continue;
        }

        loop {
            let mut found = false;
            for combo in (0..cur_length)
                .map(|_| unique_colours.iter().copied())
                .multi_cartesian_product()
            {
                // Skip combinations that don't include every character in `unique_colours`
                let distinct_count = combo.iter().copied().collect::<HashSet<_>>().len();
                if distinct_count < unique_colours.len() {
                    continue;
                }

                if check_instructions(&combo, barcode) {
                    found = true;
                    ret += combo.len();

                    println!("For barcode {barcode} found instructions {combo:#?}");
                    break;
                }
            }
            if found {
                break
            }
            cur_length += 1;
            println!("Bumping length to {cur_length}");
        }

    }

    println!("Day 4 solution 1: {ret}");

}
