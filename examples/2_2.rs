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

fn solve(program: &str) -> usize {
    let min_color = program
        .bytes()
        .map(enc)
        .filter(|&v| v > 0)
        .min()
        .unwrap_or(STATES);

    STATES * program.len() - (STATES - min_color)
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
        let program = "rybryb";
        assert_eq!(solve(&program), 32);
    }
    #[test]
    fn case_r() {
        let program = "rrr";
        assert_eq!(solve(&program), 18);
    }
    #[test]
    fn case_1() {
        let program = "vrvbvg";
        assert_eq!(solve(&program), 33);
    }
    #[test]
    fn case_2() {
        let program = "groovyyoyo";
        assert_eq!(solve(&program), 55);
    }
    #[test]
    fn case_3() {
        let program = "roygbvroygbvroygbv";
        assert_eq!(solve(&program), 103);
    }
}
