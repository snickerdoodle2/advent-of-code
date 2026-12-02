use std::iter;

use crate::calculate_steps;
use anyhow::Result;
use itertools::Itertools;

pub fn solution(input: &str) -> Result<impl std::fmt::Display> {
    let counts = {
        let mut res = [0; 6];
        let counts = input.trim().chars().counts();

        for (k, v) in counts {
            let idx = match k {
                'r' => 0,
                'v' => 1,
                'b' => 2,
                'g' => 3,
                'y' => 4,
                'o' => 5,
                _ => unreachable!("unexpected input {k}"),
            };

            res[idx] = v;
        }

        res
    };

    let mut res = String::with_capacity(input.len());

    for (idx, count) in counts.into_iter().enumerate() {
        let instruction = match idx {
            0 => 'r',
            1 => 'v',
            2 => 'b',
            3 => 'g',
            4 => 'y',
            5 => 'o',
            _ => unreachable!(),
        };

        res.extend(iter::repeat_n(instruction, count));
    }

    Ok(calculate_steps(&res))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rybryb", "32")]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn test_solution(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(solution(input).unwrap().to_string(), expected)
    }
}
