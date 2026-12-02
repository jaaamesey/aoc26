pub fn part1() {
    let pattern_source = "roygbv";

    let mut pattern = pattern_source.chars().collect::<Vec<_>>();
    let mut pos_in_pattern: usize = 0;

    let program = include_str!("./test_input.txt").chars();

    for char in program {
        pattern.append(&mut pattern_source.chars().collect());
        loop {
            pos_in_pattern += 1;
            if pattern[pos_in_pattern] == char {
                break;
            }
        }
    }
    dbg!(pos_in_pattern);

    // let pattern_doubled = pattern.to_owned() + pattern;
    // let mut pos_in_pattern = 0;
    // let input_str = include_str!("./real_input.txt");
    // let program = input_str.trim().chars();
    // for char in program {
    //     let mut char_pos_in_pattern = pattern_doubled
    //         [((pos_in_pattern) % (pattern_doubled.len()))..]
    //         .find(char)
    //         .unwrap_or(pattern.len() - 1);
    //     if char_pos_in_pattern == 0 {
    //         char_pos_in_pattern = pattern.len();
    //     }
    //     pos_in_pattern += char_pos_in_pattern;
    // }

    // dbg!(pos_in_pattern);
}

pub fn part2() {
    let input_str = include_str!("./test_input.txt");
    let row_strs = input_str.lines();
    let output = row_strs;
    dbg!(output.collect::<Vec<_>>());
}
