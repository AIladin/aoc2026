use anyhow::Result;
use std::fs::read_to_string;

const DATA_PATH: &str = "data/2_1_input.txt";

const STATES: usize = 6;

fn enc(c: u8) -> usize {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn dist(i: usize, j: usize) -> usize {
    if j <= i { STATES - i + j } else { j - i }
}

fn solve(program: &str) -> usize {
    let mut current = 0;
    let mut res = 0;

    for c in program.bytes() {
        let c = enc(c);
        res += dist(current, c);
        current = c;
    }

    res
}

fn main() -> Result<()> {
    let program = read_to_string(DATA_PATH)?;
    let res = solve(program.trim());

    println!("{res}");

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case_0() {
        let program = "obbvb";
        assert_eq!(solve(&program), 16);
    }
    #[test]
    fn case_1() {
        let program = "roygbv";
        assert_eq!(solve(&program), 11);
    }
    #[test]
    fn case_2() {
        let program = "vbgyor";
        assert_eq!(solve(&program), 30);
    }
    #[test]
    fn case_3() {
        let program = "vvvvvv";
        assert_eq!(solve(&program), 35);
    }
}
