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
    let result = frequencies
        .select_nth_unstable_by(3, |(_, a), (_, b)| b.cmp(a))
        .0
        .iter()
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
    let result = frequencies
        .select_nth_unstable_by(3, |(_, a), (_, b)| a.cmp(b))
        .0
        .iter()
        .fold(1, |acc, (curr, _)| acc * *curr);
    dbg!(result);
}
