pub fn solve() {
    let file_path = "src/puzzles/puzzle10/input.txt";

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
        println!("Puzzle 10.1: {}", "");
    }

    fn two(&self) {
        println!("Puzzle 10.2: {}", "");
    }
}
