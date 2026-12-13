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

pub fn part_one(input: &str) -> Option<u64> {
    let grid = parse_input(input)?;
    let mut num_squares = 0;
    for x in 0..grid.cols() {
        for y in 0..grid.rows() {
            if grid[(x, y)] == '#' {
                let max_size = std::cmp::min(grid.cols() - x, grid.rows() - y);
                for size in 1..max_size {
                    if (grid[(x + size, y)] == '#')
                        & (grid[(x, y + size)] == '#')
                        & (grid[(x + size, y + size)] == '#')
                    {
                        num_squares += 1;
                    }
                }
            }
        }
    }
    Some(num_squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = parse_input(input)?;
    let mut trees = Vec::new();
    for r in 0..grid.rows() {
        for c in 0..grid.cols() {
            if grid[(r, c)] == '#' {
                trees.push((r, c));
            }
        }
    }
    let mut num_squares = 0;
    for (i, &(r, c)) in trees.iter().enumerate() {
        // all subsequent trees are on the same row or below
        for &(r2, c2) in &trees[i..] {
            // only try trees strictly on the right
            if c2 > c {
                let side_c = c2 - c;
                let side_r = r2 - r;

                // ensure the square is within the grid
                if (side_r <= c)
                    && (r + side_c + side_r < grid.rows())
                    && (c + side_c - side_r < grid.cols())
                    && ((grid[(r + side_c + side_r, c + side_c - side_r)] == '#')
                        & (grid[(r + side_c, c - side_r)] == '#'))
                {
                    num_squares += 1;
                }
            }
        }
    }
    Some(num_squares)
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
