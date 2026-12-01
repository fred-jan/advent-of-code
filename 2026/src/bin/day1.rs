use std::{fs, str::FromStr};

struct Problem {
    ids: Vec<u32>,
}

impl FromStr for Problem {
    type Err = String;

    fn from_str(string: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            ids: string
                .lines()
                // Map ParseIntErr to our Err
                .map(|num| num.parse().map_err(|e| format!("{num:?}: {e}")))
                .collect::<Result<Vec<u32>, _>>()?,
        })
    }
}

impl Problem {
    // Generates sorted ID frequency table (low -> high)
    fn id_freqs(&self) -> Vec<(u32, usize)> {
        // Create a sorted list of IDs
        let mut sorted_ids = self.ids.clone();
        sorted_ids.sort();

        // Create a frequency table for the IDs
        let mut id_counts: Vec<(u32, usize)> = sorted_ids
            .chunk_by(|a, b| a == b)
            .map(|chunk| (chunk[0], chunk.len()))
            .collect();

        // Sort from low frequency to high frequency
        id_counts.sort_by_key(|a| a.1);
        id_counts
    }

    pub fn part_1(&self) -> u32 {
        // Take product of 3 most frequent IDs
        self.id_freqs()
            .iter()
            .rev()
            .take(3)
            .map(|(id, _)| id)
            .product()
    }

    pub fn part_2(&self) -> u32 {
        // Take product of 3 least frequent IDs
        self.id_freqs().iter().take(3).map(|(id, _)| id).product()
    }
}

fn main() {
    let problem = fs::read_to_string("input/day1.txt")
        .expect("Failed to read input")
        .parse::<Problem>()
        .unwrap();

    println!("Part 1: {}", problem.part_1()); // Attempts: 16309368
    println!("Part 2: {}", problem.part_2()); // Attempts: 60294190
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const SAMPLE: &str = r#"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn test_sample_part_1() {
        assert_eq!(186276, SAMPLE.parse::<Problem>().unwrap().part_1())
    }

    #[test]
    fn test_sample_part_2() {
        assert_eq!(193050, SAMPLE.parse::<Problem>().unwrap().part_2())
    }
}
