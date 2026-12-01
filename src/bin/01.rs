use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let inputs: Vec<u64> = input
        .lines()
        .filter_map(|it| it.trim().parse::<u64>().ok())
        .collect();
    let mut map: HashMap<u64, u64> = HashMap::new();
    for i in inputs {
        *map.entry(i).or_insert(0) += 1;
    }

    let mut sorted: Vec<(&u64, &u64)> = map.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    Some(sorted[..3].iter().map(|it| *it.0).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let inputs: Vec<u64> = input
        .lines()
        .filter_map(|it| it.trim().parse::<u64>().ok())
        .collect();
    let mut map: HashMap<u64, u64> = HashMap::new();
    for i in inputs {
        *map.entry(i).or_insert(0) += 1;
    }

    let mut sorted: Vec<(&u64, &u64)> = map.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    Some(sorted[..3].iter().map(|it| *it.0).product())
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
