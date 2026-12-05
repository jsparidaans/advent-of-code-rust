use std::str::Chars;

advent_of_code::solution!(2);
struct Sequence {
    inner: String,
}
impl Sequence {
    fn new() -> Self {
        Self {
            inner: "roygbv".to_string(),
        }
    }
    fn chars(&self) -> Chars {
        self.inner.chars()
    }
}
pub fn part_one(input: &str) -> Option<u64> {
    let mut dist = 0;
    let lines = input.lines();
    for line in lines {
        let mut pointer = 0;
        line.chars().for_each(|it| {
            let next_pos = calculate_distance_to_next(it, pointer);
            dist += next_pos;
            pointer = (next_pos + pointer) % 6;
        });
    }
    u64::try_from(dist).ok()
}
fn calculate_distance_to_next(c: char, current_pos: usize) -> usize {
    let sequence = Sequence::new().chars().collect::<Vec<char>>();
    let mut next_pos = sequence.iter().position(|p| c == *p).unwrap_or(0);
    // println!("{dist} += {next_pos} - {pointer}");
    if next_pos <= current_pos {
        next_pos += 6
    }
    next_pos - current_pos
}
fn sort_by_distance(s: &str) -> String {
    let mut slice = s.chars().collect::<Vec<char>>();
    let sorted = slice.iter().enumerate().map(|(index, _)| {
        let mut pointer = 0;
        let ch = slice
            .iter()
            .max_by_key(|c| {
                let next_pos = calculate_distance_to_next(**c, pointer);
                println!("{c}, {index} -> {next_pos}");
                pointer = (next_pos + pointer) % 6;
                next_pos
            })
            .unwrap();
        println!("{index}->{ch}");
        ch
    });
    sorted.into_iter().collect()
}
pub fn part_two(input: &str) -> Option<u64> {
    let lines = input.lines();
    let mut dist = 0;
    for line in lines {
        let mut pointer = 0;
        let sorted = sort_by_distance(line);
        println!("{sorted}");
        sorted.chars().for_each(|it| {
            let next_pos = calculate_distance_to_next(it, pointer);
            dist += next_pos;
            pointer = (next_pos + pointer) % 6;
        });
    }
    u64::try_from(dist).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16 + 11 + 30 + 35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(32 + 33 + 55 + 103));
    }
}
