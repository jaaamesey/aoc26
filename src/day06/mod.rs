use hashbrown::HashMap;
use hashbrown::HashSet;

pub fn part1() {
    // Bidirectional graph
    // what does "middle of grid" mean? surely we don't have to compress a graph?
    // the "orthogonal" requirement - does that just mean whatever has the most connections?
    // we don't have an example showing that not being the case
    // produces correct for test but not real.
    // not 1313.
    // how do we unfold?
    // 4--9--2
    // |  |  |
    // 1--6--5
    // |  |  |
    // 3--8--7
    // shorthand is
    // 4-9-2
    // | | |
    // 1-6-5
    // | | |
    // 3-8-7
    // if everything is connected, then:
    // 492
    // 165
    // 387
    // yeah it should be representable like that, they said all adjacent?
    // so: assume we have the graph pre-parsed.
    // start with the ones with four connections?
    // wait no - by definition, the ones with 2 are corners.
    // so we'd know the corners are 4,2,3,7 (unknown order though)
    // let's start with corner 4.
    // we know it connects to 9 and 1, so let's do 9 to right and 1 to bottom. (order doesn't matter yet)
    // next, 9 connects to either 2 or 6. we know 2 is an edge node because it has less than 3 connections, so we use that.
    // when we're at half the square root of the total number of nodes, do again for a corner we're not connected to.
    // surely exactly halfway through traversal, we'd know what the center is?
    // wait a minute, don't we only have to settle the edges? is that even possible?
    // okay:
    // pick a corner. (actually could just be an edge?)
    // traverse, by only picking nodes that have less than 4 connections.
    // when a ring is formed, delete all the visited connections and start over.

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
    loop {
        let initial_outer_node = *connections
            .iter()
            .find(|(node, c)| {
                !cleared_rings.contains(*node)
                    && c.iter().filter(|n| !cleared_rings.contains(*n)).count() < 4
            })
            .unwrap()
            .0;
        let mut curr_node = initial_outer_node;
        let mut current_ring = HashSet::<u32>::new();
        loop {
            current_ring.insert(curr_node);
            dbg!(curr_node);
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
                dbg!("next loop");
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
