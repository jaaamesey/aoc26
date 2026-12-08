use std::fs::write;

use hashbrown::{HashMap, HashSet};

pub fn part1() {
    let input_str = include_str!("./real_input.txt");

    let mut instructions_to_settle = HashSet::<&str>::new();
    for line in input_str.lines() {
        instructions_to_settle.insert(line);
    }

    let mut known_positions =
        HashMap::<&str, (i32, i32)>::with_capacity(instructions_to_settle.len());

    for instruction in
        instructions_to_settle.extract_if(|instruction| instruction.contains(" is at "))
    {
        let (id, coord_str) = instruction.split_once(" is at ").unwrap();
        let mut coord_iter = coord_str.split(',').map(|s| s.parse::<i32>().unwrap());
        known_positions.insert(id, (coord_iter.next().unwrap(), coord_iter.next().unwrap()));
    }

    while instructions_to_settle.len() > 0 {
        for instruction in instructions_to_settle
            .iter()
            .map(|s| *s)
            .collect::<Vec<&str>>()
        {
            if instruction.contains(" from ") {
                let mut words = instruction.split_whitespace();
                let target_id = words.next().unwrap();
                let mut offset_coord_iter = words
                    .nth(1)
                    .unwrap()
                    .split(',')
                    .map(|s| s.parse::<i32>().unwrap());
                let from_id = words.nth(1).unwrap();
                let from_pos = known_positions.get(from_id);
                if let Some(&from_pos) = from_pos {
                    known_positions.insert(
                        target_id,
                        (
                            from_pos.0 + offset_coord_iter.next().unwrap(),
                            from_pos.1 + offset_coord_iter.next().unwrap(),
                        ),
                    );
                    instructions_to_settle.remove(instruction);
                }
            } else {
                let (id, others_str) = instruction.split_once(" is between ").unwrap();
                let (other_a, other_b) = others_str.split_once(" and ").unwrap();
                if let Some(&other_a_pos) = known_positions.get(other_a) {
                    if let Some(&other_b_pos) = known_positions.get(other_b) {
                        known_positions.insert(
                            id,
                            (
                                (other_a_pos.0 + other_b_pos.0) / 2,
                                (other_a_pos.1 + other_b_pos.1) / 2,
                            ),
                        );
                        instructions_to_settle.remove(instruction);
                    }
                }
            }
        }
        if let Some(shovel_pos) = known_positions.get("SHOVEL") {
            dbg!(shovel_pos);
            break;
        }
    }
}

pub fn part2() {
    let input_str = include_str!("./real_input.txt");

    let mut instructions_to_settle = HashSet::<&str>::new();
    for line in input_str.lines() {
        instructions_to_settle.insert(line);
    }

    let mut known_positions =
        HashMap::<&str, (i32, i32)>::with_capacity(instructions_to_settle.len());

    for instruction in
        instructions_to_settle.extract_if(|instruction| instruction.contains(" is at "))
    {
        let (id, coord_str) = instruction.split_once(" is at ").unwrap();
        let mut coord_iter = coord_str.split(',').map(|s| s.parse::<i32>().unwrap());
        let existing =
            known_positions.insert(id, (coord_iter.next().unwrap(), coord_iter.next().unwrap()));
        if existing.is_some() {
            panic!();
        }
    }

    let mut last_len = instructions_to_settle.len();
    while instructions_to_settle.len() > 0 {
        for instruction in instructions_to_settle
            .iter()
            .map(|s| *s)
            .collect::<Vec<&str>>()
        {
            if instruction.contains(" from ") {
                let mut words = instruction.split_whitespace();
                let target_id = words.next().unwrap();
                let mut offset_coord_iter = words
                    .nth(1)
                    .unwrap()
                    .split(',')
                    .map(|s| s.parse::<i32>().unwrap());
                let from_id = words.nth(1).unwrap();
                let from_pos = known_positions.get(from_id);
                if let Some(&from_pos) = from_pos {
                    let existing = known_positions.insert(
                        target_id,
                        (
                            from_pos.0 + offset_coord_iter.next().unwrap(),
                            from_pos.1 + offset_coord_iter.next().unwrap(),
                        ),
                    );
                    if existing.is_some() {
                        panic!();
                    }
                    instructions_to_settle.remove(instruction);
                }
            } else {
                let (id, others_str) = instruction.split_once(" is between ").unwrap();
                let (other_a, other_b) = others_str.split_once(" and ").unwrap();
                // PART 2 ONLY: extrapolation
                if let Some(&already_pos) = known_positions.get(id) {
                    if let Some(&other_a_pos) = known_positions.get(id) {
                        // known_positions.insert(
                        //     other_b,
                        //     (
                        //         (other_a_pos.0 + other_b_pos.0) / 2,
                        //         (other_a_pos.1 + other_b_pos.1) / 2,
                        //     ),
                        // );
                    }
                }

                if let Some(&other_a_pos) = known_positions.get(other_a) {
                    if let Some(&other_b_pos) = known_positions.get(other_b) {
                        let existing = known_positions.insert(
                            id,
                            (
                                (other_a_pos.0 + other_b_pos.0) / 2,
                                (other_a_pos.1 + other_b_pos.1) / 2,
                            ),
                        );
                        instructions_to_settle.remove(instruction);
                    }
                }
            }
        }
        if last_len == known_positions.len() {
            break;
        }
        last_len = known_positions.len();
    }

    let positions = known_positions
        .values()
        .map(|v| *v)
        .collect::<HashSet<(i32, i32)>>();
    // equal
    dbg!(known_positions.len(), positions.len());

    let min_x = positions.iter().map(|p| p.0).min().unwrap();
    let min_y = positions.iter().map(|p| p.1).min().unwrap();
    let max_x = positions.iter().map(|p| p.0).max().unwrap();
    let max_y = positions.iter().map(|p| p.1).max().unwrap();

    // * *
    // * *
    dbg!(positions.iter().map(|p| p.0).sum::<i32>() / positions.len() as i32);
    dbg!(positions.iter().map(|p| p.1).sum::<i32>() / positions.len() as i32);
    dbg!(positions.contains(&(14883, 14949)));
    let mut diagonals = HashSet::<(i32, i32)>::new();
    let mut other_diagonals = HashSet::<(i32, i32)>::new();
    for pos in &positions {
        // why is this never true
        let mut i = 0;
        loop {
            i += 1;
            if positions.contains(&(pos.0 + i, pos.1 + i)) {
                diagonals.insert(*pos);
                break;
            }
            if i > max_x || i > max_y {
                break;
            }
        }
    }
    for pos in &positions {
        // why is this never true
        let mut i = 0;
        loop {
            i += 1;
            if positions.contains(&(pos.0 - i, pos.1 - i)) {
                other_diagonals.insert(*pos);
                break;
            }
            if i > max_x || i > max_y {
                break;
            }
        }
    }

    // key is y, value is x
    let mut x_positions_by_y = HashMap::<i32, Vec<i32>>::new();
    for pos in &positions {
        x_positions_by_y.entry(pos.1).or_default().push(pos.0);
    }
    dbg!(
        x_positions_by_y
            .iter()
            .filter(|xes| xes.1.len() > 1)
            .count()
    );
    for (y, xes) in &x_positions_by_y {
        if xes.len() > 1 {
            dbg!("FOUND");
            dbg!(y, xes.len(), xes.iter().sum::<i32>() / xes.len() as i32);
        }
    }
    // dbg!(other_diagonals, diagonals.len());
    // for pos in &positions {
    //     if diagonals.contains(pos) && other_diagonals.contains(pos) {
    //         dbg!(pos);
    //     }
    // }
    // is X actually location X?
    // because there is one but it's unknown
    // wait a minute - what if we extrapolate?
    // none of these exist. but what if we implement extrapolation?
    dbg!(known_positions.get("X"));
    dbg!(known_positions.get("GG"));
    dbg!(known_positions.get("DFVGMW"));
    let mut str = String::new();
    for y in min_y..=max_y {
        str.push('\n');
        for x in min_x..=max_x {
            if positions.contains(&(x, y)) {
                str.push('*');
            } else {
                str.push('.');
            }
        }
    }
    write("./src/day07/output.txt", str).unwrap();
}
