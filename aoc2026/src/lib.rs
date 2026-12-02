type SolverFn = fn(input: &[u8]) -> u64;

pub fn run(day_nr: usize, part1: SolverFn, part2: SolverFn) {
    let mut test_mode = false;
    let mut parts = None;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-t" | "--test" => test_mode = true,
            "1" | "2" | "12" | "21" if parts.is_none() => parts = Some(arg),
            _ => panic!("Invalid arg. Expected 1, 2, 12, 21, -t or --test"),
        }
    }
    let (do_part1, do_part2) = match parts.as_deref() {
        Some("1") => (true, false),
        Some("2") => (false, true),
        _ => (true, true),
    };

    if test_mode {
        if do_part1 {
            test(day_nr, part1);
        }
        if do_part2 {
            test(day_nr, part2);
        }
        return;
    }

    let input = std::fs::read(format!("input/day{day_nr}.input")).unwrap();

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

fn test(day_nr: usize, solver_fn: SolverFn) {
    let example_file = std::fs::read(format!("input/day{day_nr}.example")).unwrap();
    let (expected, input) = example_file
        .windows(2)
        .position(|w| w == b"\n\n")
        .map(|i| (&example_file[..i], &example_file[i + 2..]))
        .unwrap();
    let expected: u64 = std::str::from_utf8(expected).unwrap().parse().unwrap();
    let result = solver_fn(input);
    println!("Expected: {expected}");
    println!("Got: {result}");
}
