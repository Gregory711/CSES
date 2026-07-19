use std::cmp;
use std::io;

fn main() -> Result<(), std::io::Error> {
    // read in input
    let mut lines = io::stdin().lines();
    let line_one: String = lines.next().unwrap().unwrap();
    let line_two: String = lines.next().unwrap().unwrap();

    // parse input
    let n: usize = line_one.trim().parse().expect("Please type a number!");
    let input: Vec<&str> = line_two.split_whitespace().collect();
    let numbers: Vec<usize> = input
        .iter()
        .map(|x| x.parse::<usize>().unwrap())
        .collect();

    // calculate what it takes to make array increasing
    // use biggest so far instead of last value so early big value can bubble up e.g. 1000 1 1 1
    let mut moves: usize = 0;
    let mut biggest_so_far: usize = 0;
    for i in 1..n {
        biggest_so_far = cmp::max(numbers[i - 1], biggest_so_far);
        if numbers[i] < biggest_so_far {
            moves += biggest_so_far - numbers[i]
        }
    }
    println!("{}", moves);
    return Ok(());
}
