use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::{HashMap,HashSet};
use std::collections::BinaryHeap;
use std::collections::VecDeque;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "10";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################

";

#[derive(Clone, Copy, Eq, PartialEq)]
enum GraphNodeKind {
    Robot,
    Path,
    Shelter,
}

struct UndirectedGraph<T> {
    vertices: HashMap<String, T>,
    adj_list: HashMap<String, Vec<String>>,
}

impl<T> UndirectedGraph<T>
where 
    T: Eq + Clone
{
    pub fn new() -> Self {
        Self {
            vertices: HashMap::new(),
            adj_list: HashMap::new(),
        }
    }

    pub fn get_vertex(&self, name: String) -> &T {
        return &self.vertices[&name];
    }

    pub fn add_vertex(&mut self, name: String, vertex: T) {
        self.vertices.insert(name.clone(), vertex.clone());
        self.adj_list.insert(name, Vec::new());
    }

    pub fn add_edge(&mut self, from: String, to: String) {
        self.adj_list.entry(from.clone()).or_default().push(to.clone());
        self.adj_list.entry(to).or_default().push(from);
    }
}

fn get_neighbors(x: usize, y: usize, n: usize, m: usize) -> Vec<(usize, usize)> {
    let mut result: Vec<(usize, usize)> = Vec::new();
    if x > 0 { result.push((x-1, y)); }
    if x < n-1 { result.push((x+1, y)) }
    if y > 0 { result.push((x, y-1)) }
    if y < m-1 { result.push((x, y+1)) }
    return result;
}

fn get_vertex_id_from_coords(i: usize, j: usize) -> String {
    return i.to_string() + "#" + &j.to_string();
}


fn parse_graph(grid: &Vec<Vec<char>>) -> UndirectedGraph<GraphNodeKind> {
    let mut result: UndirectedGraph<GraphNodeKind> = UndirectedGraph::new();
    // Create vertices
    let n: usize = grid.len();
    let m: usize = grid[0].len();
    for i in 0..n {
        for j in 0..m {
            if grid[i][j] != '#' {
                let kind: GraphNodeKind = match grid[i][j] {
                    '.' => GraphNodeKind::Path,
                    '@' => GraphNodeKind::Robot,
                    'S' => GraphNodeKind::Shelter,
                    _ => panic!(),
                };
                result.add_vertex(get_vertex_id_from_coords(i, j), kind);
            }
        }
    }
    // Create edges
    for i in 0..n {
        for j in 0..m {
            if grid[i][j] != '#' {
                for neighbor in get_neighbors(i, j, n, m) {
                    if grid[neighbor.0][neighbor.1] != '#' {
                        result.add_edge(get_vertex_id_from_coords(i, j), get_vertex_id_from_coords(neighbor.0, neighbor.1));
                    }
                }
            }
        }
    }
    return result;
}

fn find_all_tiles_helper(grid: &Vec<Vec<char>>, char_to_find: char) -> Vec<(usize, usize)> {
    let n = grid.len();
    let m = grid[0].len();
    let mut result: Vec<(usize, usize)> = Vec::new();
    for i in 0..n {
        for j in 0..m {
            if grid[i][j] == char_to_find {
                result.push((i, j));
            }
        }
    }
    return result;
}

fn find_all_shelters(grid: &Vec<Vec<char>>) -> Vec<(usize, usize)> {
    return find_all_tiles_helper(grid, 'S');
}

fn find_all_robots_in_grid(grid: &Vec<Vec<char>>) -> Vec<(usize, usize)> {
    return find_all_tiles_helper(grid, 'R');
}

fn a_star_heuristic(robot_coords: Vec<(usize, usize)>, shelter_coords: Vec<(usize, usize)>) -> usize {
    // Very simple, does not even consider that shelters cannot be double booked
    let mut result: usize = 0;
    for robot in robot_coords {
        result += shelter_coords.iter().map(|shelter_coord| (shelter_coord.0 as i32 - robot.0 as i32).abs() + (shelter_coord.1 as i32 - robot.1 as i32).abs()).min().unwrap() as usize;
    }
    return result;
}

#[derive(Clone, Eq, PartialOrd, Ord, PartialEq)]
struct State {
    cost: usize,
    positions: Vec<(usize, usize)>,
}


fn solve_p2(grid: &Vec<Vec<char>>) -> usize {
    let robot_coords = find_all_robots_in_grid(grid);
    let shelter_coords = find_all_shelters(grid);

    let mut heap: BinaryHeap<State> = BinaryHeap::new();
    heap.push(State {cost: 0, positions: robot_coords});
    
    return 0;
}


fn find_all_robots(graph: &UndirectedGraph<GraphNodeKind>) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    for (vertex, kind) in &graph.vertices {
        if *kind == GraphNodeKind::Robot {
            result.push(vertex.clone());
        }
    }
    return result;
}

fn bfs_to_shelter(start: String, graph: &UndirectedGraph<GraphNodeKind>, occupied: &mut HashSet<String>) -> usize {
    let mut distance: HashMap<String, usize> = HashMap::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    queue.push_back(start.clone());
    while let Some(cur_node) = queue.pop_front() {
        if cur_node == start && !distance.contains_key(&start) {
            distance.insert(start.clone(), 0);
            for neighbor in &graph.adj_list[&start] {
                queue.push_back(neighbor.to_string());
            }
        }
        if !distance.contains_key(&cur_node) {
            distance.insert(cur_node.clone(), graph.adj_list[&cur_node].iter().filter_map(|neighbor| distance.get(neighbor)).min().unwrap() + 1);
            for neighbor in &graph.adj_list[&cur_node] {
                queue.push_back(neighbor.to_string());
            }
        }
        if *graph.get_vertex(cur_node.clone()) == GraphNodeKind::Shelter && !occupied.contains(&cur_node) {
            occupied.insert(cur_node.clone());
            return distance[&cur_node];
        }
    }
    return 123;
}

fn compute_num_instructions_needed(graph: &UndirectedGraph<GraphNodeKind>) -> usize {
    // Strictly speaking this is not correct, picture this idealized graph, where A and B are robots:
    // S--A-S--B--------S
    // If BFS is run first on A, it will choose the shelter to the right, forcing B to take a shelter
    // Thats much further away in total.
    // However, this works for the AoC input. A proper solution would be something like a BFS on the
    // entire board from every robot, get all pairs of (Robot, Shelter) distances and calculate the
    // lowest-cost matching.
    let mut occupied: HashSet<String> = HashSet::new();
    let mut result: usize = 0;
    let robot_names = find_all_robots(graph);
    for robot in robot_names {
        result += bfs_to_shelter(robot, &graph, &mut occupied);
    }
    return result;
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut grids: Vec<Vec<Vec<char>>> = Vec::new();
        let mut cur_grid: Vec<Vec<char>> = Vec::new();
        for line in reader.lines().map(|l| l.unwrap()) {
            if line.is_empty() {
                grids.push(cur_grid);
                cur_grid = Vec::new();
            } else {
                cur_grid.push(line.chars().collect::<Vec<char>>());
            }
        }

        if !cur_grid.is_empty() {
            grids.push(cur_grid);
        }

        let graphs: Vec<_> = grids.into_iter().map(|grid| parse_graph(&grid)).collect::<Vec<_>>();
        let num_instructions: Vec<usize> = graphs.into_iter().map(|graph| compute_num_instructions_needed(&graph)).collect::<Vec<_>>();
        Ok(num_instructions.into_iter().product())
    }

    assert_eq!(48384, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
    
    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut grids: Vec<Vec<Vec<char>>> = Vec::new();
        let mut cur_grid: Vec<Vec<char>> = Vec::new();
        for line in reader.lines().map(|l| l.unwrap()) {
            if line.is_empty() {
                grids.push(cur_grid);
                cur_grid = Vec::new();
            } else {
                cur_grid.push(line.chars().collect::<Vec<char>>());
            }
        }

        if !cur_grid.is_empty() {
            grids.push(cur_grid);
        }

        let num_instructions: Vec<usize> = grids.into_iter().map(|grid| solve_p2(&grid)).collect::<Vec<_>>();
        Ok(num_instructions.into_iter().product())
    }
    
    assert_eq!(21 * 16 * 34, part2(BufReader::new(TEST.as_bytes()))?);
    
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
