use hashbrown::{HashMap, HashSet};
use radix_fmt::radix_6;

pub fn part1() {
    let colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let input_str = include_str!("./real_input.txt").lines();
    let mut sum = 0;
    for line in input_str.map(|l| l.chars().collect::<Vec<_>>()) {
        let char_indexes_to_replace: Vec<usize> =
            (0..line.len()).filter(|i| line[*i] == '?').collect();
        if char_indexes_to_replace.len() == 0 {
            sum += get_pattern_length(&line);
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
                shortest_pattern_length.min(get_pattern_length(&transformed_line));

            permutation += 1;
        }
        sum += shortest_pattern_length;
    }
    dbg!(sum);
}

fn get_pattern_length(line: &Vec<char>) -> usize {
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
    let mut line = include_str!("./real_input.txt")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<Vec<char>>();
    dbg!(line.len());
    // <pattern_length, <index_in_pattern, known_char>>
    let mut pattern_fingerprints = HashMap::<usize, HashMap<usize, char>>::new();
    let mut impossible_pattern_lengths = HashSet::<usize>::new();
    let mut shortest_theoretical_pattern_length = 1;
    loop {
        let mut shortest_pattern_length = usize::MAX;
        let mut line = line.clone();
        // smaller than 2000, probably 1675 or above
        let pattern_length_guess = shortest_theoretical_pattern_length;

        let mut fingerprint = HashMap::<usize, char>::new();
        let mut known_not_pattern = false;
        for i in 0..line.len() {
            if line[i] == '?' {
                continue;
            }
            let index_in_pattern = i % pattern_length_guess;
            let existing = fingerprint.insert(index_in_pattern, line[i]);
            if existing.is_some() && existing.unwrap() != line[i] {
                known_not_pattern = true;
                shortest_theoretical_pattern_length += 1;
                break;
            }
        }
        if known_not_pattern {
            continue;
        }
        dbg!(shortest_theoretical_pattern_length);

        for i in 0..pattern_length_guess {
            if line[i] != '?' {
                continue;
            };
            line[i] = colors[fastrand::usize(0..colors.len())];
        }
        let mut known_not_pattern = false;
        for i in pattern_length_guess..line.len() {
            if line[i] != '?' {
                if line[i] != line[i % pattern_length_guess] {
                    known_not_pattern = true;
                    break;
                }
                continue;
            };
            line[i] = line[i % pattern_length_guess];
        }
        if known_not_pattern {
            continue;
        }

        let last = shortest_pattern_length;
        shortest_pattern_length = shortest_pattern_length.min(get_pattern_length(&line));
        if last != shortest_pattern_length {
            dbg!(shortest_pattern_length);
        }
    }
}

// ??bg?v?? needs to be filled with pattern bvbg. why?
// sidenote: do we even need to know the pattern? or just the size?

// or maybe we just put a heuristic in front of the brute force?

// wait - we can "fingerprint" a pattern.
// let's try 4:
// ??bg?v??
// pattern would have to be ??bg, if valid
// then from ?v?? we know the second one has to be v
// so actually it can be constrained to ?vbg
