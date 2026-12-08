use std::fs::write;

use hashbrown::HashMap;

pub fn part1() {
    let mut line_iter = include_str!("./real_input.txt").lines();
    let seed = line_iter.next().unwrap().split_once(": ").unwrap().1;
    let pw_start = line_iter
        .next()
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();
    let pw_len = line_iter
        .next()
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();

    let mut letters = seed.chars().collect::<Vec<char>>();
    let mut cursor = 0;
    let mut cursor_length = 1;
    loop {
        let mut new_letters = (cursor..(cursor + cursor_length))
            .rev()
            .map(|i| letters[i])
            .collect::<Vec<char>>();
        letters.append(&mut new_letters);
        if letters.len() > pw_start + pw_len {
            dbg!(
                letters[(pw_start - 1)..(pw_start + pw_len - 1)]
                    .iter()
                    .collect::<String>()
            );
            break;
        }
        cursor += 1;
        cursor_length += 1;
    }
}

pub fn part2() {
    let mut line_iter = include_str!("./test_input.txt").lines();
    let seed = line_iter.next().unwrap().split_once(": ").unwrap().1;
    let pw_start = line_iter
        .next()
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap()
        + 100000000000000;
    let pw_len = line_iter
        .next()
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap();

    // we don't need to remember values from before the cursor, so we can just trash them right?
    // ah - this still gets big because cursor_length gets big. so we're still storing too much.
    // maybe there's some theorem for this?
    // how do we avoid storing -
    // wait, this pattern can't just repeat, right?
    let mut letters = seed.chars().enumerate().collect::<HashMap<usize, char>>();
    let mut cursor = 0;
    let mut cursor_length = 1;
    loop {
        let new_letters = (cursor..(cursor + cursor_length))
            .rev()
            .map(|i| *letters.get(&i).unwrap())
            .collect::<Vec<char>>();
        for new in &new_letters {
            letters.insert(letters.keys().max().unwrap() + 1, *new);
        }
        if letters.len() > pw_start + pw_len {
            // dbg!(
            //     letters
            //         .get((pw_start - 1)..(pw_start + pw_len - 1)).
            //         .iter()
            //         .collect::<String>()
            // );
            break;
        }
        if letters.len() > 20 {
            let to_remove = letters
                .keys()
                .map(|k| *k)
                .filter(|&k| k < cursor)
                .collect::<Vec<_>>();
            let prev_size = letters.len();
            for letter in to_remove {
                letters.remove(&letter);
            }
            if prev_size == letters.len() {
                panic!();
            }
        }
        if cursor % 100 == 0 {
            dbg!(cursor, new_letters.len(), letters.len());
            write(
                "./src/day08/scratch.txt",
                letters.values().collect::<String>(),
            );
        }
        cursor += 1;
        cursor_length += 1;
    }
}
