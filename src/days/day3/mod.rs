fn parse_grid(grid: &str) -> Vec<Vec<char>> {
    grid.lines()
        .map(|l| l.chars().collect())
        .collect::<Vec<Vec<char>>>()
}

fn squares(grid: &[Vec<char>]) -> usize {
    let mut squares = 0usize;

    let max_column = grid[0].len() - 1;
    let max_row = grid.len() - 1;

    for (top_row_index, top_row) in grid.iter().enumerate() {
        for (left_column_index, &left_corner) in top_row.iter().enumerate() {
            if left_corner != '#' {
                continue;
            }

            // Found potential top left corner
            // Bottom right corner is the limiting factor
            let max_side_length = (max_column - left_column_index).min(max_row - top_row_index);

            for side_length in 1..=max_side_length {
                let right_column_index = left_column_index + side_length;
                let bottom_row_index = top_row_index + side_length;

                if grid[top_row_index][right_column_index] != '#' {
                    continue;
                }

                // bottom left
                if grid[bottom_row_index][left_column_index] != '#'
                    // bottom right
                    || grid[bottom_row_index][right_column_index] != '#'
                {
                    continue;
                }

                squares += 1
            }
        }
    }

    squares
}

pub fn solve(input: String) -> anyhow::Result<()> {
    let grid = parse_grid(&input);

    println!("part 1: {}", squares(&grid));

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_one_square() {
        assert_eq!(
            [
                "#...#
.....
.....
.....
#...#",
                ".#..#
.....
.....
.#..#
.....",
                ".....
.....
.##..
.##..
.....",
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ]
            .map(|input| squares(&parse_grid(input))),
            [1, 1, 1, 1]
        )
    }

    #[test]
    fn test_two_squares() {
        assert_eq!(
            [
                "#..#
.##.
.##.
#..#",
                "#...#
.....
..#.#
.....
#.#.#",
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
                ".##..
.##.#
.....
#.##.
..##."
            ]
            .map(|input| squares(&parse_grid(input))),
            [2, 2, 2, 2]
        )
    }

    #[test]
    fn test_many_squares() {
        assert_eq!(
            [
                "#.#.#
.....
#.#.#
.....
#.#.#",
                "#####
#####
#####
#####
#####"
            ]
            .map(|input| squares(&parse_grid(input))),
            [5, 30]
        )
    }
}
