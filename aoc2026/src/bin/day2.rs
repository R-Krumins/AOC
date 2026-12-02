fn part1(input: &[u8]) -> u64 {
    let input = input.strip_suffix(b"\n").unwrap_or(input);
    let mut current_color: i64 = 0;
    let mut distance: i64 = 0;

    for ch in input {
        let next_color = roygbv_indx(*ch);
        let travaled = next_color - current_color;
        if travaled > 0 {
            distance += travaled;
        } else {
            distance += 6 + travaled
        }
        current_color = next_color;
    }

    distance as u64
}

fn part2(input: &[u8]) -> u64 {
    let input = input.strip_suffix(b"\n").unwrap_or(input);
    let old_len = input.len();
    let mut input: Vec<i64> = input
        .iter()
        .filter(|ch| **ch != b'r')
        .map(|ch| roygbv_indx(*ch))
        .collect();
    let r_count = old_len - input.len();
    input.sort_unstable_by(|a, b| b.cmp(a));

    let mut current_color: i64 = 0;
    let mut distance: i64 = r_count as i64 * 6;

    for next_color in input {
        let travaled = next_color - current_color;
        if travaled > 0 {
            distance += travaled;
        } else {
            distance += 6 + travaled
        }
        current_color = next_color;
    }

    distance as u64
}

fn roygbv_indx(ch: u8) -> i64 {
    match ch {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("invalid roygbv character ({ch})!"),
    }
}

fn main() {
    aoc::run(2, part1, part2);
}
