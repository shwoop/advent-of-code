use std::io::BufRead;
use std::vec::Vec;

fn encoded_waypoint(wp: char) -> i32 {
    match wp {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!(),
    }
}

fn travelled(from: i32, to: i32) -> i32 {
    let raw_dist = to - from;

    if raw_dist < 1 { 6 + raw_dist } else { raw_dist }
}

struct Acc {
    pub acc: i32,
    pub last: i32,
}

pub fn part1<R: BufRead>(reader: R) -> Result<i32, Box<dyn std::error::Error>> {
    let program = reader
        .lines()
        .flat_map(|l| l.unwrap().chars().collect::<Vec<char>>());
    let Acc {
        acc: distance,
        last: _,
    } = program
        .into_iter()
        .map(encoded_waypoint)
        .fold(Acc { acc: 0, last: 1 }, |acc, n| Acc {
            acc: acc.acc + travelled(acc.last, n),
            last: n,
        });

    Ok(distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::io::Cursor;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn part1_test(#[case] input: &str, #[case] expected: i32) {
        let cur = Cursor::new(input.as_bytes());
        let result = part1(cur).unwrap();

        assert_eq!(result, expected);
    }
}
