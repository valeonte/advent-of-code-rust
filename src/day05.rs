use std::collections::{HashSet, VecDeque};
use itertools::Itertools;


fn press_button(button: &str, cur_value: u32) -> u32 {
    if button == "[bksp]" {
        if cur_value < 10 { return 0; }
        return cur_value / 10;
    } else if button == "[oct]" {
        let mut ret: u32 = 0;
        let mut pos = 1;
        let mut remaining = cur_value;
        while remaining > 0 {
            let oct_digit = remaining % 8;
            ret += pos * oct_digit;
            pos *= 10;
            remaining = remaining / 8;
        }

        return ret;
    } else if button.len() == 3 {
        return cur_value * 10 + button.chars().nth(1).unwrap().to_digit(10).unwrap();
    } else if button.len() == 4 {
        let op = button.chars().nth(1).unwrap();
        let val = button.chars().nth(2).unwrap().to_digit(10).unwrap();
        if op == '*' {
            return cur_value * val;
        } else if op == '/' {
            return cur_value / val;
        }
    } else { // Only [A->B] remains
        let from = button.chars().nth(1).unwrap().to_digit(10).unwrap();
        let to  = button.chars().nth(4).unwrap().to_digit(10).unwrap();
        
        let mut pos = 1;
        let mut ret = 0;
        let mut remaining = cur_value;
        // We have to go in once at least for replacement of 0
        while remaining > 0 || pos == 1 {
            let digit = remaining % 10;
            if digit == from {
                ret += pos * to;
            } else {
                ret += pos * digit;
            }

            remaining /= 10;
            pos *= 10;
        }
        return ret;
    }

    return cur_value;
}


pub fn solve() {
    let input: &str = include_str!("../input/day05.txt");
    let buttons: Vec<&str> = input.split_whitespace().collect();

    let mut all_nums: HashSet<u32> = HashSet::new();
    let mut running_sum = 0;

    for seq in std::iter::repeat_n(buttons.iter().copied(), 3).multi_cartesian_product() {
        // `seq` is a Vec<&str> of length 3
        let mut num = 0;
        for button in &seq {
            num = press_button(button, num);
        }
        // println!("{seq:#?} ==> {num}");
        
        if all_nums.contains(&num) {
            continue;
        }
        all_nums.insert(num);
        running_sum += num;
    }

    println!("Day 5 solution 1: {}", running_sum);

    running_sum = 0;
    all_nums = HashSet::new();
    all_nums.insert(0);

    let mut to_check = VecDeque::new();
    to_check.push_back(0);
    
    while let Some(cur_value) = to_check.pop_front() {
        
        for pos_next in get_all_possible_next(&buttons, cur_value) {
            if all_nums.insert(pos_next) {
                println!("{}", pos_next);
                to_check.push_back(pos_next);
                running_sum += pos_next;
            }
        }

    }
    println!("Total: {}", all_nums.len());
    println!("Max: {}", all_nums.iter().max().unwrap());

    println!("Day 5 solution 2: {}", running_sum);
}


fn get_all_possible_next(buttons: &Vec<&str>, cur_value: u32) -> HashSet<u32> {
    let mut ret = HashSet::new();
    for &button in buttons {
        let next_val = press_button(button, cur_value);
        if next_val == cur_value || next_val > 9999 {
            continue;
        }
        ret.insert(next_val);
    }
    return ret
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_backspace() {
        let cases = [
            (123, 12),
            (129, 12),
            (7, 0),
            (0, 0),
        ];

        for (cur_value, expected) in cases {
            assert_eq!(
                press_button("[bksp]", cur_value),
                expected,
                "failed for button=[bksp], cur_value={cur_value}"
            );
        }
    }

    #[test]
    fn press_oct() {
        let cases = [
            (7, 7),
            (0, 0),
            (123, 173),
            (173, 255),
        ];

        for (cur_value, expected) in cases {
            assert_eq!(
                press_button("[oct]", cur_value),
                expected,
                "failed for button=[oct], cur_value={cur_value}"
            );
        }
    }


    #[test]
    fn press_number() {
        let cases = [
            ("[3]", 7, 73),
            ("[4]", 0, 4),
            ("[9]", 123, 1239),
            ("[0]", 1, 10),
        ];

        for (button, cur_value, expected) in cases {
            assert_eq!(
                press_button(button, cur_value),
                expected,
                "failed for button={button}, cur_value={cur_value}"
            );
        }
    }

    #[test]
    fn press_mult() {
        let cases = [
            ("[*3]", 7, 21),
            ("[*4]", 0, 0),
            ("[*9]", 11, 99),
            ("[*0]", 1231, 0),
        ];

        for (button, cur_value, expected) in cases {
            assert_eq!(
                press_button(button, cur_value),
                expected,
                "failed for button={button}, cur_value={cur_value}"
            );
        }
    }

    #[test]
    fn press_div() {
        let cases = [
            ("[/3]", 7, 2),
            ("[/4]", 0, 0),
            ("[/9]", 11, 1),
            ("[/1]", 1231, 1231),
        ];

        for (button, cur_value, expected) in cases {
            assert_eq!(
                press_button(button, cur_value),
                expected,
                "failed for button={button}, cur_value={cur_value}"
            );
        }
    }

    #[test]
    fn press_swap() {
        let cases = [
            ("[1->3]", 145, 345),
            ("[0->4]", 0, 4),
            ("[1->9]", 11, 99),
            ("[1->0]", 1231, 230),
        ];

        for (button, cur_value, expected) in cases {
            assert_eq!(
                press_button(button, cur_value),
                expected,
                "failed for button={button}, cur_value={cur_value}"
            );
        }
    }

}
