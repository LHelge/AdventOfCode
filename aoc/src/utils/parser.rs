use crate::{error::*, utils::Vec2d};
use std::str::FromStr;

pub trait Parser {
    fn parse_delimited<T>(&self, delimiter: char) -> Result<Vec<T>>
    where
        T: FromStr,
        T::Err: Into<AoCError>;
    fn parse_whitespace_delimited<T>(&self) -> Result<Vec<T>>
    where
        T: FromStr,
        T::Err: Into<AoCError>;
    fn parse_lines<T>(&self) -> Result<Vec<T>>
    where
        T: FromStr,
        T::Err: Into<AoCError>;

    fn parse_chars<T>(&self) -> Result<Vec<T>>
    where
        T: TryFrom<char>,
        T::Error: Into<AoCError>;

    fn parse_char_grid(&self) -> Result<Vec2d<char>>;
    fn parse_bool_grid(&self, true_char: char, false_char: char) -> Result<Vec2d<bool>>;
}

impl Parser for str {
    fn parse_delimited<T>(&self, delimiter: char) -> Result<Vec<T>>
    where
        T: FromStr,
        T::Err: Into<AoCError>,
    {
        self.split(delimiter)
            .map(|s| s.parse().map_err(Into::into))
            .collect()
    }

    fn parse_whitespace_delimited<T>(&self) -> Result<Vec<T>>
    where
        T: FromStr,
        T::Err: Into<AoCError>,
    {
        self.split_whitespace()
            .map(|s| s.parse().map_err(Into::into))
            .collect()
    }

    fn parse_lines<T>(&self) -> Result<Vec<T>>
    where
        T: FromStr,
        T::Err: Into<AoCError>,
    {
        self.lines()
            .map(|s| s.parse().map_err(Into::into))
            .collect()
    }

    fn parse_chars<T>(&self) -> Result<Vec<T>>
    where
        T: TryFrom<char>,
        T::Error: Into<AoCError>,
    {
        self.chars()
            .map(|c| c.try_into().map_err(Into::into))
            .collect()
    }

    fn parse_char_grid(&self) -> Result<Vec2d<char>> {
        let data = self.lines().map(|line| line.chars().collect()).collect();

        Ok(Vec2d::new(data)?)
    }

    fn parse_bool_grid(&self, true_char: char, false_char: char) -> Result<Vec2d<bool>> {
        let data = self
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        c if c == true_char => Ok(true),
                        c if c == false_char => Ok(false),
                        c => Err(AoCError::UnexpectedCharacter(c)),
                    })
                    .collect::<Result<Vec<_>>>()
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(Vec2d::new(data)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delimited() {
        let s = "1,2,3,4";
        let v1: Vec<u8> = s.parse_delimited(',').unwrap();
        let v2 = vec![1u8, 2u8, 3u8, 4u8];
        assert_eq!(v1, v2);
    }

    #[test]
    fn lines() {
        let s = r#"1
2
3
4"#;
        let v1: Vec<u8> = s.parse_lines().unwrap();
        let v2 = vec![1u8, 2u8, 3u8, 4u8];
        assert_eq!(v1, v2);
    }
}
