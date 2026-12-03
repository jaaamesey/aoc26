pub fn part1() {
    let input_str = include_str!("./real_input.txt");
    let grid: Vec<Vec<bool>> = input_str
        .lines()
        .map(|l| {
            l.chars()
                .map(|c| if c == '#' { true } else { false })
                .collect()
        })
        .collect();
    let mut count = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if !grid[y][x] {
                continue;
            }
            let mut dist = 0;
            loop {
                dist += 1;
                if y + dist >= grid.len() || x + dist >= grid[0].len() {
                    break;
                }
                if grid[y + dist][x] && grid[y][x + dist] && grid[y + dist][x + dist] {
                    dbg!(y, x);
                    count += 1;
                }
            }
        }
    }
    dbg!(count);
}

pub fn part2() {}
