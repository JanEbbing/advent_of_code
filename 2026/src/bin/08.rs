use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "08";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<String> {
        let mut seed: String = "".to_string();
        let mut pass_start: usize = 0;
        let mut pass_length: usize = 0;
        for line in reader.lines().map(|l| l.unwrap()) {
            let tokens = line.split(" ").collect::<Vec<_>>();
            if tokens[0] == "Seed:" {
                seed = tokens[1].to_string();
            } else if tokens[1] == "start:" {
                pass_start = tokens[2].parse::<usize>().unwrap();
            } else if tokens[1] == "length:" {
                pass_length = tokens[2].parse::<usize>().unwrap();
            }
        }
        let mut expanded_phrase: Vec<char> = Vec::new();
        for c in seed.chars() {
            expanded_phrase.push(c);
        }
        let mut i: usize = 1;
        while expanded_phrase.len() < pass_start + pass_length {
            for j in 0..i {
                expanded_phrase.push(expanded_phrase[i+i-2-j]);
            }

            i += 1;
        }
        let mut result_vec: Vec<char> = Vec::new();
        for c in expanded_phrase.iter().skip(pass_start-1) {
            if result_vec.len() == pass_length {
                break;
            }
            result_vec.push(*c);
        }
        Ok(result_vec.iter().cloned().collect::<String>())
    }

    assert_eq!("dceacbed".to_string(), part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn calc_letter(index_to_calc: usize, n: usize, index_to_char: &mut HashMap<usize, char>) {
        if index_to_char.contains_key(&index_to_calc) {
            return;
        }
        
        let iteration: usize = ((-0.5 + (0.25 + 2.0*(index_to_calc as f64) - 2.0 * (n as f64)).sqrt()) + 1.0) as usize;
        let new_index_to_look_up = iteration + n + ((iteration + 1) * iteration)/2 - index_to_calc - 2;
        calc_letter(new_index_to_look_up, n, index_to_char);
        index_to_char.insert(index_to_calc, index_to_char[&new_index_to_look_up]);
    }
    
    fn part2<R: BufRead>(reader: R) -> Result<String> {
        let mut seed: String = "".to_string();
        let mut pass_start: usize = 0;
        let mut pass_length: usize = 0;
        for line in reader.lines().map(|l| l.unwrap()) {
            let tokens = line.split(" ").collect::<Vec<_>>();
            if tokens[0] == "Seed:" {
                seed = tokens[1].to_string();
            } else if tokens[1] == "start:" {
                pass_start = tokens[2].parse::<usize>().unwrap() + 100000000000000;
            } else if tokens[1] == "length:" {
                pass_length = tokens[2].parse::<usize>().unwrap();
            }
        }

        let n = seed.len();
        let mut index_to_char: HashMap<usize, char> = HashMap::new();
        for (i, c) in seed.chars().enumerate() {
            index_to_char.insert(i, c);
        }

        for i in pass_start-1..pass_start-1+pass_length {
            calc_letter(i, n, &mut index_to_char);
        }

        return Ok((pass_start-1..pass_start-1+pass_length).map(|index| index_to_char[&index]).collect::<String>());
    }
    
    assert_eq!("edebcaac".to_string(), part2(BufReader::new(TEST.as_bytes()))?);
    
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
