use anyhow::Result;

use crate::calculate_steps;

pub fn solution(input: &str) -> Result<impl std::fmt::Display> {
    Ok(calculate_steps(input))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", "16")]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn test_solution(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(solution(input).unwrap().to_string(), expected)
    }
}
