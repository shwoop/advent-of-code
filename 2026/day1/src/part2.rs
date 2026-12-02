use std::collections::HashMap;
use std::io::BufRead;
use std::vec::Vec;

#[derive(Debug)]
pub struct Acca {
    pub map: HashMap<i32, Vec<String>>,
    pub top_counts: Vec<i32>,
}

pub fn part2<R: BufRead>(reader: R) -> Result<i32, Box<dyn std::error::Error>> {
    // count our keys
    let m = reader
        .lines()
        .into_iter()
        .fold(HashMap::new(), |mut acc, c| {
            *acc.entry(c.unwrap()).or_insert(0) += 1;
            acc
        });

    let aa = m.into_iter().fold(
        Acca {
            map: HashMap::new(),
            top_counts: Vec::new(),
        },
        |mut acc, (k, v)| {
            // record 3 largest by appending our new count, sorting, taking uniques, then limiting to 3.
            acc.top_counts.push(v);
            acc.top_counts.sort();
            // part 2 no need to reverse
            // acc.top_counts.reverse();
            acc.top_counts.dedup();
            acc.top_counts.truncate(3);

            if acc.top_counts.contains(&v) {
                // if one of top 3, record
                acc.map.entry(v).or_insert(Vec::new()).push(k);
            } else {
                // if outside top 3, we don't care about any old records.
                acc.map.remove(&v);
            }

            acc
        },
    );

    let mut r = 1;
    let mut n = 3;

    'out: for cnt in aa.top_counts.into_iter() {
        for v in aa.map.get(&cnt).unwrap().into_iter() {
            r *= v.parse::<i32>().unwrap();
            n -= 1;
            if n == 0 {
                break 'out;
            }
        }
    }

    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn run_test_part2(input: &str, expectected: i32) {
        let cur = Cursor::new(input.as_bytes());
        let result = part2(cur).unwrap();
        assert_eq!(result, expectected);
    }

    #[test]
    fn part1_example() {
        let example = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;
        run_test_part2(example, 193050);
    }
}
