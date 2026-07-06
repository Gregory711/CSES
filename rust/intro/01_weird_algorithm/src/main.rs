use std::io;

fn main() {
    let mut lines = io::stdin().lines();
    let line_one: String = lines.next().unwrap().unwrap();
    let mut input: u64 = line_one.trim().parse().expect("Please type a number!");
    let mut sequence: Vec<String> = vec![input.to_string()];
    while input != 1 {
        if (input % 2) == 0 {
            input /= 2;
        } else {
            input *= 3;
            input += 1;
        }
        sequence.push(input.to_string());
    }
    println!("{}", sequence.join(" "));
}
