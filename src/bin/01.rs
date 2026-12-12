use std::collections::HashMap;

advent_of_code::solution!(1);

fn solve_generic<T, F>(input: &str, constructor: F) -> Option<u64>
where
    F: Fn(i32) -> T,
    T: Ord,
{
    let mut accumulator: HashMap<u64, i32> = HashMap::new();
    for num in input
        .split_whitespace()
        .map(|num| num.parse().expect("Could not parse number"))
    {
        *accumulator.entry(num).or_insert(0) += 1;
    }
    let mut vals = accumulator.into_iter().collect::<Vec<_>>();
    vals.select_nth_unstable_by_key(3, |a| constructor(a.1));
    Some(vals.iter().take(3).map(|(k, _)| *k).product::<u64>())
}

pub fn part_one(input: &str) -> Option<u64> {
    solve_generic(input, std::cmp::Reverse)
}

pub fn part_two(input: &str) -> Option<u64> {
    solve_generic(input, |t| t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
