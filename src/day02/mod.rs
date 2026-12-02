use std::dbg;

use hashbrown::HashMap;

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

    let program = include_str!("./real_input.txt").chars().collect::<Vec<_>>();

    let mut budget = HashMap::<(char, char), usize>::new();

    let mut i = 1;
    loop {
        budget.insert(
            (program[i - 1], program[i]),
            budget.get(&(program[i - 1], program[i])).unwrap_or(&0) + 1,
        );
        i += 1;
        if i >= program.len() {
            break;
        }
    }

    let mut from_char = pattern[0];
    let mut distance_travelled = 0;

    loop {
        let mut available_tos = budget
            .iter()
            .filter(|((from, _), count)| *from == from_char && **count > 0)
            .collect::<Vec<_>>();
        available_tos.sort_unstable_by_key(|(key, _)| distance_map.get(*key).unwrap());
        let (k, _) = available_tos.last().unwrap();

        distance_travelled += distance_map.get(*k).unwrap();
        (*budget.entry(**k).or_default()) -= 1;
        dbg!(distance_travelled);
    }

    dbg!(distance_travelled);
}
