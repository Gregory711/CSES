use std::cmp;
use std::io;

fn main() -> Result<(), std::io::Error> {
    // read in input
    let mut lines = io::stdin().lines();
    let input: String = lines.next().unwrap().unwrap();
    let dna: Vec<char> = input.chars().collect();

    // calculate longest repetition!
    let mut longest: i64 = 0;
    let mut current: i64 = 0;
    for i in 0..dna.len() {
        if i > 0 && dna[i] != dna[i - 1] {
            current = 0;
        }
        current += 1;
        longest = cmp::max(current, longest);
    }
    println!("{}", longest);
    return Ok(());
}
