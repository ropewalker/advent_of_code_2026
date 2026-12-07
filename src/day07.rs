use Instruction::*;
use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::HashMap;

const SHOVEL: &str = "SHOVEL";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction {
    At(String, i32, i32),
    From(String, i32, i32, String),
    Between(String, String, String),
}

#[aoc_generator(day7)]
fn parse_input(input: &str) -> Vec<Instruction> {
    use aoc_parse::{parser, prelude::*};

    let parser = parser!(lines({
        location_x:string(upper+) " is at " x:i32 "," y:i32 => At(location_x, x, y),
        location_y:string(upper+) " is " x:i32 "," y:i32 " from " location_x:string(upper+)
            => From(location_y, x, y, location_x),
        location_z:string(upper+)
            " is between " location_x:string(upper+)
            " and " location_y:string(upper+)
                => Between(location_z, location_x, location_y)
    }));

    parser.parse(input).unwrap()
}

fn find_coordinates(location: &String, instructions: &HashMap<String, Instruction>) -> (i32, i32) {
    match instructions.get(location).unwrap() {
        At(_, x, y) => (*x, *y),
        From(_, x, y, location_x) => {
            let (x_x, y_x) = find_coordinates(location_x, instructions);
            (x_x + x, y_x + y)
        }
        Between(_, location_x, location_y) => {
            let (x_x, y_x) = find_coordinates(location_x, instructions);
            let (x_y, y_y) = find_coordinates(location_y, instructions);

            ((x_x + x_y) / 2, (y_x + y_y) / 2)
        }
    }
}

#[aoc(day7, part1)]
fn part1(instructions: &[Instruction]) -> String {
    let instructions = instructions
        .iter()
        .map(|instruction| match instruction {
            At(location_x, x, y) => (location_x.to_string(), At(location_x.to_string(), *x, *y)),
            From(location_y, x, y, location_x) => (
                location_y.to_string(),
                From(location_y.to_string(), *x, *y, location_x.to_string()),
            ),
            Between(location_z, location_x, location_y) => (
                location_z.to_string(),
                Between(
                    location_z.to_string(),
                    location_x.to_string(),
                    location_y.to_string(),
                ),
            ),
        })
        .collect::<HashMap<_, _>>();

    let (x, y) = find_coordinates(&SHOVEL.to_string(), &instructions);
    format!("{x},{y}")
}

#[aoc(day7, part2)]
fn part2(instructions: &[Instruction]) -> String {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use crate::day07::{parse_input, part1};

    static TEST_INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse_input(TEST_INPUT)), "10185,13797");
    }
}
