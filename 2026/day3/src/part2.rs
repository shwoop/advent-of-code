use std::collections::HashMap;
use std::io::BufRead;
use std::vec::Vec;

fn line_to_tree_indices(line: String) -> Vec<i32> {
    line.char_indices()
        .filter(|(_, c)| *c == '#')
        .map(|(i, _)| i as i32)
        .collect()
}

pub fn part2<R: BufRead>(reader: R) -> Result<i32, Box<dyn std::error::Error>> {
    let points: Vec<(i32, i32)> = reader
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line_to_tree_indices(line.unwrap())
                .into_iter()
                .map(move |x| (x, y as i32))
        })
        .collect();

    let mut lines = Vec::new();
    for (n, p1) in points.clone().into_iter().enumerate() {
        for p2 in points[n + 1..].iter() {
            lines.push((p1, *p2));
        }
    }

    type Pos = (i32, i32);
    let mut squares: HashMap<(Pos, Pos, Pos, Pos), i32> = HashMap::new();
    for ((x1, y1), (x2, y2)) in lines.into_iter() {
        let diff_x = x2 - x1;
        let diff_y = y2 - y1;
        for sign in [1, -1] {
            let mut square = [
                (x1, y1),
                (x2, y2),
                (x2 - sign * diff_y, y2 + sign * diff_x),
                (x1 - sign * diff_y, y1 + sign * diff_x),
            ];
            square.sort();
            let [a, b, c, d] = square;

            *squares.entry((a, b, c, d)).or_default() += 1;
        }
    }

    Ok(squares.values().filter(|&&score| score == 4).count() as i32)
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
        r".#...
....#
.....
#....
...#.",
        1
    )]
    #[case(
        r"..#..
.....
#...#
.....
..#..",
        1
    )]
    #[case(
        r"....#..
.......
#......
.......
......#
.......
..#....",
        1
    )]
    #[case(
        r"#.###
.##.#
##.##
.#.#.
.##.#",
        5
    )]
    #[case(
        r"#######
#######
#######
#######
#######
#######
#######",
        196
    )]
    fn partr_test(#[case] input: &str, #[case] expected: i32) {
        let cur = Cursor::new(input.as_bytes());
        let result = part2(cur).unwrap();

        assert_eq!(result, expected);
    }
}
