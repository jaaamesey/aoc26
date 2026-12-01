use hashbrown::HashMap;

pub fn part1() {
    let input_str = include_str!("./real_input.txt");
    let frequencies = input_str
        .lines()
        .fold(HashMap::<i32, i32>::new(), |mut acc, curr| {
            *acc.entry(curr.parse().unwrap()).or_insert(0) += 1;
            acc
        });
    let mut frequencies = frequencies.iter().collect::<Vec<_>>();
    frequencies.sort_unstable_by(|(_, a), (_, b)| b.cmp(a));
    let result = frequencies
        .iter()
        .take(3)
        .fold(1, |acc, (curr, _)| acc * *curr);
    dbg!(result);
}

pub fn part2() {
    let input_str = include_str!("./real_input.txt");
    let frequencies = input_str
        .lines()
        .fold(HashMap::<i32, i32>::new(), |mut acc, curr| {
            *acc.entry(curr.parse().unwrap()).or_insert(0) += 1;
            acc
        });
    let mut frequencies = frequencies.iter().collect::<Vec<_>>();
    frequencies.sort_unstable_by(|(_, a), (_, b)| a.cmp(b));
    let result = frequencies
        .iter()
        .take(3)
        .fold(1, |acc, (curr, _)| acc * *curr);
    dbg!(result);
}
