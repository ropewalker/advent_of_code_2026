use BarcodePart::*;
use Color::*;
use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum BarcodePart {
    SomeColor(Color),
    QuestionMark,
}

type Barcode = Vec<BarcodePart>;

#[aoc_generator(day4)]
fn parse_input(input: &str) -> Vec<Barcode> {
    use aoc_parse::{parser, prelude::*};

    let parser = parser!(lines(line({
        "r" => SomeColor(Red),
        "o" => SomeColor(Orange),
        "y" => SomeColor(Yellow),
        "g" => SomeColor(Green),
        "b" => SomeColor(Blue),
        "v" => SomeColor(Violet),
        "?" => QuestionMark,
    }+)));

    parser.parse(input).unwrap()
}

fn shortest_sequence_len(barcode: &Barcode) -> usize {
    let mut damaged_barcode = Vec::with_capacity(barcode.len());
    let mut good_barcode = damaged_barcode.clone();

    'sequence_len: while damaged_barcode.len() < barcode.len() {
        damaged_barcode.push(barcode[good_barcode.len()]);
        good_barcode = damaged_barcode.clone();

        for index in damaged_barcode.len()..barcode.len() {
            if good_barcode[index % damaged_barcode.len()] == QuestionMark {
                good_barcode[index % damaged_barcode.len()] = barcode[index];
            } else if barcode[index] != QuestionMark
                && good_barcode[index % damaged_barcode.len()] != barcode[index]
            {
                continue 'sequence_len;
            }
        }

        return good_barcode.len();
    }

    good_barcode.len()
}

#[aoc(day4, part1)]
fn part1(barcodes: &[Barcode]) -> usize {
    barcodes.iter().map(shortest_sequence_len).sum()
}

#[aoc(day4, part2)]
fn part2(barcodes: &[Barcode]) -> usize {
    let mut barcodes = barcodes.to_vec();

    let large_barcode = barcodes
        .iter_mut()
        .reduce(|large_barcode, barcode| {
            (*large_barcode).append(barcode);
            large_barcode
        })
        .unwrap();

    shortest_sequence_len(large_barcode)
}

#[cfg(test)]
mod tests {
    use crate::day04::{parse_input, part1, part2};

    static TEST_INPUT_0: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    static TEST_INPUT_1: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse_input(TEST_INPUT_0)), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse_input(TEST_INPUT_1)), 16);
    }
}
