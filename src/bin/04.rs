advent_of_code::solution!(4);

fn shortest_sequence(barcode: &str) -> u64 {
    let barcode = barcode.as_bytes();
    for pattern_len in 1..barcode.len() {
        let pattern_valid = (0..pattern_len).all(|pattern_idx| {
            let mut non_wildcards = (pattern_idx..barcode.len())
                .step_by(pattern_len)
                .map(|i| barcode[i])
                .filter(|&c| c != b'?');
            if let Some(char) = non_wildcards.next() {
                non_wildcards.all(|c| c == char)
            } else {
                true
            }
        });
        if pattern_valid {
            return pattern_len as u64;
        }
    }
    barcode.len() as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(input.lines().map(shortest_sequence).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(shortest_sequence(&input.lines().collect::<String>()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
