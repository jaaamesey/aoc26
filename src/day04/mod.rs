use radix_fmt::radix_6;

pub fn part1() {
    let colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let input_str = include_str!("./real_input.txt").lines();
    let mut sum = 0;
    for line in input_str.map(|l| l.chars().collect::<Vec<_>>()) {
        let char_indexes_to_replace: Vec<usize> =
            (0..line.len()).filter(|i| line[*i] == '?').collect();
        if char_indexes_to_replace.len() == 0 {
            sum += get_pattern_length(line);
            continue;
        }
        let mut permutation = 0;
        let mut shortest_pattern_length = usize::MAX;
        loop {
            let mut permutation_colors: Vec<char> = radix_6(permutation)
                .to_string()
                .chars()
                .map(|i| colors[i.to_digit(10).unwrap() as usize])
                .collect();
            if permutation_colors.len() > char_indexes_to_replace.len() {
                break;
            }

            loop {
                if permutation_colors.len() < char_indexes_to_replace.len() {
                    // this is dumb
                    permutation_colors.insert(0, colors[0]);
                } else {
                    break;
                }
            }

            let mut transformed_line = line.clone();
            let mut j = 0;
            for i in &char_indexes_to_replace {
                transformed_line[*i] = permutation_colors[j];
                j += 1;
            }

            shortest_pattern_length =
                shortest_pattern_length.min(get_pattern_length(transformed_line));

            permutation += 1;
        }
        sum += shortest_pattern_length;
    }
    dbg!(sum);
}

fn get_pattern_length(line: Vec<char>) -> usize {
    let mut pattern_len = 1;
    loop {
        let mut pattern_broken = false;
        for i in 0..line.len() {
            if line[i] != line[i % pattern_len] {
                pattern_broken = true;
                break;
            }
        }
        if !pattern_broken {
            return pattern_len;
        }
        pattern_len += 1;
    }
}

pub fn part2() {
    let colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let line = include_str!("./test_input.txt")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<Vec<char>>();
    dbg!(&line);
    let char_indexes_to_replace: Vec<usize> = (0..line.len()).filter(|i| line[*i] == '?').collect();
    let mut shortest_pattern_length = usize::MAX;
    loop {
        let mut transformed_line = line.clone();
        for i in &char_indexes_to_replace {
            transformed_line[*i] = colors[fastrand::usize(0..colors.len())];
        }

        let last = shortest_pattern_length;
        shortest_pattern_length = shortest_pattern_length.min(get_pattern_length(transformed_line));
        if last != shortest_pattern_length {
            dbg!(shortest_pattern_length);
        }
    }
}
