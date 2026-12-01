use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::HashMap;

#[aoc_generator(day1)]
fn parse_input(input: &str) -> Vec<i32> {
    use aoc_parse::{parser, prelude::*};

    let parser = parser!(lines(i32));

    parser.parse(input).unwrap()
}

fn frequencies(ids: &[i32]) -> Vec<(i32, usize)> {
    ids.iter()
        .fold(HashMap::new(), |mut map: HashMap<i32, usize>, id| {
            *map.entry(*id).or_default() += 1;
            map
        })
        .into_iter()
        .collect::<Vec<_>>()
}

#[aoc(day1, part1)]
fn part1(ids: &[i32]) -> i32 {
    let mut frequencies = frequencies(ids);
    frequencies.sort_unstable_by_key(|a| std::cmp::Reverse(a.1));

    frequencies.iter().take(3).fold(1, |a, b| a * b.0)
}

#[aoc(day1, part2)]
fn part2(ids: &[i32]) -> i32 {
    let mut frequencies = frequencies(ids);
    frequencies.sort_unstable_by_key(|a| a.1);

    frequencies.iter().take(3).fold(1, |a, b| a * b.0)
}

#[cfg(test)]
mod tests {
    use crate::day01::{parse_input, part1, part2};

    static TEST_INPUT: &str = "57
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
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse_input(TEST_INPUT)), 186_276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse_input(TEST_INPUT)), 193_050);
    }
}
