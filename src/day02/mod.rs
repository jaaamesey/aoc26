use std::dbg;

use hashbrown::HashMap;
use hashbrown::HashSet;

pub fn part1() {
    let pattern_source = "roygbv";

    let pattern = (pattern_source.to_owned() + pattern_source)
        .trim()
        .chars()
        .collect::<Vec<_>>();
    let mut distance_map = HashMap::<(char, char), usize>::new();
    for (from_idx, &from_char) in pattern.iter().enumerate() {
        for (_, &to_char) in pattern.iter().enumerate() {
            let mut cursor = from_idx;
            let mut distance = 0;
            // wtf
            if distance_map.len() == 36 {
                break;
            }
            loop {
                cursor += 1;
                distance += 1;
                if pattern[cursor] == to_char {
                    distance_map.insert((from_char, to_char), distance);
                    break;
                }
            }
        }
    }

    let program = include_str!("./real_input.txt").chars();

    let mut from_char = pattern[0];
    let mut distance_travelled = 0;

    for to_char in program {
        let distance = distance_map.get(&(from_char, to_char)).unwrap();
        distance_travelled += distance;
        from_char = to_char;
    }
    dbg!(distance_travelled);
}

pub fn part2() {
    let pattern = "roygbv";

    let program = include_str!("./real_input.txt").chars().collect::<Vec<_>>();

    let mut found_chars = HashSet::<char>::new();

    for char in program.iter() {
        found_chars.insert(*char);
    }

    let mut loss = 0;
    let mut curr_gap = 0;
    for (i, char) in pattern.chars().enumerate() {
        curr_gap += 1;
        if found_chars.contains(&char) {
            loss += curr_gap;
            curr_gap = 0;
        }
    }
    dbg!(pattern.len() * program.len() - loss + 1);
}
