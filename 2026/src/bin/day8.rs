use std::{fs, str::FromStr};

struct PasswordGenerator {
    seed: String,
    start: usize,
    length: usize,
}

impl FromStr for PasswordGenerator {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parameters = s.trim().lines().map(|l| l.split_once(": ").unwrap().1);
        Ok(Self {
            seed: parameters.next().unwrap().to_string(),
            start: parameters
                .next()
                .unwrap()
                .parse()
                .map_err(|e| format!("Invalid start: {e}"))?,
            length: parameters
                .next()
                .unwrap()
                .parse()
                .map_err(|e| format!("Invalid length: {e}"))?,
        })
    }
}

impl PasswordGenerator {
    fn generate(&self) -> String {
        let mut password = self.seed.clone();
        let mut n = 0;

        // take n+1 letters from nth pos and append it in reverse
        while password.len() < self.start + self.length {
            password.push_str(
                password[n..=n + n]
                    .to_owned()
                    .chars()
                    .rev()
                    .collect::<String>()
                    .as_str(),
            );

            n += 1;
        }

        let start = self.start - 1; // start indexing at zero
        password[start..start + self.length].into()
    }
}

fn main() {
    let generator = fs::read_to_string("input/day8.txt")
        .expect("Failed to read input")
        .parse::<PasswordGenerator>()
        .unwrap();

    println!("Part 1: {}", generator.generate()); // Attempts: fhpqmsdhpqnfqmfh
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const SAMPLE: &str = r#"
Seed: abcde
Password start: 60
Password length: 8
"#;
    #[test]
    fn test_sample_part_1() {
        assert_eq!(
            PasswordGenerator::from_str(SAMPLE).unwrap().generate(),
            "dceacbed"
        );
    }
}
