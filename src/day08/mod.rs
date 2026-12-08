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

pub fn part2() {}
