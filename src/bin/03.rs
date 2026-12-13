advent_of_code::solution!(3);

use advent_of_code::Mat;

fn parse_input(input: &str) -> Option<Mat<char>> {
    let vals: Vec<Vec<char>> = input
        .split_whitespace()
        .map(|line| line.chars().collect())
        .collect();
    match Mat::from_vecs(&vals) {
        Ok(mat) => Some(mat),
        Err(error) => {
            println!("Could not parse input: {error}");
            None
        }
    }
}

fn solve(input: &str, with_rotation: bool) -> Option<u64> {
    let grid = parse_input(input)?;
    let mut trees = Vec::new();
    let mut tree_by_index = Mat::with_value(grid.cols() + 1, grid.rows(), 0usize);
    for r in 0..grid.rows() {
        for c in 0..grid.cols() {
            tree_by_index[(r, c)] = trees.len();
            if grid[(r, c)] == '#' {
                trees.push((r, c));
            }
        }
        tree_by_index[(r, grid.cols())] = trees.len();
    }
    let num_squares = trees
        .iter()
        .map(|&(r, c)| {
            let max_row = if with_rotation {
                // r2 - r <= c
                (r + c + 1).min(grid.rows())
            } else {
                r + 1
            };
            let mut num_squares = 0;
            for r2 in r..max_row {
                // c2 > c
                let start_col = (c + 1).min(grid.cols());
                // c_offset + r_offset + r < grid.rows()
                // c + c_offset + r2 < c + grid.rows()
                // c2 + r2 < c + grid.rows()
                // c2 < c + grid.rows() - r2
                let end_col = (c + grid.rows() - r2).min(grid.cols());

                for &(_, c2) in &trees[tree_by_index[(r2, start_col)]..tree_by_index[(r2, end_col)]]
                {
                    let side_c = c2 - c;
                    let side_r = r2 - r;
                    num_squares += if (grid[(r + side_c, c - side_r)] == '#')
                        & (grid[(r2 + side_c, c2 - side_r)] == '#')
                    {
                        1
                    } else {
                        0
                    };
                }
            }
            num_squares
        })
        .sum();
    Some(num_squares)
}

pub fn part_one(input: &str) -> Option<u64> {
    solve(input, false)
}

pub fn part_two(input: &str) -> Option<u64> {
    solve(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(2));
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(5));
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(1));
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(6));
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(6));
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(196));
    }
}
