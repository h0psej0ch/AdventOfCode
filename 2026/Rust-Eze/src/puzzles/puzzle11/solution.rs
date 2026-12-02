use std::collections::HashMap;

pub fn solve() {
    let file_path = "src/puzzles/puzzle11/input.txt";

    let contents = std::fs::read_to_string(file_path).expect("No input file");
    let s = Solver::new(contents);
    s.one();
    s.two();
}

struct Solver {}

impl Solver {
    fn new(contents: String) -> Self {
        Self {}
    }

    fn one(&self) {
        println!("Puzzle 11.1: {}", "");
    }

    fn two(&self) {
        println!("Puzzle 11.2: {}", "");
    }
}
