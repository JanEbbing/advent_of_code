use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashSet;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "05";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
";

enum ButtonKind {
    Backspace,
    Octal,
    Replace(usize, usize),
    Divide(usize),
    Multiply(usize),
    PlainNumber(usize),
}

fn parse_number(token: String) -> usize {
    return token.parse::<usize>().unwrap();
}

fn parse_number_or_replace(token: String) -> ButtonKind {
    if token.contains("->") {
        let subtokens = token.split("->").collect::<Vec<_>>();
        return ButtonKind::Replace(parse_number(subtokens[0].to_string()), parse_number(subtokens[1].to_string()));
    } else {
        return ButtonKind::PlainNumber(parse_number(token));
    }
}

fn parse_button(token: String) -> ButtonKind {
    let mut token_chars = token.chars();
    let first_char = token_chars.next();
    return match first_char {
        Some('*') => ButtonKind::Multiply(parse_number(token_chars.as_str().to_string())),
        Some('/') => ButtonKind::Divide(parse_number(token_chars.as_str().to_string())),
        Some('o') => ButtonKind::Octal,
        Some('b') => ButtonKind::Backspace,
        _ => parse_number_or_replace(token),
    };
}

fn calc_number(current_number: &usize, pressed_button: &ButtonKind) -> usize {
    return match pressed_button {
        ButtonKind::Backspace => current_number / 10,
        ButtonKind::Octal => format!("{current_number:o}").parse::<usize>().unwrap(),
        ButtonKind::Multiply(a) => current_number * a,
        ButtonKind::Divide(a) => current_number / a,
        ButtonKind::Replace(from, to) => format!("{current_number}").replace(&from.to_string(), &to.to_string()).parse::<usize>().unwrap(),
        ButtonKind::PlainNumber(num) => current_number * 10 + num,
    };
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut reachable_numbers: HashSet<usize> = HashSet::new();
        reachable_numbers.insert(0);
        let mut answer: HashSet<usize> = HashSet::new();
        let mut buttons: Vec<ButtonKind> = vec![];
        for line in reader.lines().map(|l| l.unwrap()) {
            let button_tokens = line.split(" ");
            for token in button_tokens {
                let mut token_chars = token.chars();
                token_chars.next();
                token_chars.next_back();
                buttons.push(parse_button(token_chars.as_str().to_string()))
            }
        }
        const NUM_BUTTON_PRESSES: usize = 3;
        for _ in 0..NUM_BUTTON_PRESSES {
            let mut nums_with_one_more_press: HashSet<usize> = HashSet::new();
            for num in &reachable_numbers {
                for button in &buttons {
                    nums_with_one_more_press.insert(calc_number(num, button));
                }
            }
            answer = answer.union(&nums_with_one_more_press).copied().collect();
            reachable_numbers = nums_with_one_more_press;
        }

        let mut result: usize = 0;
        for num in answer {
            result += num;
        }
        Ok(result)
    }

    assert_eq!(4268, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
    
    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut reachable_numbers: HashSet<usize> = HashSet::new();
        reachable_numbers.insert(0);
        let mut answer: HashSet<usize> = HashSet::new();
        let mut buttons: Vec<ButtonKind> = vec![];
        for line in reader.lines().map(|l| l.unwrap()) {
            let button_tokens = line.split(" ");
            for token in button_tokens {
                let mut token_chars = token.chars();
                token_chars.next();
                token_chars.next_back();
                buttons.push(parse_button(token_chars.as_str().to_string()))
            }
        }
        let mut found_all_nums = false;

        while !found_all_nums {
            let nums_found_pre = answer.len();
            let mut nums_with_one_more_press: HashSet<usize> = HashSet::new();
            for num in &reachable_numbers {
                for button in &buttons {
                    let new_num = calc_number(num, button);
                    if new_num < 10000 {
                        nums_with_one_more_press.insert(new_num);
                    }
                }
            }
            answer = answer.union(&nums_with_one_more_press).copied().collect();
            let nums_found_post = answer.len();
            if nums_found_post == nums_found_pre {
                found_all_nums = true;
            }
            reachable_numbers = nums_with_one_more_press;
        }

        let mut result: usize = 0;
        for num in answer {
            result += num;
        }
        Ok(result)
    }
    
    assert_eq!(35332647, part2(BufReader::new(TEST.as_bytes()))?);
    
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
