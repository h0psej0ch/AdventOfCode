use itertools::Itertools;
use std::collections::{HashMap, HashSet};

pub fn solve() {
    let file_path = "src/puzzles/puzzle3/input.txt";

    let contents = std::fs::read_to_string(file_path).expect("No input file");
    let mut s = Solver::new(contents);
    s.one();
    s.two();
}

struct Solver {
    height: usize,
    forest: HashMap<usize, HashSet<usize>>,
    solution_1: Option<usize>,
}

impl Solver {
    fn new(contents: String) -> Self {
        Self {
            height: contents.split("\n").collect::<Vec<_>>().len(),
            forest: contents
                .split("\n")
                .enumerate()
                .map(|(y, line)| {
                    (
                        y,
                        line.chars()
                            .enumerate()
                            .filter_map(|(x, c)| match c {
                                '#' => Some(x),
                                _ => None,
                            })
                            .collect(),
                    )
                })
                .collect(),
            solution_1: None,
        }
    }

    fn one(&mut self) {
        self.solution_1 = Some(
            self.forest
                .keys()
                .map(|y1| {
                    self.forest
                        .get(y1)
                        .unwrap()
                        .iter()
                        .sorted()
                        .combinations(2)
                        .filter(|lower| {
                            let upper = self.forest.get(&(y1 + lower[1] - lower[0]));
                            match upper {
                                Some(upper_set) => {
                                    upper_set.contains(lower[0]) && upper_set.contains(lower[1])
                                }
                                None => false,
                            }
                        })
                        .count()
                })
                .sum::<usize>(),
        );
        println!("Puzzle 3.1: {:?}", self.solution_1.unwrap());
    }

    fn two(&self) {
        println!(
            "Puzzle 3.2: {:?}",
            self.forest
                .keys()
                .sorted()
                .map(|y1| self
                    .forest
                    .get(y1)
                    .unwrap()
                    .iter()
                    .map(|x1| self
                        .forest
                        .keys()
                        .filter(|y2| y2 > &y1)
                        .map(|y2| self
                            .forest
                            .get(y2)
                            .unwrap()
                            .iter()
                            .filter(|x2| {
                                if *x2 > x1 && **x2 >= (y2 - y1) && *x1 >= (y2 - y1) {
                                    let x3 = *x2 - (y2 - y1);
                                    let x4 = x1 - (y2 - y1);
                                    let y3 = y2 + (*x2 - x1);
                                    let y4 = y1 + (*x2 - x1);
                                    y3 < self.height
                                        && y4 < self.height
                                        && self.forest.contains_key(&y3)
                                        && self.forest.contains_key(&y4)
                                        && self.forest.get(&y3).unwrap().contains(&x3)
                                        && self.forest.get(&y4).unwrap().contains(&x4)
                                } else {
                                    false
                                }
                            })
                            .count())
                        .sum::<usize>())
                    .sum::<usize>())
                .sum::<usize>()
                + self.solution_1.unwrap()
        );
    }
}
