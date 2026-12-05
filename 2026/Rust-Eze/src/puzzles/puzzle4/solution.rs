use itertools::Itertools;

pub fn solve() {
    let file_path = "src/puzzles/puzzle4/input.txt";

    let contents = std::fs::read_to_string(file_path).expect("No input file");
    let s = Solver::new(contents);
    s.one();
    s.two();
}

struct Solver {
    barcodes: Vec<Vec<char>>,
}

impl Solver {
    fn new(contents: String) -> Self {
        Self {
            barcodes: contents
                .lines()
                .map(|line| line.chars().collect())
                .collect(),
        }
    }

    fn one(&self) {
        println!(
            "Puzzle 4.1: {}",
            self.barcodes
                .iter()
                .map(|code: &Vec<char>| { barcode(code) })
                .sum::<usize>()
        );
    }

    fn two(&self) {
        let flattened = self
            .barcodes
            .clone()
            .into_iter()
            .flatten()
            .collect::<Vec<char>>();
        println!("Puzzle 4.2: {:?}", barcode(&flattened));
    }
}

fn barcode(code: &[char]) -> usize {
    let mut length = 1;
    loop {
        if (0..length).all(|i| {
            let mut current = i;
            let mut to_check = '?';
            while current < code.len() {
                if to_check == '?' && code[current] != '?' {
                    to_check = code[current];
                } else if to_check != '?' && code[current] != '?' && to_check != code[current] {
                    return false;
                }
                current += length;
            }
            true
        }) {
            break;
        }
        length += 1;
    }
    length
}
