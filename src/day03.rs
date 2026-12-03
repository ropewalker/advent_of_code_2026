use Position::*;
use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Position {
    Tree,
    Ground,
}

#[aoc_generator(day3)]
fn parse_input(input: &str) -> Vec<Vec<Position>> {
    use aoc_parse::{parser, prelude::*};

    let parser = parser!(lines(line({
        "#" => Tree, 
        "." => Ground
    }+)));

    parser.parse(input).unwrap()
}

#[aoc(day3, part1)]
fn part1(map: &[Vec<Position>]) -> usize {
    let mut tree_count = 0;

    for (y0, row) in map.iter().enumerate() {
        for (x0, upper_left_corner) in row.iter().enumerate() {
            if *upper_left_corner == Tree {
                for side in 1..usize::min(row.len() - x0, row.len() - y0) {
                    if map[y0 + side][x0 + side] == Tree
                        && map[y0][x0 + side] == Tree
                        && map[y0 + side][x0] == Tree
                    {
                        tree_count += 1;
                    }
                }
            }
        }
    }

    tree_count
}

#[aoc(day3, part2)]
fn part2(map: &[Vec<Position>]) -> usize {
    let mut tree_count = 0;

    for (y0, row) in map.iter().enumerate() {
        for (x0, upper_left_corner) in row.iter().enumerate() {
            if *upper_left_corner == Tree {
                for y1 in y0 + 1..map.len() {
                    for x1 in x0..map.len() {
                        if map[y1][x1] == Tree
                            && x0 + x1 + y1 >= y0
                            && y0 + y1 + x0 >= x1
                            && x0 + x1 + y0 >= y1
                            && y0 + y1 + x1 >= x0
                            && x0 + x1 + y1 - y0 < 2 * map.len()
                            && y0 + y1 + x0 - x1 < 2 * map.len()
                            && x0 + x1 + y0 - y1 < 2 * map.len()
                            && y0 + y1 + x1 - x0 < 2 * map.len()
                            && (y0 + y1 + x0 - x1) % 2 == 0
                            && (x0 + x1 + y1 - y0) % 2 == 0
                            && (y0 + y1 + x1 - x0) % 2 == 0
                            && (x0 + x1 + y0 - y1) % 2 == 0
                            && map[(y0 + y1 + x0 - x1) / 2][(x0 + x1 + y1 - y0) / 2] == Tree
                            && map[(y0 + y1 + x1 - x0) / 2][(x0 + x1 + y0 - y1) / 2] == Tree
                        {
                            tree_count += 1;
                        }
                    }
                }
            }
        }
    }

    tree_count
}

#[cfg(test)]
mod tests {
    use crate::day03::{parse_input, part1, part2};

    static TEST_INPUT_0: &str = "#...#
.....
.....
.....
#...#";
    static TEST_INPUT_1: &str = ".#..#
.....
.....
.#..#
.....";
    static TEST_INPUT_2: &str = ".....
.....
.##..
.##..
.....";
    static TEST_INPUT_3: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
    static TEST_INPUT_4: &str = "#..#
.##.
.##.
#..#";
    static TEST_INPUT_5: &str = "#...#
.....
..#.#
.....
#.#.#";
    static TEST_INPUT_6: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    static TEST_INPUT_7: &str = ".##..
.##.#
.....
#.##.
..##.";
    static TEST_INPUT_8: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
    static TEST_INPUT_9: &str = "#####
#####
#####
#####
#####";
    static TEST_INPUT_10: &str = ".#...
....#
.....
#....
...#.";
    static TEST_INPUT_11: &str = "..#..
.....
#...#
.....
..#..";
    static TEST_INPUT_12: &str = "....#..
.......
#......
.......
......#
.......
..#....";
    static TEST_INPUT_13: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    static TEST_INPUT_14: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
    static TEST_INPUT_15: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn part1_example0() {
        assert_eq!(part1(&parse_input(TEST_INPUT_0)), 1);
    }

    #[test]
    fn part1_example1() {
        assert_eq!(part1(&parse_input(TEST_INPUT_1)), 1);
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(&parse_input(TEST_INPUT_2)), 1);
    }

    #[test]
    fn part1_example3() {
        assert_eq!(part1(&parse_input(TEST_INPUT_3)), 1);
    }

    #[test]
    fn part1_example4() {
        assert_eq!(part1(&parse_input(TEST_INPUT_4)), 2);
    }

    #[test]
    fn part1_example5() {
        assert_eq!(part1(&parse_input(TEST_INPUT_5)), 2);
    }

    #[test]
    fn part1_example6() {
        assert_eq!(part1(&parse_input(TEST_INPUT_6)), 2);
    }

    #[test]
    fn part1_example7() {
        assert_eq!(part1(&parse_input(TEST_INPUT_7)), 2);
    }

    #[test]
    fn part1_example8() {
        assert_eq!(part1(&parse_input(TEST_INPUT_8)), 5);
    }

    #[test]
    fn part1_example9() {
        assert_eq!(part1(&parse_input(TEST_INPUT_9)), 30);
    }

    #[test]
    fn part2_example10() {
        assert_eq!(part2(&parse_input(TEST_INPUT_0)), 1);
    }

    #[test]
    fn part2_example11() {
        assert_eq!(part2(&parse_input(TEST_INPUT_10)), 1);
    }

    #[test]
    fn part2_example12() {
        assert_eq!(part2(&parse_input(TEST_INPUT_11)), 1);
    }

    #[test]
    fn part2_example13() {
        assert_eq!(part2(&parse_input(TEST_INPUT_12)), 1);
    }

    #[test]
    fn part2_example14() {
        assert_eq!(part2(&parse_input(TEST_INPUT_13)), 6);
    }

    #[test]
    fn part2_example15() {
        assert_eq!(part2(&parse_input(TEST_INPUT_14)), 6);
    }

    #[test]
    fn part2_example16() {
        assert_eq!(part2(&parse_input(TEST_INPUT_3)), 5);
    }

    #[test]
    fn part2_example17() {
        assert_eq!(part2(&parse_input(TEST_INPUT_15)), 196);
    }
}
