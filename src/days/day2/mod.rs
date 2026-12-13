use std::collections::HashMap;
use std::sync::LazyLock;

use itertools::Itertools;

static WAYPOINTS: LazyLock<HashMap<char, usize>> =
    LazyLock::new(|| HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]));

fn distance_between(from: char, to: char) -> usize {
    if to == from {
        return 6;
    }

    let from = WAYPOINTS.get(&from).unwrap();
    let to = WAYPOINTS.get(&to).unwrap();

    (to + 6 - from) % 6
}

fn distance_for_program(program: impl Iterator<Item = char>) -> usize {
    ['r']
        .into_iter()
        .chain(program)
        .array_windows::<2>()
        .fold(0, |acc, [from, to]| acc + distance_between(from, to))
}

pub fn solve(input: String) -> anyhow::Result<()> {
    let input = input.trim();

    println!("part 1: {}", distance_for_program(input.chars()));

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_distance_between() {
        assert_eq!(
            [('r', 'r'), ('r', 'o'), ('r', 'g'), ('v', 'r'), ('o', 'r'),]
                .map(|(from, to)| distance_between(from, to)),
            [6, 1, 3, 1, 5]
        )
    }

    #[test]
    fn test_distance_for_program() {
        assert_eq!(
            ["obbvb", "roygbv", "vbgyor", "vvvvvv"]
                .map(|program| distance_for_program(program.chars())),
            [16, 11, 30, 35]
        )
    }
}
