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

pub fn part2<R: BufRead>(reader: R) -> Result<i32, Box<dyn std::error::Error>> {
    let program: Vec<i32> = reader
        .lines()
        .flat_map(|l| l.unwrap().chars().collect::<Vec<char>>())
        .map(encoded_waypoint)
        .collect();

    let n = program.len() as i32;
    let mut min_non_red: Option<i32> = None;

    for &v in &program {
        if v != 1 {
            min_non_red = Some(min_non_red.map_or(v, |m| m.min(v)));
        }
    }

    let result = match min_non_red {
        None => 6 * n,
        Some(m) => 6 * (n - 1) + (m - 1),
    };

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use std::io::Cursor;

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn part2_test(#[case] input: &str, #[case] expected: i32) {
        let cur = Cursor::new(input.as_bytes());
        let result = part2(cur).unwrap();

        assert_eq!(result, expected);
    }
}
