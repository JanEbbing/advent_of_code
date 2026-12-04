use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::{HashMap,HashSet};
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "03";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";
const TEST2: &str = "\
#...#
.....
.....
.....
#...#
";
const TEST3: &str = "\
.#..#
.....
.....
.#..#
.....
";
const TEST4: &str = "\
.....
.....
.##..
.##..
.....
";
const TEST5: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
const TEST6: &str = "\
#..#
.##.
.##.
#..#
";
const TEST7: &str = "\
#...#
.....
..#.#
.....
#.#.#
";
const TEST8: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
const TEST9: &str = "\
.##..
.##.#
.....
#.##.
..##.
";
const TEST10: &str = "\
#####
#####
#####
#####
#####
";

const TEST11: &str = "\
#...#
.....
.....
.....
#...#
";
const TEST12: &str = "\
.#...
....#
.....
#....
...#.
";
const TEST13: &str = "\
..#..
.....
#...#
.....
..#..
";
const TEST14: &str = "\
....#..
.......
#......
.......
......#
.......
..#....
";
const TEST15: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";
const TEST16: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";
const TEST17: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
const TEST18: &str = "\
#######
#######
#######
#######
#######
#######
#######
";


fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut answer: usize = 0;
        let mut rows: HashMap<usize, HashSet<usize>> = HashMap::new();
        let mut cols: HashMap<usize, HashSet<usize>> = HashMap::new();

        for (row, line) in reader.lines().map(|l| l.unwrap()).enumerate() {
            for (col, c) in line.chars().enumerate() {
                if c == '#' {
                    rows.entry(row).or_insert(HashSet::new()).insert(col);
                    cols.entry(col).or_insert(HashSet::new()).insert(row);
                }
            }
        }
        for (row, column_vals) in &rows {
            for col in column_vals {
                // Check if you can form a square with this
                let cur_row = row;
                let cur_col = col;
                for other_col in column_vals {
                    if other_col <= cur_col {
                        continue;
                    }
                    if cols[cur_col].contains(&(cur_row + (other_col - cur_col))) && cols[other_col].contains(&(cur_row + (other_col - cur_col))) {
                        answer += 1;
                    }
                }
            }
        }
        Ok(answer)
    }

    assert_eq!(5, part1(BufReader::new(TEST.as_bytes()))?);
    assert_eq!(1, part1(BufReader::new(TEST2.as_bytes()))?);
    assert_eq!(1, part1(BufReader::new(TEST3.as_bytes()))?);
    assert_eq!(1, part1(BufReader::new(TEST4.as_bytes()))?);
    assert_eq!(1, part1(BufReader::new(TEST5.as_bytes()))?);
    assert_eq!(2, part1(BufReader::new(TEST6.as_bytes()))?);
    assert_eq!(2, part1(BufReader::new(TEST7.as_bytes()))?);
    assert_eq!(2, part1(BufReader::new(TEST8.as_bytes()))?);
    assert_eq!(2, part1(BufReader::new(TEST9.as_bytes()))?);
    assert_eq!(30, part1(BufReader::new(TEST10.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
    
    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut answer: usize = 0;
        let mut rows: HashMap<i32, HashSet<i32>> = HashMap::new();
        let mut cols: HashMap<i32, HashSet<i32>> = HashMap::new();

        let mut num_rows: i32 = 0;

        for (row, line) in reader.lines().map(|l| l.unwrap()).enumerate() {
            num_rows += 1;
            for (col, c) in line.chars().enumerate() {
                if c == '#' {
                    rows.entry(row.try_into().unwrap()).or_insert(HashSet::new()).insert(col.try_into().unwrap());
                    cols.entry(col.try_into().unwrap()).or_insert(HashSet::new()).insert(row.try_into().unwrap());
                }
            }
        }
        for (row, column_vals) in &rows {
            for col in column_vals {
                // Check if you can form a square with this
                let cur_row = row;
                let cur_col = col;
                for (other_row, other_column_vals) in &rows {
                    for other_col in other_column_vals {
                        // Cur row 0, cur col 3
                        // Other row 0, other col 6
                        if (other_row < cur_row)
                        || (other_row == cur_row && other_col <= cur_col)
                        || (other_col <= cur_col && cur_row <= other_row)
                        || (cur_col - other_row + cur_row) < 0
                        || (cur_row + other_col - cur_col) < 0
                        || (other_row + other_col - cur_col > num_rows) {
                            continue;
                        }
                        if cols.contains_key(&(cur_col - (other_row - cur_row))) && cols[&(cur_col - (other_row - cur_row))].contains(&(cur_row + (other_col - cur_col))) && rows.contains_key(&(other_row + (other_col - cur_col))) && rows[&(other_row + (other_col - cur_col))].contains(&(other_col - (other_row - cur_row))) {
                            answer += 1;
                        }
                    }
                }
            }
        }
        Ok(answer)
    }
    
    assert_eq!(1, part2(BufReader::new(TEST11.as_bytes()))?);
    assert_eq!(1, part2(BufReader::new(TEST12.as_bytes()))?);
    assert_eq!(1, part2(BufReader::new(TEST13.as_bytes()))?);
    assert_eq!(1, part2(BufReader::new(TEST14.as_bytes()))?);
    assert_eq!(6, part2(BufReader::new(TEST15.as_bytes()))?);
    assert_eq!(6, part2(BufReader::new(TEST16.as_bytes()))?);
    assert_eq!(5, part2(BufReader::new(TEST17.as_bytes()))?);
    assert_eq!(196, part2(BufReader::new(TEST18.as_bytes()))?);
    
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
