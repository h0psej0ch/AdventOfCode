use itertools::Itertools;

pub fn solve() {
    let file_path = "src/puzzles/puzzle2/input.txt";

    let contents = std::fs::read_to_string(file_path).expect("No input file");
    let s = Solver::new(contents);
    s.one();
    s.two();
}

struct Solver {
    program: Vec<char>,
}

fn decode(input: char) -> usize {
    match input {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 0,
    }
}

impl Solver {
    fn new(contents: String) -> Self {
        Self {
            program: contents.strip_suffix("\n").unwrap().chars().collect(),
        }
    }

    fn one(&self) {
        println!(
            "Puzzle 2.1: {:?}",
            if decode(self.program[0]) != 0 {
                decode(self.program[0])
            } else {
                6
            } + self
                .program
                .iter()
                .tuple_windows()
                .map(|(a, b): (&char, &char)| {
                    let a1 = decode(*a);
                    let mut b1 = decode(*b);
                    if a1 >= b1 {
                        b1 += 6;
                    }
                    b1 - a1
                })
                .sum::<usize>()
        );
    }

    fn two(&self) {
        let mut copy = self.program.clone();
        copy.sort_by_key(|a| 6 - decode(*a));
        println!(
            "Puzzle 2.2: {:?}",
            decode(copy[0])
                + copy
                    .iter()
                    .tuple_windows()
                    .map(|(a, b): (&char, &char)| {
                        let a1 = decode(*a);
                        let mut b1 = decode(*b);
                        if a1 >= b1 {
                            b1 += 6;
                        }
                        b1 - a1
                    })
                    .sum::<usize>()
        );
    }
}
