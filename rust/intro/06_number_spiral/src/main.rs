/*
 Y 1  2  3  4   5
X-----------------
1| 1  2  9  10  25
2| 4  3  8  11  24
3| 5  6  7  12  23
4| 16 15 14 13  22
5| 17 18 19 20  21

Interesting (Y,X):
(1,1): 1^2 = 1
(2,1): 2^2 = 4
(1,3): 3^2 = 9
(4,1): 4^2 = 16
(1,5): 5^2 = 25

So if n is even then:
  n^2 is at (n,1)
else if n is odd then:
  n^2 is at (1,n)

Furthermore, if n is even then:
  (1,n) = (n-1)^2 + 1
else if n is odd then:
  (n,1) = (n-1)^2 + 1

So to determine the value in an arbitrary location (y,x):
  Layer n is max(y,x) and then square is n^2
  Use above patterns to determine layers square location
  Decrement from square the Manhattan distance from the square location
*/
use std::cmp;
use std::io;

fn manhattan_distance(y1: usize, x1: usize, y2: usize, x2: usize) -> usize {
    return y2.abs_diff(y1) + x2.abs_diff(x1);
}

fn main() -> Result<(), std::io::Error> {
    // read in input
    let mut lines = io::stdin().lines();
    let line_one: String = lines.next().unwrap().unwrap();

    // parse input
    let t: usize = line_one.trim().parse().expect("Please type a number!");

    for _i in 0..t {
        let line: String = lines.next().unwrap().unwrap();
        let coords: Vec<&str> = line.split_whitespace().collect();
        let y: usize = coords[0].parse().expect("y is not a number!");
        let x: usize = coords[1].parse().expect("x is not a number!");
        let layer: usize = cmp::max(y, x);
        let layer_y: usize = if layer % 2 == 0 { layer } else { 1 };
        let layer_x: usize = if layer % 2 == 0 { 1 } else { layer };
        println!("{}", layer.pow(2) - manhattan_distance(layer_y, layer_x, y, x));
    }
    return Ok(());
}
