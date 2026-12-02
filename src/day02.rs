use Color::*;
use aoc_runner_derive::{aoc, aoc_generator};

const NUM_COLORS: usize = 6;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[aoc_generator(day2)]
fn parse_input(input: &str) -> Vec<Color> {
    use aoc_parse::{parser, prelude::*};

    let parser = parser!(line({
        "r" => Red,
        "o" => Orange,
        "y" => Yellow,
        "g" => Green,
        "b" => Blue,
        "v" => Violet,
    }+));

    parser.parse(input).unwrap()
}

#[aoc(day2, part1)]
fn part1(program: &[Color]) -> usize {
    (program[0] as usize + NUM_COLORS - 1) % NUM_COLORS
        + 1
        + program
            .windows(2)
            .map(|w| (w[1] as usize + NUM_COLORS - 1 - w[0] as usize) % NUM_COLORS + 1)
            .sum::<usize>()
}

#[aoc(day2, part2)]
fn part2(program: &[Color]) -> usize {
    let color_counts: [usize; NUM_COLORS] =
        program.iter().fold([0; NUM_COLORS], |mut color_counts, c| {
            color_counts[*c as usize] += 1;
            color_counts
        });

    let mut current_color_index = 0;
    let mut total_distance = 0;

    for color_index in (1..=NUM_COLORS).rev() {
        if color_counts[color_index % NUM_COLORS] > 0 {
            total_distance += (color_index + NUM_COLORS - 1 - current_color_index) % NUM_COLORS + 1;
            total_distance += (color_counts[color_index % NUM_COLORS] - 1) * NUM_COLORS;
            current_color_index = color_index
        }
    }

    total_distance
}

#[cfg(test)]
mod tests {
    use crate::day02::{parse_input, part1, part2};

    static TEST_INPUT_0: &str = "obbvb";
    static TEST_INPUT_1: &str = "roygbv";
    static TEST_INPUT_2: &str = "vbgyor";
    static TEST_INPUT_3: &str = "vvvvvv";
    static TEST_INPUT_4: &str = "rybryb";
    static TEST_INPUT_5: &str = "vrvbvg";
    static TEST_INPUT_6: &str = "groovyyoyo";
    static TEST_INPUT_7: &str = "roygbvroygbvroygbv";

    #[test]
    fn part1_example0() {
        assert_eq!(part1(&parse_input(TEST_INPUT_0)), 16);
    }

    #[test]
    fn part1_example1() {
        assert_eq!(part1(&parse_input(TEST_INPUT_1)), 11);
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(&parse_input(TEST_INPUT_2)), 30);
    }

    #[test]
    fn part1_example3() {
        assert_eq!(part1(&parse_input(TEST_INPUT_3)), 35);
    }

    #[test]
    fn part2_example4() {
        assert_eq!(part2(&parse_input(TEST_INPUT_4)), 32);
    }

    #[test]
    fn part2_example5() {
        assert_eq!(part2(&parse_input(TEST_INPUT_5)), 33);
    }

    #[test]
    fn part2_example6() {
        assert_eq!(part2(&parse_input(TEST_INPUT_6)), 55);
    }

    #[test]
    fn part2_example7() {
        assert_eq!(part2(&parse_input(TEST_INPUT_7)), 103);
    }
}
