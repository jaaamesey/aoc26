use hashbrown::HashSet;

pub fn part1() {
    let input_str = include_str!("./real_input.txt");

    let buttons = input_str
        .split_whitespace()
        .map(|s| s[1..s.len() - 1].to_string())
        .collect::<Vec<_>>();

    let mut queue = Vec::<(u32, u8)>::new();
    let mut explored_numbers = HashSet::<u32>::new();
    queue.push((0, 0));
    explored_numbers.insert(0);
    let mut sum = 0;
    while !queue.is_empty() {
        let (num, depth) = queue.pop().unwrap();
        for command in &buttons {
            let result = perform_command(&command, num);
            if !explored_numbers.contains(&result) {
                explored_numbers.insert(result);
                if depth + 1 < 3 {
                    queue.insert(0, (result, depth + 1));
                }
                sum += result;
            }
        }
    }
    dbg!(sum);
}

pub fn part2() {
    let input_str = include_str!("./real_input.txt");

    let buttons = input_str
        .split_whitespace()
        .map(|s| s[1..s.len() - 1].to_string())
        .collect::<Vec<_>>();

    let mut stack = Vec::<u32>::new();
    let mut explored_numbers = HashSet::<u32>::new();
    stack.push(0);
    explored_numbers.insert(0);
    let mut sum = 0;
    while !stack.is_empty() {
        let num = stack.pop().unwrap();
        for command in &buttons {
            let result = perform_command(&command, num);
            if result < 10000 && !explored_numbers.contains(&result) {
                explored_numbers.insert(result);
                stack.push(result);
                sum += result;
            }
        }
    }
    dbg!(sum);
}

fn perform_command(command: &String, value: u32) -> u32 {
    if command == "bksp" {
        return value / 10;
    }
    if command == "oct" {
        return format!("{:o}", value).parse().unwrap();
    }
    if command.len() == 4 {
        let from = command.chars().next().unwrap();
        let to = command.chars().last().unwrap();
        return value
            .to_string()
            .chars()
            .map(|c| if c == from { to } else { c })
            .collect::<String>()
            .parse()
            .unwrap();
    }
    if command.chars().next().unwrap() == '/' {
        return value / command[1..].parse::<u32>().unwrap();
    }
    if command.chars().next().unwrap() == '*' {
        return value * command[1..].parse::<u32>().unwrap();
    }
    return value * 10 + command.parse::<u32>().unwrap();
}
