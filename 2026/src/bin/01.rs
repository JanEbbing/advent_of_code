use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::{HashMap,HashSet};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "01";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut result: usize = 1;
        let mut counter: HashMap<usize, usize> = HashMap::new();

        for line in reader.lines().map(|l| l.unwrap()) {
            let cur_value = line.parse::<usize>().unwrap();
            *counter.entry(cur_value).or_insert(0) += 1;
        }

        let mut counts_to_val: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut counts_set = HashSet::new();
        for (value, count) in &counter {
            counts_to_val.entry(*count).or_insert(Vec::new()).push(*value);
            counts_set.insert(count);
        }
        let mut counts: Vec<_> = counts_set.into_iter().collect();
        counts.sort();
        counts.reverse();
        let mut i = 0;
        for cur_max_count in &counts {
            for cur_val in &counts_to_val[cur_max_count] {
                result *= cur_val;
                i += 1;
                if i == 3 {
                    break;
                }
            }
            if i == 3 {
                break;
            }
        }

        Ok(result)
    }

    assert_eq!(186276, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
    
    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut result: usize = 1;
        let mut counter: HashMap<usize, usize> = HashMap::new();

        for line in reader.lines().map(|l| l.unwrap()) {
            let cur_value = line.parse::<usize>().unwrap();
            *counter.entry(cur_value).or_insert(0) += 1;
        }

        let mut counts_to_val: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut counts_set = HashSet::new();
        for (value, count) in &counter {
            counts_to_val.entry(*count).or_insert(Vec::new()).push(*value);
            counts_set.insert(count);
        }
        let mut counts: Vec<_> = counts_set.into_iter().collect();
        counts.sort();
        let mut i = 0;
        for cur_min_count in &counts {
            for cur_val in &counts_to_val[cur_min_count] {
                println!("{} min value", cur_val);
                result *= cur_val;
                i += 1;
                if i == 3 {
                    break;
                }
            }
            if i == 3 {
                break;
            }
        }

        Ok(result)
    }
    
    assert_eq!(193050, part2(BufReader::new(TEST.as_bytes()))?);
    
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
