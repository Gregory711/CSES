/*
n = 1 => 1
n = 2 => NO SOLUTION
n = 3 => NO SOLUTION
n = 4 => 2 4 1 3
n = 5 => 2 4 1 3 5

So n >= 4 can just do evens ascending followed by odds ascending
Works since biggest even will be at least 4 and smallest odd always 1 so
diff between them 3 or more and diffs in between evens is always 2 and odds always 2.
*/
use std::io;

fn main() -> Result<(), std::io::Error> {
    // read in input
    let mut lines = io::stdin().lines();
    let line_one: String = lines.next().unwrap().unwrap();

    // parse input
    let n: usize = line_one.trim().parse().expect("Please type a number!");

    // guard statement against no solutions
    if n == 2 || n == 3 {
        println!("NO SOLUTION");
        return Ok(());
    }

    // solve standard cases
    // print evens in ascending order
    let biggest_even: usize = if (n % 2) == 0 { n } else { n - 1 };
    for i in (2..=biggest_even).step_by(2) {
        print!("{} ", i);
    }
    // print odds in ascending order
    let biggest_odd: usize = if (n % 2) == 1 { n } else { n - 1 };
    for i in (1..=biggest_odd).step_by(2) {
        print!("{}", i);
        if i != biggest_odd {
            print!(" ");
        }
    }
    println!("");
    return Ok(());
}
