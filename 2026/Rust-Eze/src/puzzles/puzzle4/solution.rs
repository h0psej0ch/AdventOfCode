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
                .map(|code: &Vec<char>| {
                    let mut i = 1;
                    loop {
                        if (0..code.len())
                            .into_group_map_by(|x| x % i)
                            .iter()
                            .all(|(_, group)| {
                                group.iter().combinations(2).all(|comb: Vec<&usize>| {
                                    equal_char(code[*comb[0]], code[*comb[1]])
                                })
                            })
                        {
                            break;
                        } else {
                            i += 1;
                        }
                    }
                    i
                })
                .sum::<usize>()
        );
    }

    fn two(&self) {
        let flattened = self.barcodes.iter().flatten().collect::<Vec<&char>>();
        let mut i = 1;
        loop {
            if (0..flattened.len())
                .into_group_map_by(|x| x % i)
                .iter()
                .all(|(_, group)| {
                    group.iter().combinations(2).all(|comb: Vec<&usize>| {
                        equal_char(*flattened[*comb[0]], *flattened[*comb[1]])
                    })
                })
            {
                break;
            } else {
                i += 1;
            }
        }
        println!("Puzzle 4.2: {:?}", i);
    }
}

fn equal_char(a: char, b: char) -> bool {
    a == '?' || b == '?' || a == b
}
