use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "11";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn parse_and_evaluate_condition(condition: &str, acc: i64) -> bool {
        let tokens = condition.split(" ").collect::<Vec<&str>>();
        let comparator: i64 = tokens[2].parse::<i64>().unwrap();
        if tokens[1] == "<" {
            return acc < comparator;
        } else if tokens[1] == ">" {
            return acc > comparator;
        } else {
            panic!();
        }
    }

    fn parse_and_apply_instruction(instruction: &str, acc: i64) -> i64 {
        let tokens = instruction.split(" ").collect::<Vec<&str>>();
        if tokens[3] == "+" {
            return acc + tokens[4].parse::<i64>().unwrap();
        } else if tokens[3] == "-" {
            return tokens[2].parse::<i64>().unwrap() - acc;
        } else {
            panic!();
        }
    }

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut acc: i64 = 2026;
        for line in reader.lines().map(|l| l.unwrap()) {
            if line.contains("if") {
                let (instruction, condition) = line.split_once(" if ").unwrap();
                if parse_and_evaluate_condition(&condition, acc) {
                    acc = parse_and_apply_instruction(&instruction, acc);
                }
            } else {
                acc = parse_and_apply_instruction(&line, acc);
            }
        }
        Ok(acc as usize)
    }

    assert_eq!(3545, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    // println!("\n=== Part 2 ===");
    
    // fn part2<R: BufRead>(reader: R) -> Result<usize> {
    //     Ok(0)
    // }
    
    // // TODO: Set the expected answer for the test input
    // assert_eq!(0, part2(BufReader::new(TEST.as_bytes()))?);
    
    // let input_file = BufReader::new(File::open(INPUT_FILE)?);
    // let result = time_snippet!(part2(input_file)?);
    // println!("Result = {}", result);
    //endregion

    Ok(())
}
