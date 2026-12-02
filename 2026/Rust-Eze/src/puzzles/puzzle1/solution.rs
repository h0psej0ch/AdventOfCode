use std::collections::HashMap;

pub fn solve() {
    let file_path = "src/puzzles/puzzle1/input.txt";

    let contents = std::fs::read_to_string(file_path).expect("No input file");

    let s = Solver::new(contents);
    s.one();
    s.two();
}

struct Solver {
    instructions: Vec<(usize)>,
}

impl Solver {
    fn new(contents: String) -> Self {
        Self {
            instructions: contents
                .lines()
                .map(|line: &str| line.parse().unwrap())
                .collect(),
        }
    }
    fn one(&self) {
        let mut values: HashMap<usize, usize> = HashMap::new();
        self.instructions.iter().for_each(|val: &usize| {
            values
                .entry(*val)
                .and_modify(|v: &mut usize| *v += 1)
                .or_insert(1);
        });
        let mut vec: Vec<(usize, usize)> = values.into_iter().collect();
        vec.sort_by(|a, b| b.1.cmp(&a.1));
        println!("Puzzle 1.1: {}", vec[0].0 * vec[1].0 * vec[2].0)
    }

    fn two(&self) {
        let mut values: HashMap<usize, usize> = HashMap::new();
        self.instructions.iter().for_each(|val: &usize| {
            values
                .entry(*val)
                .and_modify(|v: &mut usize| *v += 1)
                .or_insert(1);
        });
        let mut vec: Vec<(usize, usize)> = values.into_iter().collect();
        vec.sort_by(|a, b| a.1.cmp(&b.1));
        println!("Puzzle 1.2: {}", vec[0].0 * vec[1].0 * vec[2].0)
    }
}
