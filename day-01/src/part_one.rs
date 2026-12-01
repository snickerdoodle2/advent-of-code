use std::{cmp::Reverse, collections::HashMap};

use anyhow::Result;
use itertools::Itertools;

pub fn solution(input: &str) -> Result<impl std::fmt::Display> {
    let res: u32 = input
        .lines()
        .filter_map(|line| line.parse::<u32>().ok())
        .counts()
        .into_iter()
        .sorted_by_key(|(_, v)| Reverse(*v))
        .map(|(k, _)| k)
        .take(3)
        .product();

    Ok(res)
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    #[test]
    fn test_solution() {
        let input = indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
        "};

        assert_eq!("186276", solution(input).unwrap().to_string());
    }
}
