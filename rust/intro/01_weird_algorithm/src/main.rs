use std::io;

fn main() {
    println!("hello world!");

    let mut lines = io::stdin().lines();
    let line_one = lines.next().unwrap().unwrap();
    println!("{}", line_one);
}
