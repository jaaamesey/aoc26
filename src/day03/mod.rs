use hashbrown::HashSet;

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
                    count += 1;
                }
            }
        }
    }
    dbg!(count);
}

pub fn part2() {
    let input_str = include_str!("./test_input.txt");
    let mut points = HashSet::<(i32, i32)>::new();
    input_str.lines().enumerate().for_each(|(y, l)| {
        l.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                points.insert((y as i32, x as i32));
            }
        })
    });

    let mut count = 0;
    for (py, px) in points.iter() {
        for (npy, npx) in points.iter() {
            if (py, px) == (npy, npx) {
                continue;
            }
            let dx = npy - py;
            let dy = npx - px;
            if points.contains(&(npy - dy, npx + dx)) && points.contains(&(py - dy, px + dx)) {
                count += 1;
            }
        }
    }
    dbg!(count / 4);
}
