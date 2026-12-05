use Button::*;
use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

#[aoc_generator(day5)]
fn parse_input(input: &str) -> Vec<Button> {
    use aoc_parse::{parser, prelude::*};

    let parser = parser!(repeat_sep({
        "[" a:usize "]" => Append(a),
        "[*" a:usize "]" => Multiply(a),
        "[/" a:usize "]" => Divide(a),
        "[" a:usize "->" b:usize "]" => Replace(a, b),
        "[oct]" => Octal,
        "[bksp]" => Backspace,
    }, " "));

    parser.parse(input).unwrap()
}

fn press_button(displayed_value: &usize, button: &Button) -> usize {
    match button {
        Append(a) => {
            if *displayed_value == 0 {
                *a
            } else {
                *displayed_value * 10 + a
            }
        }
        Multiply(a) => *displayed_value * a,
        Divide(a) => *displayed_value / a,
        Replace(a, b) => displayed_value
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse::<usize>()
            .unwrap(),
        Octal => format!("{displayed_value:o}").parse::<usize>().unwrap(),
        Backspace => *displayed_value / 10,
    }
}

#[aoc(day5, part1)]
fn part1(buttons: &[Button]) -> usize {
    let mut obtained = HashSet::from([0usize]);

    let mut deque = VecDeque::from(vec![(0usize, 0usize)]);

    while let Some((displayed, presses)) = deque.pop_front() {
        for button in buttons {
            let new_displayed = press_button(&displayed, button);
            let new_presses = presses + 1;

            if !obtained.contains(&new_displayed) {
                obtained.insert(new_displayed);

                if new_presses < 3 {
                    deque.push_back((new_displayed, new_presses));
                }
            }
        }
    }

    obtained.iter().sum()
}

#[aoc(day5, part2)]
fn part2(buttons: &[Button]) -> usize {
    let mut obtained = HashSet::from([0usize]);

    let mut deque = VecDeque::from(vec![0usize]);

    while let Some(displayed) = deque.pop_front() {
        for button in buttons {
            let new_displayed = press_button(&displayed, button);

            if new_displayed < 10_000 && !obtained.contains(&new_displayed) {
                deque.push_back(new_displayed);
                obtained.insert(new_displayed);
            }
        }
    }

    obtained.iter().sum()
}

#[cfg(test)]
mod tests {
    use crate::day05::{parse_input, part1, part2};

    static TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse_input(TEST_INPUT)), 4_268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse_input(TEST_INPUT)), 35_332_647);
    }
}
