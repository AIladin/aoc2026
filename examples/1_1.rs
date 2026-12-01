use std::{
    collections::{BinaryHeap, HashMap},
    fs::File,
    io::{BufRead, BufReader},
};

use anyhow::Result;

const DATA_PATH: &str = "data/1_1_input.txt";

fn read(path: &str) -> Result<impl Iterator<Item = Result<i32>>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    Ok(reader.lines().map(|v| Ok(v?.parse::<i32>()?)))
}

fn solve(values: impl Iterator<Item = Result<i32>>) -> Result<i32> {
    let mut map: HashMap<i32, i32> = HashMap::new();

    for v in values {
        map.entry(v?).and_modify(|c| *c += 1).or_insert(0);
    }

    let mut res: BinaryHeap<(i32, i32)> = BinaryHeap::with_capacity(4);

    for (v, c) in map {
        res.push((-c, v));
        if res.len() > 3 {
            res.pop();
        }
    }

    Ok(res.iter().fold(1, |acc, (_, v)| acc * v))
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
