use std::cmp::{max, min};

#[derive(Clone, Copy)]
struct Vec2 {
    x: isize,
    y: isize,
}

impl Vec2 {
    fn parse(s: &str) -> Self {
        let (x, y) = s.split_once(",").unwrap();
        Self {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        }
    }
}

impl std::fmt::Debug for Vec2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

pub fn part1(input: &str) -> u64 {
    let points: Vec<Vec2> = input.lines().map(Vec2::parse).collect();

    let mut largest_area = 0;
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            let p1 = points[i];
            let p2 = points[j];
            let area = ((p2.x - p1.x).abs() + 1) * ((p2.y - p1.y).abs() + 1);
            //println!("{p1:?} {p2:?} -> {area}");
            if area > largest_area {
                largest_area = area;
            }
        }
    }

    largest_area as u64
}

pub fn part2(input: &str) -> u64 {
    let points: Vec<Vec2> = input.lines().map(Vec2::parse).collect();
    let mut largest_area = 0;

    for i in 0..points.len() {
        for j in i + 1..points.len() {
            let mut lines_cross = false;
            let a1 = points[i];
            let a2 = points[j];

            for edge in points.windows(2) {
                let b1 = edge[0];
                let b2 = edge[1];

                if b1.y == b2.y {
                    lines_cross = b1.y > min(a1.y, a2.y) && b1.y < max(a1.y, a2.y);
                } else {
                    lines_cross = b1.x > min(a1.x, a2.x) && b1.x < max(a1.x, a2.x);
                }
                if lines_cross {
                    break;
                }
            }

            if !lines_cross {
                let area = ((a1.x - a2.x).abs() + 1) * ((a1.y - a2.y).abs() + 1);
                if area > largest_area {
                    println!("{a1:?} {a2:?}");
                    largest_area = area;
                }
            }
        }
    }

    largest_area as u64
}

fn main() {
    let input = std::fs::read_to_string("input/day9.txt").unwrap();

    let (do_part1, do_part2) = match std::env::args().nth(1).as_deref() {
        Some("1") => (true, false),
        Some("2") => (false, true),
        Some("12") | Some("21") | None => (true, true),
        Some(_) => panic!("Invalid part arg. Expected 1, 2 or empty for both"),
    };

    if do_part1 {
        let now = std::time::Instant::now();
        let res = part1(&input);
        let time = now.elapsed();
        println!("{res}\npart 1 in {time:.2?}");
    }

    if do_part2 {
        let now = std::time::Instant::now();
        let res = part2(&input);
        let time = now.elapsed();
        println!("{res}\npart 2 in {time:.2?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), 50);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), 24);
    }

    const INPUT: &str = r#"7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3"#;
}
