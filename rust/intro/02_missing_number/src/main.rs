use std::io;

fn main() -> Result<(), std::io::Error> {
    // read in input
    let mut lines = io::stdin().lines();
    let line_one: String = lines.next().unwrap().unwrap();
    let line_two: String = lines.next().unwrap().unwrap();

    // parse input
    let n: usize = line_one.trim().parse().expect("Please type a number!");
    let numbers: Vec<&str> = line_two.split_whitespace().collect();

    // seen[0] == true => saw the number 1
    let mut seen = vec![false; n];

    // check who isn't missing
    for number in 0..numbers.len() {
        seen[numbers[number].parse::<usize>().unwrap() - 1] = true;
    }

    // find the missing number!
    for (i, saw) in seen.iter().enumerate() {
        if !saw {
            println!("{}", i + 1);
            return Ok(());
        }
    }
    return Err(io::Error::new(io::ErrorKind::Other, "no missing number found"));
}
