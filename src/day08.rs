
pub fn solve() {
    let input: &str = include_str!("../input/day08.txt");

    let mut seed: &str = "";
    let mut start: usize = 0;
    let mut size: usize = 0;
    for row in input.trim().lines() {
        let last_word = row.split_whitespace().last().unwrap();
        if row.starts_with("Seed") {
            seed = last_word;
        } else if row.starts_with("Password start") {
            start = last_word.parse().unwrap();
        } else if row.starts_with("Password length") {
            size = last_word.parse().unwrap();
        }
    }
    println!("Seed: {}, start: {}, size: {}", seed, start, size);

    fn extend(word: &str, step: usize) -> String {
        let mut ret: String = word.to_string();
        
        let mut cnt = 0;
        let mut ext: String = String::new();
        for (i, ch) in word.chars().enumerate() {
            if i+1 < step { continue; }
            
            ext.insert(0, ch);
            cnt += 1;
            if cnt >= step { break; }
        }
        ret.push_str(&ext);
        return ret;
    }

    fn run_to_length(seed: &str, min_length: usize) -> String {
        let mut ret = seed.to_string();

        let mut step = 0;
        while ret.len() < min_length {
            step += 1;
            ret = extend(&ret, step);
            println!("Step {step}: {ret}");
        }

        println!("Got to length {} in {} steps", ret.len(), step);
        return ret;
    }

    let extended_ret = run_to_length(seed, start+size);
    println!("Day 8 soltion 1: {:?}", &extended_ret[(start-1)..(start+size-1)]);

    fn find_char_at_pos(seed: &str, pos: usize) -> char {
        if pos <= seed.len() {
            return seed.chars().nth(pos - 1).unwrap();
        }
        let rel_pos = pos - seed.len();
        // to find which step the char is in, we solve n * (n + 1) / 2 >= pos
        // n*(n+1) >= 2*pos
        // n >= (-1 + sqrt(1 + 8*pos))/2
        let step = ((-1.0 + ((1 + 8 * rel_pos) as f32).sqrt()) / 2.0).ceil() as usize;
        
        let step_start = 1 + step * (step - 1) / 2;
        let step_loc = rel_pos - step_start + 1;
        let on_pre_string = step + step - step_loc;
        if pos < 20 {
            println!("Step {step}, starting from {step_start}, {rel_pos} is in step's {step_loc}, pre step's {on_pre_string}");
        }
        
        return find_char_at_pos(seed, on_pre_string);
    }

    let mut ret2: String = String::new();
    for target_pos in start..(start+size) {
        ret2.push(find_char_at_pos(seed, target_pos));
    }

    println!("Day 8 soltion 1 alternative: {:?}", ret2);

    ret2 = String::new();
    let mega: usize = 100000000000000;
    for target_pos in start..(start+size) {
        ret2.push(find_char_at_pos(seed, mega + target_pos));
    }

    println!("Day 8 soltion 2: {:?}", ret2);

    // let target_pos: usize = 17;
    // let ch = find_char_at_pos(seed, target_pos);
    // println!("Character at {target_pos} is {ch}")
}
