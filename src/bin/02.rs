use std::collections::HashMap;

advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Color {
    Red = 0,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn parse_input(input: &str) -> Option<Vec<Color>> {
    input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => {
                println!("Unexpected character in input: {c}");
                None
            }
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let parsed = parse_input(input)?;
    Some(parsed.iter().fold(0, |dist, &target| {
        let cur_color = dist % 6;
        let target = target as u64;
        let step = (target + (if cur_color >= target { 6 } else { 0 })) - cur_color;
        dist + step
    }))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = [0, 0, 0, 0, 0, 0];
    for target in parse_input(input)?.into_iter() {
        counts[target as usize] += 1;
    }
    let mut cur_color = 0usize;
    let mut distance = 0u64;
    loop {
        distance += counts[cur_color] * 6;
        counts[cur_color] = 0;
        if counts.into_iter().sum::<u64>() == 0 {
            break;
        }
        let mut next_dist = 5u64;
        while counts[(cur_color + next_dist as usize) % 6] == 0 {
            next_dist -= 1;
        }
        cur_color = (cur_color + next_dist as usize) % 6;
        distance += next_dist;
        counts[cur_color] -= 1;
    }
    Some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(11));
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(30));
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(32));
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(33));
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(55));
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(103));
    }
}
