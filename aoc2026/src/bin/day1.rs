use std::{cmp::Reverse, collections::HashMap};

fn part1(input: &[u8]) -> u64 {
    let numbs: Vec<u32> = input
        .strip_suffix(b"\n")
        .unwrap_or(input)
        .split(|x| *x == b'\n')
        .map(to_number)
        .collect();
    let mut map: HashMap<u32, u32> = HashMap::new();
    for numb in numbs {
        *map.entry(numb).or_insert(0) += 1;
    }
    let mut numbs: Vec<(u32, u32)> = map.into_iter().collect();
    numbs.sort_by_key(|n| Reverse(n.1));
    (numbs[0].0 * numbs[1].0 * numbs[2].0) as u64
}

fn part2(input: &[u8]) -> u64 {
    let numbs: Vec<u32> = input
        .strip_suffix(b"\n")
        .unwrap_or(input)
        .split(|x| *x == b'\n')
        .map(to_number)
        .collect();
    let mut map: HashMap<u32, u32> = HashMap::new();
    for numb in numbs {
        *map.entry(numb).or_insert(0) += 1;
    }
    let mut numbs: Vec<(u32, u32)> = map.into_iter().collect();
    numbs.sort_by_key(|n| n.1);
    (numbs[0].0 * numbs[1].0 * numbs[2].0) as u64
}

fn to_number(from: &[u8]) -> u32 {
    from.iter().fold(0, |acc, b| acc * 10 + (b - b'0') as u32)
}

fn main() {
    aoc::run(1, part1, part2);
}
