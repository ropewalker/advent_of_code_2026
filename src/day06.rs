use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::{HashMap, HashSet, VecDeque};

#[aoc_generator(day6)]
fn parse_input(input: &str) -> HashMap<usize, HashSet<usize>> {
    use aoc_parse::{parser, prelude::*};

    let parser = parser!(hash_map(lines(usize "-" hash_set(repeat_sep(usize, ",")))));

    parser.parse(input).unwrap()
}

fn grid(instruction_manual: &HashMap<usize, HashSet<usize>>) -> HashMap<usize, HashSet<usize>> {
    instruction_manual
        .iter()
        .flat_map(|(id, connected_ids)| {
            connected_ids
                .iter()
                .map(move |connected_id| (*id, *connected_id))
        })
        .fold(HashMap::new(), |mut acc, (id, connected_id)| {
            acc.entry(id).or_default().insert(connected_id);
            acc.entry(connected_id).or_default().insert(id);
            acc
        })
}

#[aoc(day6, part1)]
fn part1(instruction_manual: &HashMap<usize, HashSet<usize>>) -> usize {
    let grid = grid(instruction_manual);

    let mut visited: HashSet<_> = grid
        .keys()
        .filter(|id| grid.get(*id).unwrap().len() == 2)
        .collect();

    let mut queue = VecDeque::from_iter(visited.iter().cloned());

    while let Some(id) = queue.pop_front() {
        for connected_id in grid.get(id).unwrap().iter() {
            if !visited.contains(connected_id) {
                visited.insert(connected_id);

                if visited.len() == grid.len() {
                    return *connected_id;
                }

                queue.push_back(connected_id);
            }
        }
    }

    unreachable!()
}

fn find_coordinates(
    instruction_manual: &HashMap<usize, HashSet<usize>>,
    known_coordinates: [(i32, i32); 3],
    id: usize,
) -> (i32, i32) {
    unimplemented!()
}

#[aoc(day6, part2)]
fn part2(instruction_manual: &HashMap<usize, HashSet<usize>>) -> String {
    let (x, y) = find_coordinates(instruction_manual, [(47, 30), (29, 59), (56, 35)], 2026);

    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use crate::day06::{find_coordinates, parse_input, part1};

    static TEST_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse_input(TEST_INPUT)), 6);
    }

    #[test]
    fn part2_example() {
        let (x, y) = find_coordinates(&parse_input(TEST_INPUT), [(11, 20), (10, 22), (12, 20)], 7);

        assert_eq!(format!("{x},{y}"), "12,22");
    }
}
