use std::{collections::HashSet, fs::read_to_string};

use anyhow::Result;

type Loc = (usize, usize);

struct Field {
    #[allow(dead_code)]
    size: usize, // assume all inputs are square
    payload: HashSet<Loc>,
}

impl From<&str> for Field {
    fn from(value: &str) -> Self {
        let lines: Vec<&str> = value.lines().collect();

        let payload: HashSet<Loc> = lines
            .iter()
            .enumerate()
            .flat_map(|(i, line)| line.bytes().enumerate().map(move |(j, c)| (i, j, c)))
            .filter_map(|(i, j, c)| (c == b'#').then_some((i, j)))
            .collect();

        Self {
            size: lines.len(),
            payload,
        }
    }
}

impl Field {
    fn try_from_file(path: &str) -> Result<Self> {
        let raw = read_to_string(path)?;
        Ok(Self::from(raw.as_str()))
    }

    fn has_square(&self, a: Loc, b: Loc) -> bool {
        if (a.0 >= b.0) || (a.1 > b.1) {
            return false; // skip duplicate counting
        }

        let dy = b.0 - a.0;
        let dx = b.1 - a.1;

        let Some(c1) = b.1.checked_sub(dy) else {
            return false;
        };
        let c = (b.0 + dx, c1);

        let Some(d1) = c.0.checked_sub(dy) else {
            return false;
        };
        let Some(d2) = c.1.checked_sub(dx) else {
            return false;
        };
        let d = (d1, d2);

        self.payload.contains(&c) && self.payload.contains(&d)
    }

    fn solve(&self) -> usize {
        self.payload
            .iter()
            .flat_map(|&a| self.payload.iter().map(move |&b| self.has_square(a, b)))
            .filter(|&x| x)
            .count()
    }
}

fn main() -> Result<()> {
    let field = Field::try_from_file("data/3_1_input.txt")?;
    println!("{}", field.solve());
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn case_1() -> Result<()> {
        let field = Field::try_from_file("data/3_2_test_1.txt")?;
        assert_eq!(field.solve(), 1);
        Ok(())
    }
    #[test]
    fn case_2() -> Result<()> {
        let field = Field::try_from_file("data/3_2_test_2.txt")?;
        assert_eq!(field.solve(), 1);
        Ok(())
    }
    #[test]
    fn case_3() -> Result<()> {
        let field = Field::try_from_file("data/3_2_test_3.txt")?;
        assert_eq!(field.solve(), 1);
        Ok(())
    }
    #[test]
    fn case_4() -> Result<()> {
        let field = Field::try_from_file("data/3_2_test_4.txt")?;
        assert_eq!(field.solve(), 1);
        Ok(())
    }
    #[test]
    fn case_5() -> Result<()> {
        let field = Field::try_from_file("data/3_2_test_5.txt")?;
        assert_eq!(field.solve(), 6);
        Ok(())
    }
    #[test]
    fn case_6() -> Result<()> {
        let field = Field::try_from_file("data/3_2_test_6.txt")?;
        assert_eq!(field.solve(), 6);
        Ok(())
    }
    #[test]
    fn case_7() -> Result<()> {
        let field = Field::try_from_file("data/3_2_test_7.txt")?;
        assert_eq!(field.solve(), 5);
        Ok(())
    }
    #[test]
    fn case_8() -> Result<()> {
        let field = Field::try_from_file("data/3_2_test_8.txt")?;
        assert_eq!(field.solve(), 196);
        Ok(())
    }
}
