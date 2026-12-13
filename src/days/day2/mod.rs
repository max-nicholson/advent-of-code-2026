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

fn max_distance_for_program(program: impl Iterator<Item = char>) -> usize {
    let waypoint_frequency: HashMap<char, usize> = program.fold(HashMap::new(), |mut acc, curr| {
        *acc.entry(curr).or_default() += 1;

        acc
    });

    let mut distance: usize = 0;
    let mut from = 'r';

    // Furthest distance will be 'color' -> 'color', so we want to travel between the same colour
    // in a block
    // Once a "block" of color is complete, we prioritise the largest distance _between_ the colors
    // i.e. from color to the _previous_ color in the order
    for waypoint in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let frequency = waypoint_frequency.get(&waypoint);

        if let Some(&frequency) = frequency {
            distance += distance_between(from, waypoint);

            if frequency > 1 {
                distance += 6 * (frequency - 1)
            }

            from = waypoint
        }
    }

    distance
}

pub fn solve(input: String) -> anyhow::Result<()> {
    let input = input.trim();

    println!("part 1: {}", distance_for_program(input.chars()));

    println!("part 2: {}", max_distance_for_program(input.chars()));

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

    #[test]
    fn test_max_distance_for_program() {
        assert_eq!(
            ["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"]
                .map(|program| max_distance_for_program(program.chars())),
            [32, 33, 55, 103]
        )
    }
}
