use hashbrown::HashMap;
use hashbrown::HashSet;

pub fn part1() {
    let input_str = include_str!("./real_input.txt");
    let mut connections = HashMap::<u32, HashSet<u32>>::new();
    for line in input_str.lines() {
        let (node_str, neighbours_str) = line.split_once('-').unwrap();
        let node = node_str.parse::<u32>().unwrap();
        let neighbours = neighbours_str.split(',').map(|n| n.parse::<u32>().unwrap());
        for neighbour in neighbours {
            connections.entry(node).or_default().insert(neighbour);
            connections.entry(neighbour).or_default().insert(node);
        }
    }
    let mut cleared_rings = HashSet::<u32>::new();
    let mut curr_node: u32 = 0;
    loop {
        if cleared_rings.len() == connections.len() {
            dbg!(&curr_node);
            break;
        }
        let initial_outer_node = *connections
            .iter()
            .find(|(node, c)| {
                !cleared_rings.contains(*node)
                    && c.iter().filter(|n| !cleared_rings.contains(*n)).count() < 4
            })
            .unwrap()
            .0;
        curr_node = initial_outer_node;
        let mut current_ring = HashSet::<u32>::new();
        loop {
            current_ring.insert(curr_node);
            let next_node = connections
                .get(&curr_node)
                .unwrap()
                .iter()
                .find(|neighbour| {
                    !current_ring.contains(*neighbour)
                        && !cleared_rings.contains(*neighbour)
                        && connections
                            .get(*neighbour)
                            .unwrap()
                            .iter()
                            .filter(|n| !cleared_rings.contains(*n))
                            .count()
                            < 4
                });
            if next_node.is_none() {
                for n in current_ring {
                    cleared_rings.insert(n);
                }
                break;
            }
            curr_node = *next_node.unwrap();
        }
    }
}

pub fn part2() {
    let input_str = include_str!("./test_input.txt");
}
