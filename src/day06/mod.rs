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
    let mut candidates = HashSet::<(i32, i32)>::new();
    loop {
        let input_str = include_str!("./real_input.txt");
        let mut set_coords: Vec<(u32, (i32, i32))> =
            vec![(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        if input_str.len() > 100 {
            set_coords = vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]
        }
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
        let mut rings = Vec::<Vec<u32>>::new();
        let mut id_to_ring = HashMap::<u32, usize>::new();
        loop {
            if cleared_rings.len() == connections.len() {
                // dbg!(&curr_node);
                break;
            }
            let initial_outer_node = *connections
                .iter()
                .find(|(node, c)| {
                    !cleared_rings.contains(*node)
                    // guarantee a start with corners
                    && c.iter().filter(|n| !cleared_rings.contains(*n)).count() < 3
                })
                .unwrap()
                .0;
            curr_node = initial_outer_node;
            let mut current_ring = HashSet::<u32>::new();
            rings.push(Vec::new());
            loop {
                current_ring.insert(curr_node);
                rings.last_mut().unwrap().push(curr_node);
                id_to_ring.insert(curr_node, rings.len() - 1);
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
        let num_nodes = cleared_rings.len(); // 1681 in real input (41^2, 21 rings)
        // Certain rings are "locked", but how much would that help with brute forcing? It's only 3 out of 21 that are locked.
        // lmao ID 1 is at ring 4, ID 2 at ring 7, and ID 3 at ring 4.
        // so really only two rings are locked.
        // let mut grid = HashMap::<(i32, i32), u32>::with_capacity(num_nodes);

        // let mut set_coords_by_ring_index = HashMap::<usize, HashSet<u32>>::new();
        // for (id, pos) in set_coords {
        //     grid.insert(pos, id);
        //     let ring_index = id_to_ring.get(&id).unwrap();
        //     set_coords_by_ring_index
        //         .entry(*ring_index)
        //         .or_default()
        //         .insert(id);
        // }
        // let (&known_ring_idx, known_ring_ids) = set_coords_by_ring_index
        //     .iter()
        //     .find(|(_, set)| set.len() > 1)
        //     .unwrap();
        // let ring_width = ring_length_to_width(rings[known_ring_idx].len());
        // // What this is offset by is effectively random, because HashSets here are (and we have no real way of knowing the top left corner)
        // let (known_index_in_ring, &known_ring_id) = rings[known_ring_idx]
        //     .iter()
        //     .enumerate()
        //     .find(|(_, id)| *id == known_ring_ids.iter().next().unwrap())
        //     .unwrap();

        // dbg!(known_index_in_ring, known_ring_id);
        // // if we were to brute force: we could deal with the offset later, the check would just be that all positions are the correct distance away from each other
        // let mut offset = 0;
        // loop {
        //     let mut i = known_index_in_ring;
        //     // Find the offset that
        //     loop {
        //         i += 1
        //     }
        //     offset += 1;
        // }

        // dbg!(ring_pos_to_local_cartesian(4, 0));

        // wait a minute - what if the grid just has to be in _an_ orientation, and we just test all ~8 possible orientations? (assuming we start with corner)
        // what if the set rings are just the final step?
        // first ring can be any rotation. but second has to be a certain one.
        let mut grid = HashMap::<u32, (i32, i32)>::with_capacity(num_nodes);
        // Not the corner, but the first edge, so we can use it to check below
        let mut prev_first_edge = 0 as u32;
        let mut prev_second_edge = 0 as u32;
        for (ring_idx, ring) in rings.iter_mut().enumerate() {
            let ring_idx = ring_idx as i32;
            let ring_width = ring_length_to_width(ring.len());
            // If first iteration, or last
            if grid.len() == 0 || ring.len() < 2 {
                for (i, id) in ring.iter().enumerate() {
                    let pos = ring_pos_to_local_cartesian(ring_width, i as i32);
                    let pos = (ring_idx + pos.0, ring_idx + pos.1);
                    grid.insert(*id, pos);
                }
                if ring.len() > 1 {
                    prev_first_edge = ring[1];
                    prev_second_edge = ring[2];
                }
                continue;
            }
            // outer ring[1] should connect to inner ring[0], right?
            let mut attempted_offset = 0;
            loop {
                if connections
                    .get(&prev_first_edge)
                    .unwrap()
                    .contains(&ring[attempted_offset])
                    && connections
                        .get(&prev_second_edge)
                        .unwrap()
                        .contains(&ring[(attempted_offset + 1) % ring.len()])
                {
                    // dbg!("Correct rotation!", attempted_offset, ring.len());
                    for (i, id) in ring.iter().enumerate() {
                        // is maths on this correct?
                        let pos = ring_pos_to_local_cartesian(
                            ring_width,
                            ((i + attempted_offset) % ring.len()) as i32,
                        );
                        let pos = (1 * (ring_idx + pos.0), 1 * (ring_idx + pos.1));
                        if grid.values().any(|p| *p == pos) {
                            // dbg!(ring_idx);
                            panic!();
                        }
                        grid.insert(*id, pos);
                        // dbg!(pos, i);
                    }
                    prev_first_edge = ring[(1 + attempted_offset) % ring.len()];
                    prev_second_edge = ring[(2 + attempted_offset) % ring.len()];
                    break;
                }
                attempted_offset += 1;
                if attempted_offset >= ring.len() {
                    // dbg!("Reversing");
                    ring.reverse();
                    attempted_offset = 0;
                }
            }
        }
        // dbg!(grid.values().collect::<HashSet<_>>().len()); // 1681, so stuff seems to be placed properly - it's unique

        // // Double check (not necessary if we're doing things right)
        // for (node, neighbours) in connections {
        //     let neighbour_sum = neighbours.iter().sum::<u32>();
        //     let adj_sum = vec![(1, 0), (-1, 0), (0, 1), (0, -1)]
        //         .iter()
        //         .map(|(dx, dy)| {
        //             let pos = grid.get(&node).unwrap();
        //             grid.iter()
        //                 .find(|(_, p)| **p == (pos.0 + dx, pos.1 + dy))
        //                 .unwrap_or((&0, &(0, 0)))
        //                 .0
        //         })
        //         .sum::<u32>();
        //     if neighbour_sum != adj_sum {
        //         // wtf nothing passes
        //         dbg!(node, neighbour_sum, adj_sum, neighbours);
        //         panic!();
        //     }
        //     dbg!("PASSED", node);
        // }

        // Get deltas between set coords
        let rotations = 0;
        let flip_horizontal = false;
        let flip_vertical = false;
        let (set_1_id, (set_1_x, set_1_y)) = set_coords[0];
        let (set_2_id, (set_2_x, set_2_y)) = set_coords[1];
        let (set_3_id, (set_3_x, set_3_y)) = set_coords[2];
        // dbg!((set_2_x - set_1_x, set_2_y - set_1_y));
        let (new_set_1_x, new_set_1_y) = grid.get(&set_1_id).unwrap();
        let (new_set_2_x, new_set_2_y) = grid.get(&set_2_id).unwrap();
        let (new_set_3_x, new_set_3_y) = grid.get(&set_3_id).unwrap();
        // // odd, not only are the numbers not close, they're not even deterministic???
        // // surely there's not multiple solutions
        // okay, numbers are getting much closer for some reason
        // dbg!((new_set_2_x - new_set_1_x, new_set_2_y - new_set_1_y));
        if (new_set_2_x - new_set_1_x, new_set_2_y - new_set_1_y)
            == (set_2_x - set_1_x, set_2_y - set_1_y)
        // && (new_set_3_x - new_set_2_x, new_set_3_y - new_set_2_y)
        //     == (set_3_x - set_2_x, set_3_y - set_2_x)
        {
            let offset = (new_set_1_x - set_1_x, new_set_1_y - set_1_y);
            // dbg!("found");
            let found_pos = grid.get(&2026).unwrap();
            let transformed = (found_pos.0 - offset.0, found_pos.1 - offset.1);
            dbg!(transformed);
            break;
            // if is_new {
            //     dbg!(transformed);
            // }
        }
        // surely orientation won't change distance between points, right?
        // interesting that the test data is similar, is my rotation wrong?

        // was this ->         [src/./day06/mod.rs:281:17] transformed = (
        //     30,
        //     50,
        // )
        // [src/./day06/mod.rs:281:17] transformed = (
        //     50,
        //     42,
        // )
        // [src/./day06/mod.rs:281:17] transformed = (
        //     30,
        //     52,
        // )
        // [src/./day06/mod.rs:281:17] transformed = (
        //     50,
        //     40,
        // )
    }
}

/**
 * 012
 * 7 3
 * 654
 *
 * 8 items, 3 wide, 9 including interior
 */
/**
 * 0123
 * B  4
 * A  5
 * 9876
 *
 * 12 items, 4 wide, 16 including interior
 */

/** width = isqrt(length) + 1?  */

fn rotate_90((x, y): (i32, i32)) -> (i32, i32) {
    (y, -x)
}
fn flip_x((x, y): (i32, i32)) -> (i32, i32) {
    (-x, y)
}
fn flip_y((x, y): (i32, i32)) -> (i32, i32) {
    (x, -y)
}

fn ring_length_to_width(length: usize) -> i32 {
    if length < 2 {
        return length as i32;
    }
    return ((length / 4) + 1) as i32;
}

// Clockwise - though might need to flip y axis?
fn ring_pos_to_local_cartesian(ring_width: i32, idx: i32) -> (i32, i32) {
    let mut value = idx;
    if value < ring_width {
        return (value, 0);
    }
    value -= ring_width - 1;
    if value < ring_width {
        return (ring_width - 1, value);
    }
    value -= ring_width - 1;
    if value < ring_width {
        return (ring_width - 1 - value, ring_width - 1);
    }
    value -= ring_width - 1;
    return (0, ring_width - 1 - value);
}
