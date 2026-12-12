use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;
use good_lp::{constraint, variables, variable, default_solver, SolverModel, Solution, Variable};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "07";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

enum InstructionType {
    RELATIVE(String,i32,i32),
    BETWEEN(String,String),
}
enum InstructionTypePart2 {
    AT(i32,i32),
    RELATIVE(String,i32,i32),
    BETWEEN(String,String),
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn calc_coords(target: String, instructions: &HashMap<String, InstructionType>, coordinates: &mut HashMap<String, (i32, i32)>) -> (i32, i32) {
        if coordinates.contains_key(&target) {
            return coordinates[&target];
        }
        let cur_instruction = &instructions[&target];
        match cur_instruction {
            InstructionType::RELATIVE(relative_to_name, rel_x, rel_y) => {
                let (other_x, other_y) = calc_coords(relative_to_name.to_string(), instructions, coordinates);
                let (target_x, target_y) = (other_x + rel_x, other_y + rel_y);
                coordinates.insert(target, (target_x, target_y));
                return (target_x, target_y);
            },
            InstructionType::BETWEEN(between_a, between_b) => {
                let (a_x, a_y) = calc_coords(between_a.to_string(), instructions, coordinates);
                let (b_x, b_y) = calc_coords(between_b.to_string(), instructions, coordinates);
                let (target_x, target_y) = ((a_x + b_x)/2, (a_y + b_y)/2);
                coordinates.insert(target, (target_x, target_y));
                return (target_x, target_y);
            }
        }
    }

    fn part1<R: BufRead>(reader: R, thing: String) -> Result<(usize, usize)> {
        let mut instructions: HashMap<String, InstructionType> = HashMap::new();
        let mut coordinates: HashMap<String, (i32, i32)> = HashMap::new();
        for line in reader.lines().map(|l| l.unwrap()) {
            let tokens = line.split(" ").collect::<Vec<_>>();
            let cur_thing: String = tokens[0].to_string();
            if tokens.contains(&"at") {
                let (x,y) = tokens[3].split_once(",").unwrap();
                coordinates.insert(cur_thing, (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()));
            } else if tokens.contains(&"from") {
                let (x,y) = tokens[2].split_once(",").unwrap();
                instructions.insert(cur_thing, InstructionType::RELATIVE(tokens[4].to_string(), x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()));
            } else {
                instructions.insert(cur_thing, InstructionType::BETWEEN(tokens[3].to_string(), tokens[5].to_string()));
            }
        }

        let (res_x, res_y) = calc_coords(thing, &instructions, &mut coordinates);
        println!("Solution {},{}", res_x, res_y);

        Ok((usize::try_from(res_x)?, usize::try_from(res_y)?))
    }

    assert_eq!((10185, 13797), part1(BufReader::new(TEST.as_bytes()), "SHOVEL".to_string())?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let (result_x, result_y) = time_snippet!(part1(input_file, "SHOVEL".to_string())?);
    println!("Result = {},{}", result_x, result_y);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
    
    fn part2<R: BufRead>(reader: R) -> Result<(usize, usize)> {
        let mut instructions: HashMap<String, Vec<InstructionTypePart2>> = HashMap::new();
        let mut mentioned_in: HashMap<String, Vec<String>> = HashMap::new();
        let mut coordinates: HashMap<String, (i32, i32)> = HashMap::new();
        for line in reader.lines().map(|l| l.unwrap()) {
            let tokens = line.split(" ").collect::<Vec<_>>();
            let cur_thing: String = tokens[0].to_string();
            if tokens.contains(&"at") {
                let (x,y) = tokens[3].split_once(",").unwrap();
                let coords = (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap());
                coordinates.insert(cur_thing.clone(), coords);
                instructions.entry(cur_thing.clone()).or_default().push(InstructionTypePart2::AT(coords.0, coords.1));
            } else if tokens.contains(&"from") {
                let (x,y) = tokens[2].split_once(",").unwrap();
                let relative_target = tokens[4].to_string();
                instructions.entry(cur_thing.clone()).or_default().push(InstructionTypePart2::RELATIVE(relative_target.clone(), x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()));
                mentioned_in.entry(relative_target).or_default().push(cur_thing);
            } else {
                let between_1 = tokens[3].to_string();
                let between_2 = tokens[5].to_string();
                instructions.entry(cur_thing.clone()).or_default().push(InstructionTypePart2::BETWEEN(between_1.clone(), between_2.clone()));
                mentioned_in.entry(between_1).or_default().push(cur_thing.clone());
                mentioned_in.entry(between_2).or_default().push(cur_thing);
            }
        }
        variables!{vars:};

        let mut variables_map_x: HashMap<String, Variable> = HashMap::new();
        let mut variables_map_y: HashMap<String, Variable> = HashMap::new();
        for (cur_name, instrs) in &instructions {
            for instruction in instrs {
                match instruction {
                    InstructionTypePart2::AT(_, _) => {
                        if !variables_map_x.contains_key(cur_name) {
                            variables_map_x.insert(cur_name.clone(), vars.add(variable()));
                            variables_map_y.insert(cur_name.clone(), vars.add(variable()));
                        }
                    },
                    InstructionTypePart2::BETWEEN(between_a, between_b) => {
                        if !variables_map_x.contains_key(cur_name) {
                            variables_map_x.insert(cur_name.clone(), vars.add(variable()));
                            variables_map_y.insert(cur_name.clone(), vars.add(variable()));
                        }
                        if !variables_map_x.contains_key(between_a) {
                            variables_map_x.insert(between_a.clone(), vars.add(variable()));
                            variables_map_y.insert(between_a.clone(), vars.add(variable()));
                        }
                        if !variables_map_x.contains_key(between_b) {
                            variables_map_x.insert(between_b.clone(), vars.add(variable()));
                            variables_map_y.insert(between_b.clone(), vars.add(variable()));
                        }
                    },
                    InstructionTypePart2::RELATIVE(relative_to, _, _) => {
                        if !variables_map_x.contains_key(cur_name) {
                            variables_map_x.insert(cur_name.clone(), vars.add(variable()));
                            variables_map_y.insert(cur_name.clone(), vars.add(variable()));
                        }
                        if !variables_map_x.contains_key(relative_to) {
                            variables_map_x.insert(relative_to.clone(), vars.add(variable()));
                            variables_map_y.insert(relative_to.clone(), vars.add(variable()));
                        }
                    },
                }
            }
        }

        let mut solution = vars.maximise(0).using(default_solver);
        for (cur_name, instrs) in &instructions {
            for instruction in instrs {
                match instruction {
                    InstructionTypePart2::AT(x, y) => {
                        solution = solution.with(constraint!(variables_map_x[cur_name] == *x));
                        solution = solution.with(constraint!(variables_map_y[cur_name] == *y));
                    },
                    InstructionTypePart2::BETWEEN(between_a, between_b) => {
                        solution = solution.with(constraint!(2 * variables_map_x[cur_name] == variables_map_x[between_a] + variables_map_x[between_b]));
                        solution = solution.with(constraint!(2 * variables_map_y[cur_name] == variables_map_y[between_a] + variables_map_y[between_b]));
                    },
                    InstructionTypePart2::RELATIVE(relative_to, delta_x, delta_y) => {
                        solution = solution.with(constraint!(variables_map_x[cur_name] == variables_map_x[relative_to] + *delta_x));
                        solution = solution.with(constraint!(variables_map_y[cur_name] == variables_map_y[relative_to] + *delta_y));
                    },
                }
            }
        }

        let lp_answer = solution.solve().expect("AOC should be solvable");
        let res_x = lp_answer.value(variables_map_x["X"]).round();
        let res_y = lp_answer.value(variables_map_y["X"]).round();

        // let mut computing: HashSet<String> = HashSet::new();
        // let Some((res_x, res_y)) = calc_coords2("X".to_string(), &instructions, &mut coordinates, &mentioned_in, &mut computing) else { println!("Error!"); panic!("Error");};
        println!("Solution {},{}", res_x, res_y);

        Ok((res_x as usize, res_y as usize))
    }
    
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let (result_x, result_y) = time_snippet!(part2(input_file)?);
    println!("Result = {}, {}", result_x, result_y);
    //endregion

    Ok(())
}
