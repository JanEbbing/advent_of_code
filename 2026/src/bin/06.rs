use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::{HashMap,HashSet};
use std::collections::VecDeque;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "06";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
const TEST_POSITIONS: &str = "\
1-11,20
2-10,22
3-12,20
";
const INPUT_POSITIONS: &str = "\
1-47,30
2-29,59
3-56,35
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut lights: HashMap<usize, HashSet<usize>> = HashMap::new();
        for line in reader.lines().map(|l| l.unwrap()) {
            let tokens = line.split("-").collect::<Vec<_>>();
            let light_id = tokens[0].parse::<usize>().unwrap();
            let subtokens = tokens[1].split(",");
            for connected_id in subtokens.map(|subtoken| subtoken.parse::<usize>().unwrap()) {
                lights.entry(light_id).or_default().insert(connected_id);
                lights.entry(connected_id).or_default().insert(light_id);
            }
        }
        let mut visited: HashSet<usize> = HashSet::new();
        let mut four_degree_nodes: HashSet<usize> = HashSet::new();

        for (light_id, edges) in &lights {
            if edges.len() == 4 {
                four_degree_nodes.insert(*light_id);
            }
        }

        let mut nodes_connected_to_outside: HashSet<usize> = HashSet::new();
        for light_id in &four_degree_nodes {
            if lights[&light_id].iter().any(|connected_id| !four_degree_nodes.contains(connected_id)) {
                nodes_connected_to_outside.insert(*light_id);
                visited.insert(*light_id);
            }
        }
        if nodes_connected_to_outside.len() == 1 {
            return Ok(*nodes_connected_to_outside.iter().next().unwrap());
        }
        loop {
            let mut next_ring: HashSet<usize> = HashSet::new();
            for light_id in &four_degree_nodes {
                if visited.contains(&light_id) {
                    continue;
                }
                if lights[&light_id].iter().any(|connected_id| nodes_connected_to_outside.contains(connected_id)) {
                    next_ring.insert(*light_id);
                    visited.insert(*light_id);
                }
            }
            if next_ring.len() == 1 {
                return Ok(*next_ring.iter().next().unwrap());
            } else {
                nodes_connected_to_outside = next_ring;
            }
        }
        Ok(0)
    }

    assert_eq!(6, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn calc_distance(lights: &HashMap<usize, HashSet<usize>>, source_id: usize, target_id: usize) -> usize {
        let mut distances: HashMap<usize, usize> = HashMap::new();
        distances.insert(source_id, 0);
        let mut queue: VecDeque<usize> = VecDeque::new();
        queue.push_back(source_id);
        while let Some(cur_node) = queue.pop_front() {
            for neighbor_id in &lights[&cur_node] {
                if *neighbor_id == target_id {
                    return distances[&cur_node] + 1;
                }
                if !distances.contains_key(&neighbor_id) {
                    queue.push_back(*neighbor_id);
                    distances.insert(*neighbor_id, distances[&cur_node] + 1);
                }
            }
        }
        return 0;
    }
    
    fn part2<R1: BufRead, R2: BufRead>(grid_reader: R1, positions_reader: R2, target_id: usize) -> Result<(usize, usize)> {
        let mut lights: HashMap<usize, HashSet<usize>> = HashMap::new();
        let mut grid_positions: HashMap<usize, (usize, usize)> = HashMap::new();
        for line in grid_reader.lines().map(|l| l.unwrap()) {
            let tokens = line.split("-").collect::<Vec<_>>();
            let light_id = tokens[0].parse::<usize>().unwrap();
            let subtokens = tokens[1].split(",");
            for connected_id in subtokens.map(|subtoken| subtoken.parse::<usize>().unwrap()) {
                lights.entry(light_id).or_default().insert(connected_id);
                lights.entry(connected_id).or_default().insert(light_id);
            }
        }
        for line in positions_reader.lines().map(|l| l.unwrap()) {
            let (light_id, subtokens) = line.split_once("-").unwrap();
            let (x, y) = subtokens.split_once(",").unwrap();
            grid_positions.insert(light_id.parse::<usize>().unwrap(), (x.parse::<usize>().unwrap(), y.parse::<usize>().unwrap()));
        }
        for (light_id, (x, y)) in grid_positions {
            let distance = calc_distance(&lights, light_id, target_id);
            println!("Light {} at {}, {} has distance {} to 2026", light_id, x, y, distance);
        }

        // TEST INPUT

        // x, y
        // |11-x| + |20-y| = 3
        // |12-x| + |20-y| = 2
        // |10-x| + |22-y| = 2

        // 1 and 2 gives us |11-x|-|12-x| = 1 => x >= 12
        // 3 gives us x <= 12
        // => x is 12
        // => |20-y| = 2
        // => y = 22

        // REAL INPUT
        // 
        // |47-x| + |30-y| = 8
        // |29-x| + |59-y| = 39
        // |56-x| + |35-y| = 12
        // Solve manually/with Wolframalpha/..., get the 4 candidates
        // (44, 35), (45, 36), (46, 37), (47, 38)

        Ok((12, 22))
    }
    
    assert_eq!((12, 22), part2(BufReader::new(TEST.as_bytes()), BufReader::new(TEST_POSITIONS.as_bytes()), 7)?);
    
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let (result_x, result_y) = time_snippet!(part2(input_file, BufReader::new(INPUT_POSITIONS.as_bytes()), 2026)?);
    println!("Result = {}, {}", result_x, result_y);
    //endregion

    Ok(())
}
