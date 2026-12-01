use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fs::File,
    io::{BufRead, BufReader},
};

use anyhow::Result;

const DATA_PATH: &str = "data/1_1_input.txt";

fn read(path: &str) -> Result<impl Iterator<Item = Result<u32>>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    Ok(reader.lines().map(|v| Ok(v?.parse()?)))
}

fn solve(values: impl Iterator<Item = Result<u32>>) -> Result<u64> {
    let mut map: HashMap<_, usize> = HashMap::new();

    for v in values {
        *map.entry(v?).or_default() += 1;
    }

    let mut res: BinaryHeap<_> = BinaryHeap::with_capacity(4);

    for (v, c) in map {
        res.push((Reverse(c), v));
        if res.len() > 3 {
            res.pop();
        }
    }

    Ok(res.iter().map(|&(_, v)| u64::from(v)).product())
}

fn main() -> Result<()> {
    let case_data = read(DATA_PATH)?;
    let res = solve(case_data)?;

    println!("{res}");
    Ok(())
}

#[cfg(test)]
mod test {

    use super::*;

    const TEST_PATH: &str = "data/1_1_test.txt";

    #[test]
    fn test() -> Result<()> {
        let test_data = read(TEST_PATH)?;

        let res = solve(test_data)?;

        assert_eq!(res, 186276);
        Ok(())
    }
}
