use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "04";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "rgbrgbrgbr";
const TEST2: &str = "?rv";
const TEST3: &str = "o??v???y";
const TEST4: &str = "??bg?v??";
const TEST5: &str = "??b?????";
const TEST6: &str = "???";
const TEST7: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
const TEST8: &str = "\
bb?
g????g?
gy?
b??bv
?????
?vv??b??
??????bg
??????
???rv
?vg
????o?
o?o
???r??
?yy
gv???
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut answer: usize = 0;
        let mut cur_pattern: Vec<char> = vec![];

        for line in reader.lines().map(|l| l.unwrap()) {
            for i in 1..line.len()+1 {
                cur_pattern = vec![];
                for _ in 0..i {
                    cur_pattern.push('?');
                }
                let mut cur_index: usize = 0;
                let mut works: bool = true;
                for c in line.chars() {
                    if c == cur_pattern[cur_index] || c == '?' {
                        cur_index += 1;
                    } else if cur_pattern[cur_index] == '?' {
                        cur_pattern[cur_index] = c;
                        cur_index += 1;
                    } else {
                        works = false;
                        break;
                    }
                    if cur_index >= cur_pattern.len() {
                        cur_index = 0;
                    }
                }
                if works {
                    break;
                }
            }
            answer += cur_pattern.len();
        }
        Ok(answer)
    }

    assert_eq!(3, part1(BufReader::new(TEST.as_bytes()))?);
    assert_eq!(2, part1(BufReader::new(TEST2.as_bytes()))?);
    assert_eq!(5, part1(BufReader::new(TEST3.as_bytes()))?);
    assert_eq!(4, part1(BufReader::new(TEST4.as_bytes()))?);
    assert_eq!(1, part1(BufReader::new(TEST5.as_bytes()))?);
    assert_eq!(1, part1(BufReader::new(TEST6.as_bytes()))?);
    assert_eq!(16, part1(BufReader::new(TEST7.as_bytes()))?);
    assert_eq!(26, part1(BufReader::new(TEST8.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
    
    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut cur_pattern: Vec<char> = vec![];
        let barcode = reader.lines().map(|l| l.unwrap()).collect::<Vec<_>>().join("");

        for i in 1..barcode.len()+1 {
            cur_pattern = vec![];
            for _ in 0..i {
                cur_pattern.push('?');
            }
            let mut cur_index: usize = 0;
            let mut works: bool = true;
            for c in barcode.chars() {
                if c == cur_pattern[cur_index] || c == '?' {
                    cur_index += 1;
                } else if cur_pattern[cur_index] == '?' {
                    cur_pattern[cur_index] = c;
                    cur_index += 1;
                } else {
                    works = false;
                    break;
                }
                if cur_index >= cur_pattern.len() {
                    cur_index = 0;
                }
            }
            if works {
                break;
            }
        }
        Ok(cur_pattern.len())
    }
    
    assert_eq!(16, part2(BufReader::new("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r".as_bytes()))?);
    
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
