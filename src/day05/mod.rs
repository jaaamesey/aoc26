use hashbrown::HashSet;

pub fn part1() {
    let input_str = include_str!("./real_input.txt");

    let buttons = input_str
        .split_whitespace()
        .map(|s| s[1..s.len() - 1].to_string())
        .collect::<Vec<_>>();

    // not sure why part 1 requires BFS instead of DFS?
    let mut queue = Vec::<(i32, u8)>::new();
    let mut explored_numbers = HashSet::<i32>::new();
    queue.push((0, 0));
    explored_numbers.insert(0);
    let mut sum = 0;
    while !queue.is_empty() {
        let (num, depth) = queue.pop().unwrap();
        if depth == 3 {
            continue;
        }
        for command in &buttons {
            let result = perform_command(&command, num);
            if !explored_numbers.contains(&result) {
                explored_numbers.insert(result);
                queue.insert(0, (result, depth + 1));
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

    let mut stack = Vec::<i32>::new();
    let mut explored_numbers = HashSet::<i32>::new();
    stack.push(0);
    explored_numbers.insert(0);
    let mut sum = 0;
    while !stack.is_empty() {
        let num = stack.pop().unwrap();
        for command in &buttons {
            let result = perform_command(&command, num);
            if result > 9999 {
                continue;
            }
            if !explored_numbers.contains(&result) {
                explored_numbers.insert(result);
                stack.push(result);
                sum += result;
            }
        }
    }
    dbg!(sum);
}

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
