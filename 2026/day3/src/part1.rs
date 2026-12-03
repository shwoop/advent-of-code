use std::collections::HashMap;
use std::io::BufRead;
use std::vec::Vec;

fn line_to_tree_indices(line: String) -> Vec<i32> {
    line.char_indices()
        .filter(|(_, c)| *c == '#')
        .map(|(i, _)| i as i32)
        .collect()
}

fn permutations_of_indices(indices: Vec<i32>) -> Vec<(i32, i32)> {
    let mut permutations = Vec::new();
    for (n, ind) in indices.clone().into_iter().enumerate() {
        for next_ind in indices[n + 1..].iter() {
            permutations.push((ind, *next_ind));
        }
    }
    permutations
}

type X = i32;
type PairOfX = (X, X);
type Y = i32;

pub fn part1<R: BufRead>(reader: R) -> Result<i32, Box<dyn std::error::Error>> {
    struct Acc {
        pub scoring_positions: HashMap<Y, Vec<PairOfX>>,
        pub score: i32,
    }

    let a = reader.lines().enumerate().fold(
        Acc {
            scoring_positions: HashMap::new(),
            score: 0,
        },
        |mut acc, (y, line)| {
            let indices = line_to_tree_indices(line.unwrap());
            let permutations = permutations_of_indices(indices);
            let score = acc
                .scoring_positions
                .entry(y as i32)
                .or_default()
                .iter_mut()
                .filter(|pair| permutations.contains(pair))
                .count() as i32;
            acc.score += score;
            // acc.scoring_positions.insert(y as i32 , permutations.clone());

            for (x1, x2) in permutations.into_iter() {
                let len = x2 - x1;
                acc.scoring_positions
                    .entry(y as i32 + len)
                    .or_default()
                    .push((x1, x2));
            }

            acc
        },
    );

    Ok(a.score)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::io::Cursor;

    #[rstest]
    #[case(
        r"#...#
.....
.....
.....
#...#",
        1
    )]
    #[case(
        r".#..#
.....
.....
.#..#
.....",
        1
    )]
    #[case(
        r".....
.....
.##..
.##..
.....",
        1
    )]
    #[case(
        r"#.###
.##.#
##.##
.#.#.
.##.#",
        1
    )]
    #[case(
        r"#..#
.##.
.##.
#..#",
        2
    )]
    #[case(
        r"#...#
.....
..#.#
.....
#.#.#",
        2
    )]
    #[case(
        r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        2
    )]
    #[case(
        r".##..
.##.#
.....
#.##.
..##.",
        2
    )]
    #[case(
        r"#.#.#
.....
#.#.#
.....
#.#.#",
        5
    )]
    #[case(
        r"#####
#####
#####
#####
#####",
        30
    )]
    fn part1_test(#[case] input: &str, #[case] expected: i32) {
        let cur = Cursor::new(input.as_bytes());
        let result = part1(cur).unwrap();

        assert_eq!(result, expected);
    }
}
