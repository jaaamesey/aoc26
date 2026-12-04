use hashbrown::HashMap;

pub fn part1() {
    let mut fingerprint = HashMap::with_capacity(20);
    let sum: usize = include_str!("./real_input.txt")
        .lines()
        .map(|line| get_shortest_pattern_length(&line.chars().collect(), &mut fingerprint))
        .sum();
    dbg!(sum);
}

pub fn part2() {
    let line = include_str!("./real_input.txt")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<Vec<char>>();
    dbg!(get_shortest_pattern_length(
        &line,
        &mut HashMap::with_capacity(line.len())
    ));
}

fn get_shortest_pattern_length(line: &Vec<char>, fingerprint: &mut HashMap<usize, char>) -> usize {
    // This happened to produce the right answer in both test and real, but worst case we could add extra checks?
    let mut shortest_possible = 1;
    loop {
        fingerprint.clear();

        let mut length_ruled_out = false;
        for i in 0..line.len() {
            if line[i] == '?' {
                continue;
            }
            let index_in_pattern = i % shortest_possible;
            let existing = fingerprint.insert(index_in_pattern, line[i]);
            if existing.is_some() && existing.unwrap() != line[i] {
                length_ruled_out = true;
                shortest_possible += 1;
                break;
            }
        }
        if !length_ruled_out {
            return shortest_possible;
        }
    }
}
