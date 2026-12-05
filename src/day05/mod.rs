use hashbrown::HashSet;

pub fn part1() {
    let input_str = include_str!("./real_input.txt");

    let buttons = input_str
        .split_whitespace()
        .map(|s| s[1..s.len() - 1].to_string())
        .collect::<Vec<_>>();

    let mut reachable_numbers = HashSet::<i32>::new();
    let mut sum = 0;
    loop {
        let mut value = 0;
        for _ in 0..3 {
            let command = &buttons[fastrand::usize(0..buttons.len())];
            value = perform_command(command, value);
            let new = reachable_numbers.insert(value);
            if new {
                sum += value;
                dbg!(sum);
            }
        }
    }
}

pub fn part2() {}

fn perform_command(command: &String, value: i32) -> i32 {
    if command == "bksp" {
        return value / 10;
    }
    if command == "oct" {
        return format!("{:o}", value).parse().unwrap();
    }
    if command.contains("->") {
        let (from, to) = command.split_once("->").unwrap();
        return value.to_string().replace(from, to).parse().unwrap();
    }
    if command.starts_with("/") {
        return value
            / command
                .chars()
                .nth(1)
                .unwrap()
                .to_string()
                .parse::<i32>()
                .unwrap();
    }
    if command.starts_with("*") {
        return value
            * command
                .chars()
                .nth(1)
                .unwrap()
                .to_string()
                .parse::<i32>()
                .unwrap();
    }
    return (value.to_string() + command).parse().unwrap();
}
