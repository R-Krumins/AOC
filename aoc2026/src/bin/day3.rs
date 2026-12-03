use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Tree,
    Empty,
}

fn part1(input: &[u8]) -> u64 {
    let height = input.iter().filter(|&&b| b == b'\n').count();
    let width = input
        .iter()
        .position(|&b| b == b'\n')
        .unwrap_or(input.len());

    let mut forest = vec![Cell::Empty; height * width];

    let mut i = 0;
    for b in input {
        if *b == b'\n' {
            continue;
        } else if *b == b'#' {
            forest[i] = Cell::Tree;
        }
        i += 1;
    }

    let mut square_count = 0u64;
    let is_tree = |x: usize, y: usize| forest[y * height + x] == Cell::Tree;
    for y in 0..height {
        for x in 0..width {
            if is_tree(x, y) {
                let mut i = 1;
                loop {
                    let x2 = x + i;
                    let y2 = y + i;
                    if x2 >= width || y2 >= height {
                        break;
                    };
                    if is_tree(x2, y) && is_tree(x, y2) && is_tree(x2, y2) {
                        square_count += 1;
                    }
                    i += 1;
                }
            }
        }
    }
    square_count
}

type Square = [(usize, usize); 4];

fn part2(input: &[u8]) -> u64 {
    let height = input.iter().filter(|&&b| b == b'\n').count();
    let width = input
        .iter()
        .position(|&b| b == b'\n')
        .unwrap_or(input.len());

    let mut forest = vec![Cell::Empty; height * width];

    let mut i = 0;
    for b in input {
        if *b == b'\n' {
            continue;
        } else if *b == b'#' {
            forest[i] = Cell::Tree;
        }
        i += 1;
    }

    let mut squares: HashSet<Square> = HashSet::new();
    let is_tree = |x, y| forest.get(y * height + x) == Some(&Cell::Tree);
    for y in 0..height {
        for x in 0..width {
            if is_tree(x, y) {
                for dy in 0..height - y {
                    for dx in 1..width - x {
                        if x.checked_sub(dy).is_none() {
                            continue;
                        }
                        let mut points = [
                            (x, y),
                            (x + dx, y + dy),
                            (x + dx - dy, y + dy + dx),
                            (x - dy, y + dx),
                        ];

                        if points.iter().all(|(x, y)| is_tree(*x, *y)) {
                            points.sort_unstable();
                            squares.insert(points);
                        }
                    }
                }
            }
        }
    }

    squares.len() as u64
}

fn main() {
    aoc::run(3, part1, part2);
}
