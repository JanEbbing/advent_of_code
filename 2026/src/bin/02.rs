use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use code_timing_macros::time_snippet;
use std::collections::HashMap;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "02";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "obbvb";
const TEST2: &str = "roygbv";
const TEST3: &str = "vbgyor";
const TEST4: &str = "vvvvvv";
const TEST5: &str = "rybryb";
const TEST6: &str = "vrvbvg";
const TEST7: &str = "groovyyoyo";
const TEST8: &str = "roygbvroygbvroygbv";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut cur_pos: i32 = 0;
        let mut answer: usize = 0;
        for line in reader.lines().map(|l| l.unwrap()) {
            for c in line.chars() {
                let new_pos: i32 = match c {
                    'r' => 0,
                    'o' => 1,
                    'y' => 2,
                    'g' => 3,
                    'b' => 4,
                    'v' => 5,
                    _ => todo!(),
                };
                if new_pos - cur_pos > 0 {
                    answer += (new_pos - cur_pos) as usize;
                } else {
                    answer += (new_pos - cur_pos + 6) as usize;
                }
                cur_pos = new_pos;
            }
        }
        return Ok(answer);
    }

    assert_eq!(16, part1(BufReader::new(TEST.as_bytes()))?);
    assert_eq!(11, part1(BufReader::new(TEST2.as_bytes()))?);
    assert_eq!(30, part1(BufReader::new(TEST3.as_bytes()))?);
    assert_eq!(35, part1(BufReader::new(TEST4.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
    
    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut counter: HashMap<char, usize> = HashMap::new();
        for line in reader.lines().map(|l| l.unwrap()) {
            for c in line.chars() {
                *counter.entry(c).or_insert(0) += 1;
            }
        }
        let mut cur_pos: usize = 0;
        let mut result: usize = 0;
        for (i, c) in ['r', 'v', 'b', 'g', 'y', 'o'].iter().enumerate() {
            let cur_count = *counter.entry(*c).or_insert(0);
            if cur_count > 0 {
                let mut cur_dist = (12 - cur_pos - i) % 6;
                if cur_dist == 0 {
                    cur_dist = 6;
                }
                result += cur_dist;
                cur_pos = 6-i;
            }
            if cur_count > 1 {
                result += 6 * (cur_count - 1)
            }
        }
        return Ok(result);
    }
    
    assert_eq!(32, part2(BufReader::new(TEST5.as_bytes()))?);
    assert_eq!(33, part2(BufReader::new(TEST6.as_bytes()))?);
    assert_eq!(55, part2(BufReader::new(TEST7.as_bytes()))?);
    assert_eq!(103, part2(BufReader::new(TEST8.as_bytes()))?);
    
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
