fn parse_grid(grid: &str) -> Vec<Vec<char>> {
    grid.lines()
        .map(|l| l.chars().collect())
        .collect::<Vec<Vec<char>>>()
}

fn squares(grid: &[Vec<char>]) -> usize {
    let mut squares = 0usize;

    let max_column = grid[0].len() - 1;
    let max_row = grid.len() - 1;

    // Note: skip last column and last row (can't have square with side length 1)
    for (top_row_index, top_row) in grid.iter().take(max_row).enumerate() {
        for (left_column_index, &left_corner) in top_row.iter().take(max_column).enumerate() {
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

fn squares_with_rotation(grid: &[Vec<char>]) -> usize {
    let mut total = 0usize;

    let max_column = grid[0].len() - 1;
    let max_row = grid.len() - 1;

    // Note: skip last column and last row (can't have square with side length 1)
    for (top_left_row_index, top_left_row) in grid.iter().take(max_row).enumerate() {
        for (top_left_column_index, &top_left_corner) in
            top_left_row.iter().take(max_column).enumerate()
        {
            if top_left_corner != '#' {
                continue;
            }

            // Found potential top left corner

            // Find right corners - row and column must be > current corner
            for top_right_column_index in top_left_column_index + 1..=max_column {
                for top_right_row_index in top_left_row_index + 1..=max_row {
                    if grid[top_right_row_index][top_right_column_index] != '#' {
                        continue;
                    }

                    let delta_row = top_right_row_index - top_left_row_index;
                    let delta_column = top_right_column_index - top_left_column_index;

                    let bottom_left_row_index = top_left_row_index + delta_column;
                    if bottom_left_row_index > max_row {
                        continue;
                    }

                    if delta_row > top_left_column_index {
                        continue;
                    }
                    let bottom_left_column_index = top_left_column_index - delta_row;
                    if grid[bottom_left_row_index][bottom_left_column_index] != '#' {
                        continue;
                    }

                    let bottom_right_row_index = bottom_left_row_index + delta_row;
                    if bottom_right_row_index > max_row {
                        continue;
                    }
                    let bottom_right_column_index = bottom_left_column_index + delta_column;
                    if bottom_right_column_index > max_column
                        || grid[bottom_right_row_index][bottom_right_column_index] != '#'
                    {
                        continue;
                    }

                    total += 1
                }
            }
        }
    }

    total + squares(grid)
}

pub fn solve(input: String) -> anyhow::Result<()> {
    let grid = parse_grid(&input);

    println!("part 1: {}", squares(&grid));

    println!("part 2: {}", squares_with_rotation(&grid));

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

    #[test]
    fn test_one_square_with_rotation() {
        assert_eq!(
            [
                "#...#
.....
.....
.....
#...#",
                ".#...
....#
.....
#....
...#.
",
                "..#..
.....
#...#
.....
..#..
",
                "....#..
.......
#......
.......
......#
.......
..#....
"
            ]
            .map(|input| squares_with_rotation(&parse_grid(input))),
            [1, 1, 1, 1]
        )
    }

    #[test]
    fn test_many_squares_with_rotation() {
        assert_eq!(
            [
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
                "#.###
.##.#
##.##
.#.#.
.##.#",
                "#######
#######
#######
#######
#######
#######
#######"
            ]
            .map(|input| squares_with_rotation(&parse_grid(input))),
            [6, 6, 5, 196]
        )
    }
}
