use hashbrown::{HashMap, HashSet};

pub fn part1() {
    let input_str = include_str!("./real_input.txt");
    // ignore parsing for now, that's straightforward, just a bit tedious.
    // how do we deal with unknowns?
    // I guess we can store min/max ranges of possible positions something is at?
    // what if we start with preset positions
    // then offsets that reference known positions (running in a loop until settled)
    // then betweens (running in a loop until settled)
    // actually the top 2 should be the same loop right?

    // Change to String if we run into borrow checker issues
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
        let instructions = instructions_to_settle
            .iter()
            .map(|s| *s)
            .collect::<Vec<&str>>();
        for instruction in instructions {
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

pub fn part2() {}
