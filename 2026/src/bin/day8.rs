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
    fn generate(&self, inc_start: usize) -> String {
        let start = self.start - 1 + inc_start; // start indexing at zero

        let mut n = 1;
        let mut password = self.seed.clone();

        // take n+1 letters from nth pos and append it in reverse
        while password.len() + n - 1 < start + self.length {
            // Cut first character and append the reversed first n characters
            password = password[1..].to_string()
                + &password[..n].to_owned().chars().rev().collect::<String>();

            if n > 10000 {
                println!("Safety break at n={n}");
                break;
            }

            n += 1;
        }

        let offset = start - n + 1; // n+1 is the no. of cut characters
        password[offset..offset + self.length].into()
    }

    // Derived by solving for n in the step_start() equation:
    //   n=(sqrt(8[position-seed_length] + 1) + 1)/2
    fn step_for_position(&self, position: usize) -> usize {
        (((8 * (position - self.seed.len()) + 1) as f64).sqrt() as usize + 1) / 2
    }

    // Start position of a given step, derived from observation (writing out n=1->n=5 on paper)
    fn step_start(&self, n: usize) -> usize {
        self.seed.len() + n * (n - 1) / 2
    }

    fn generate_analytical(&self, inc_start: usize) -> String {
        let pass_start = self.start - 1 + inc_start; // start indexing at zero

        // String we append found password characters to
        let mut password = String::new();

        // For each character determine its corresponding seed character
        for pos_password in pass_start..pass_start + self.length {
            // println!("Finding character at position {pos_password}");

            let mut pos = pos_password;

            // Stop when a character position has been mapped back to the seed range
            while pos >= self.seed.len() {
                // Determine the step number n the character position gets mapped by
                let n = self.step_for_position(pos);
                // Determine the start of the range that step n maps to
                let n_target_start = self.step_start(n);

                // Determine the offset from the left within the range step n maps to
                let pos_offset = pos - n_target_start;

                // Step n sources from n-1..n-1+n
                let n_source_end = n - 1 + n;

                // Take the offset from the left and take this to be the offset from the right
                // in the range the step sources from (reverse operation)
                pos = n_source_end - 1 - pos_offset;

                // println!("n={n}({n_source_start}..{n_source_end}): position {pos_before} -> {pos}");
            }

            password.push(self.seed[pos..pos + 1].parse().unwrap());
        }

        password
    }
}

fn main() {
    let generator = fs::read_to_string("input/day8.txt")
        .expect("Failed to read input")
        .parse::<PasswordGenerator>()
        .unwrap();

    println!("Part 1: {}", generator.generate(0)); // Attempts: fhpqmsdhpqnfqmfh
    println!("Part 2: {}", generator.generate_analytical(100000000000000)); // Attempts: mqnfsdqpqnfsdhpm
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
            PasswordGenerator::from_str(SAMPLE).unwrap().generate(0),
            "dceacbed"
        );
    }

    #[test]
    fn test_sample_part_2() {
        assert_eq!(
            PasswordGenerator::from_str(SAMPLE)
                .unwrap()
                .generate_analytical(0),
            "dceacbed"
        );
        assert_eq!(
            PasswordGenerator::from_str(SAMPLE)
                .unwrap()
                .generate_analytical(100000000000000),
            "edebcaac"
        );
    }

    #[test]
    fn test_step_for_position() {
        let generator = PasswordGenerator::from_str(SAMPLE).unwrap();
        assert_eq!(generator.step_for_position(5), 1);
        assert_eq!(generator.step_for_position(6), 2);
        assert_eq!(generator.step_for_position(7), 2);
        assert_eq!(generator.step_for_position(8), 3);
        assert_eq!(generator.step_for_position(9), 3);
        assert_eq!(generator.step_for_position(10), 3);
        assert_eq!(generator.step_for_position(11), 4);
        assert_eq!(generator.step_for_position(12), 4);
        assert_eq!(generator.step_for_position(13), 4);
        assert_eq!(generator.step_for_position(14), 4);
        assert_eq!(generator.step_for_position(15), 5);
    }
}
