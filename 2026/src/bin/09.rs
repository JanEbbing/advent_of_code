use anyhow::*;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;
use std::collections::VecDeque;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use adv_code_2026::*;

const DAY: &str = "09";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
F-7
|#|
L-J
";

const TEST2: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
";

const TEST3: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

const TEST4: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";

#[derive(Clone, Hash, Eq, PartialEq)]
enum ConnectionStatus {
    UNKNOWN,
    CONNECTED,
    UNCONNECTED
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn read_board<R: BufRead>(reader: R) -> Vec<Vec<char>> {
        let mut result: Vec<Vec<char>> = Vec::new();
        for line in reader.lines().map(|l| l.unwrap()) {
            result.push(line.chars().collect::<Vec<char>>());
        }
        return result;
    }

    fn get_neighbors(x: usize, y: usize, n: usize, m: usize) -> Vec<(usize, usize)> {
        let mut result: Vec<(usize, usize)> = Vec::new();
        if x > 0 { result.push((x-1, y)); }
        if x < n-1 { result.push((x+1, y)) }
        if y > 0 { result.push((x, y-1)) }
        if y < m-1 { result.push((x, y+1)) }
        return result;
    }

    fn compute_connection_status_of_cell(x: usize, y: usize, n: usize, m: usize, board: &Vec<Vec<char>>) -> (ConnectionStatus, ConnectionStatus, ConnectionStatus, ConnectionStatus) {
        let mut up: ConnectionStatus = ConnectionStatus::UNKNOWN;
        let mut down: ConnectionStatus = ConnectionStatus::UNKNOWN;
        let mut left: ConnectionStatus = ConnectionStatus::UNKNOWN;
        let mut right: ConnectionStatus = ConnectionStatus::UNKNOWN;
        if x == 0 || vec!['#', 'L', 'J', '-'].contains(&board[x-1][y]) {
            up = ConnectionStatus::UNCONNECTED;
        } else if x > 0 && vec!['F', '7', '|'].contains(&board[x-1][y]) {
            up = ConnectionStatus::CONNECTED;
        }
        if x == n-1 || vec!['#', 'F', '7', '-'].contains(&board[x+1][y]) {
            down = ConnectionStatus::UNCONNECTED;
        } else if x < n-1 && vec!['|', 'L', 'J'].contains(&board[x+1][y]) {
            down = ConnectionStatus::CONNECTED;
        }
        if y == 0 || vec!['#', '|', 'J', '7'].contains(&board[x][y-1]) {
            left = ConnectionStatus::UNCONNECTED;
        } else if y > 0 && vec!['-', 'L', 'F'].contains(&board[x][y-1]) {
            left = ConnectionStatus::CONNECTED;
        }
        if y == m-1 || vec!['#', '|', 'F', 'L'].contains(&board[x][y+1]) {
            right = ConnectionStatus::UNCONNECTED;
        } else if y < m-1 && vec!['-', '7', 'J'].contains(&board[x][y+1]) {
            right = ConnectionStatus::CONNECTED;
        }
        return (up, down, left, right);
    }

    fn fill_in_board(board: &mut Vec<Vec<char>>) {
        let n = board.len();
        let m = board[0].len();

        let mut visited: Vec<Vec<bool>> = Vec::new();
        for _ in 0..n {
            visited.push(vec![false; m]);
        }

        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        queue.push_back((0,0));

        while !queue.is_empty() {
            let Some((x, y)) = queue.pop_front() else { panic!() };
            if !visited[x][y] {
                visited[x][y] = true;
                for neighbor in get_neighbors(x, y, n, m) {
                    if !visited[neighbor.0][neighbor.1] { queue.push_back(neighbor); }
                }
                // deduce spot
                let mut new_value: Option<char> = None;
                if board[x][y] == '.' {
                    // top left corner
                    if x == 0 && y == 0 {
                        new_value = Some('F');
                    } else if x == 0 && y == m-1 {
                        new_value = Some('7');
                    } else if x == n-1 && y == 0 {
                        new_value = Some('L');
                    } else if x == n-1 && y == m-1 {
                        new_value = Some('J');
                    } else {
                        let (up, down, left, right) = compute_connection_status_of_cell(x, y, n, m, &board);
                        let mut counter: HashMap<ConnectionStatus, usize> = HashMap::new();
                        for status in vec![up.clone(), down.clone(), left.clone(), right.clone()] {
                            *counter.entry(status).or_default() += 1;
                        }
                        if *counter.entry(ConnectionStatus::CONNECTED).or_default() == 2 {
                            if right == ConnectionStatus::CONNECTED {
                                if left == ConnectionStatus::CONNECTED {
                                    new_value = Some('-');
                                } else if up == ConnectionStatus::CONNECTED {
                                    new_value = Some('L');
                                } else if down == ConnectionStatus::CONNECTED {
                                    new_value = Some('F');
                                }
                            } else if left == ConnectionStatus::CONNECTED {
                                if up == ConnectionStatus::CONNECTED {
                                    new_value = Some('J');
                                } else if down == ConnectionStatus::CONNECTED {
                                    new_value = Some('7');
                                }
                            } else {
                                new_value = Some('|');
                            }
                        } else if *counter.entry(ConnectionStatus::UNCONNECTED).or_default() == 2 {
                            if right == ConnectionStatus::UNCONNECTED {
                                if left == ConnectionStatus::UNCONNECTED {
                                    new_value = Some('|');
                                } else if up == ConnectionStatus::UNCONNECTED {
                                    new_value = Some('7');
                                } else if down == ConnectionStatus::UNCONNECTED {
                                    new_value = Some('J');
                                }
                            } else if left == ConnectionStatus::UNCONNECTED {
                                if up == ConnectionStatus::UNCONNECTED {
                                    new_value = Some('F');
                                } else if down == ConnectionStatus::UNCONNECTED {
                                    new_value = Some('L');
                                }
                            } else {
                                new_value = Some('-');
                            }
                        }
                    }
                }
                if let Some(new_char) = new_value {
                    board[x][y] = new_char;
                    for neighbor in get_neighbors(x, y, n, m) {
                        visited[neighbor.0][neighbor.1] = false;
                        queue.push_back(neighbor);
                    }
                }
            }
        }
    }

    fn score_final_board(board: &Vec<Vec<char>>) -> usize {
        let mut result: usize = 0;
        let n = board.len();
        let m = board[0].len();
        for i in 0..n {
            for j in 0..m {
                result += match board[i][j] {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0
                } * (1+i+1000*j);
            }
        }
        return result;
    }

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut board = read_board(reader);
        fill_in_board(&mut board);
        Ok(score_final_board(&board))
    }

    assert_eq!(50104, score_final_board(&read_board(BufReader::new(TEST.as_bytes()))));
    assert_eq!(1853455, score_final_board(&read_board(BufReader::new(TEST2.as_bytes()))));

    assert_eq!(50104, part1(BufReader::new(TEST.as_bytes()))?);
    assert_eq!(1853455, part1(BufReader::new(TEST2.as_bytes()))?);
    assert_eq!(1853455, part1(BufReader::new(TEST3.as_bytes()))?);
    

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");
   
    fn find_colors(board: &Vec<Vec<char>>) -> Vec<Vec<usize>> {
        let mut cur_color = 1;
        let mut result: Vec<Vec<usize>> = Vec::new();
        let mut visited: Vec<Vec<bool>> = Vec::new();
        for _ in 0..board.len() {
            result.push(vec![0; board[0].len()]);
            visited.push(vec![false; board[0].len()]);
        }
        
        return result;
    }

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut board = read_board(reader);

        fill_in_board(&mut board);

        println!("Printing deterministically filled in board");

        let colors = find_colors(&board);

        let n = board.len();
        let m = board[0].len();

        let mut candidates: Vec<Vec<Vec<char>>> = Vec::new();
        for _ in 0..n {
            candidates.push(vec![vec![]; m]);
        }
        for i in 0..n {
            for j in 0..m {
                if board[i][j] == '.' {
                    let mut options: Vec<char> = Vec::new();
                    let (up, down, left, right) = compute_connection_status_of_cell(i, j, n, m, &board);
                    if (up == ConnectionStatus::CONNECTED && down != ConnectionStatus::UNCONNECTED) || up != ConnectionStatus::UNCONNECTED && down == ConnectionStatus::CONNECTED {
                        options.push('|');
                    }
                    if (left == ConnectionStatus::CONNECTED && down != ConnectionStatus::UNCONNECTED) || left != ConnectionStatus::UNCONNECTED && down == ConnectionStatus::CONNECTED {
                        options.push('7');
                    }
                    if (right == ConnectionStatus::CONNECTED && down != ConnectionStatus::UNCONNECTED) || right != ConnectionStatus::UNCONNECTED && down == ConnectionStatus::CONNECTED {
                        options.push('F');
                    }
                    if (left == ConnectionStatus::CONNECTED && up != ConnectionStatus::UNCONNECTED) || left != ConnectionStatus::UNCONNECTED && up == ConnectionStatus::CONNECTED {
                        options.push('J');
                    }
                    if (left == ConnectionStatus::CONNECTED && right != ConnectionStatus::UNCONNECTED) || left != ConnectionStatus::UNCONNECTED && right == ConnectionStatus::CONNECTED {
                        options.push('-');
                    }
                    if (right == ConnectionStatus::CONNECTED && up != ConnectionStatus::UNCONNECTED) || right != ConnectionStatus::UNCONNECTED && up == ConnectionStatus::CONNECTED {
                        options.push('L');
                    }
                }
            }
        }

        for row in &board {
            println!("{}", row.iter().collect::<String>());
        }
        
        Ok(score_final_board(&board))
    }
    
    assert_eq!(50104, part2(BufReader::new(TEST.as_bytes()))?);
    assert_eq!(1853455, part2(BufReader::new(TEST2.as_bytes()))?);
    assert_eq!(662985, part2(BufReader::new(TEST4.as_bytes()))?);
    assert_eq!(2663193, part2(BufReader::new(TEST3.as_bytes()))?);
    
    
    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
