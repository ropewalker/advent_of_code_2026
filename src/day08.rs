use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Debug)]
struct Password {
    seed: String,
    password_start: usize,
    password_length: usize,
}

#[aoc_generator(day8)]
fn parse_input(input: &str) -> Password {
    use aoc_parse::{parser, prelude::*};

    let parser = parser!(
        "Seed: " seed:string(lower+)
        "\nPassword start: " password_start:usize
        "\nPassword length: " password_length:usize
            => Password {
                seed,
                password_start,
                password_length
            }
    );

    parser.parse(input).unwrap()
}

#[aoc(day8, part1)]
fn part1(password: &Password) -> String {
    let mut extended_seed = password.seed.clone();
    let mut n = 0usize;

    loop {
        if extended_seed.len() >= password.password_start + password.password_length {
            return extended_seed[password.password_start - 1
                ..password.password_start + password.password_length - 1]
                .to_string();
        }

        n += 1;

        for i in (0..n).rev() {
            extended_seed.push(extended_seed.chars().nth(n + i - 1).unwrap());
        }
    }
}

#[aoc(day8, part2)]
fn part2(password: &Password) -> String {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use crate::day08::{parse_input, part1};

    static TEST_INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse_input(TEST_INPUT)), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part1(&parse_input(TEST_INPUT)), "edebcaac");
    }
}
