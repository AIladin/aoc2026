use std::{collections::HashSet, fs::read_to_string};

use anyhow::Result;

type Loc = (usize, usize);

struct Field {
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

    fn n_squares(&self, cell: Loc) -> usize {
        let boundary = (self.size - cell.0).min(self.size - cell.1);

        (1..boundary)
            .filter(|d| {
                self.payload.contains(&(cell.0, cell.1 + d))
                    && self.payload.contains(&(cell.0 + d, cell.1))
                    && self.payload.contains(&(cell.0 + d, cell.1 + d))
            })
            .count()
    }

    fn solve(&self) -> usize {
        self.payload.iter().map(|&cell| self.n_squares(cell)).sum()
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
        let field = Field::try_from_file("data/3_1_test_1.txt")?;
        assert_eq!(field.solve(), 1);
        Ok(())
    }
    #[test]
    fn case_2() -> Result<()> {
        let field = Field::try_from_file("data/3_1_test_2.txt")?;
        assert_eq!(field.solve(), 1);
        Ok(())
    }
    #[test]
    fn case_3() -> Result<()> {
        let field = Field::try_from_file("data/3_1_test_3.txt")?;
        assert_eq!(field.solve(), 1);
        Ok(())
    }
    #[test]
    fn case_4() -> Result<()> {
        let field = Field::try_from_file("data/3_1_test_4.txt")?;
        assert_eq!(field.solve(), 1);
        Ok(())
    }
    #[test]
    fn case_5() -> Result<()> {
        let field = Field::try_from_file("data/3_1_test_5.txt")?;
        assert_eq!(field.solve(), 2);
        Ok(())
    }
    #[test]
    fn case_6() -> Result<()> {
        let field = Field::try_from_file("data/3_1_test_6.txt")?;
        assert_eq!(field.solve(), 2);
        Ok(())
    }
    #[test]
    fn case_7() -> Result<()> {
        let field = Field::try_from_file("data/3_1_test_7.txt")?;
        assert_eq!(field.solve(), 2);
        Ok(())
    }
    #[test]
    fn case_8() -> Result<()> {
        let field = Field::try_from_file("data/3_1_test_8.txt")?;
        assert_eq!(field.solve(), 2);
        Ok(())
    }
    #[test]
    fn case_9() -> Result<()> {
        let field = Field::try_from_file("data/3_1_test_9.txt")?;
        assert_eq!(field.solve(), 5);
        Ok(())
    }
    #[test]
    fn case_10() -> Result<()> {
        let field = Field::try_from_file("data/3_1_test_10.txt")?;
        assert_eq!(field.solve(), 30);
        Ok(())
    }
}
