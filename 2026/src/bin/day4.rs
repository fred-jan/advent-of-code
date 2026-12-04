use std::{collections::HashMap, fs, str::FromStr};

struct Problem {
    barcodes: Vec<Barcode>,
}

impl FromStr for Problem {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            barcodes: s.trim().lines().map(Barcode::new).collect(),
        })
    }
}

impl Problem {
    pub fn part_1(&self) -> usize {
        self.barcodes
            .iter()
            .map(|barcode| barcode.instructions())
            .sum()
    }

    pub fn part_2(&self) -> usize {
        Barcode::new(
            self.barcodes
                .iter()
                .map(|barcode| barcode.contents.as_str())
                .collect::<String>()
                .as_str(),
        )
        .instructions()
    }
}

struct Barcode {
    contents: String,
}

impl Barcode {
    fn new(contents: &str) -> Self {
        Self {
            contents: contents.to_string(),
        }
    }

    fn instructions(&self) -> usize {
        // Test with instructions of length 1 up until the total length of the barcore incrementally
        for len in 1..self.contents.len() {
            // Take the first part of the barcode as the instruction
            let (instruction, remainder) = self.contents.split_at(len);

            // Map to keep track of substituions of wildcards in the instruction
            let mut substitutions = HashMap::new();

            // Zip the repeated instruction over the remaining barcode to derive wildcard (?) values
            // in the instruction that would match (part of) the remainder of the barcode.
            for ((i, c_instruction), c_rem) in instruction
                .chars()
                .enumerate()
                .cycle()
                .zip(remainder.chars())
            {
                // If the instruction has a placeholder in a position for which its repeated pattern
                // observes a color value in the barcode, then record that color for this position.
                // Currently contradictions are not explicitly detected and handled at this point,
                // so substitutions for a given position might be overwritten by a different
                // substitution.
                if c_instruction == '?' && c_rem != '?' {
                    substitutions.insert(i, c_rem);
                }
            }

            // Apply the derived substitutions to the instruction and repeat it to make the length
            // equal to the remainder of the barcode.
            let subst_instruction: String = instruction
                .chars()
                .enumerate()
                .map(|(i, c)| match c {
                    '?' => *substitutions.get(&i).unwrap_or(&'?'),
                    _ => c,
                })
                .cycle()
                .take(remainder.len())
                .collect();

            // Apply the derived substitutions to the remainder of the barcode as well.
            let subst_remainder: String = remainder
                .chars()
                .enumerate()
                .map(|(i, c)| match c {
                    '?' => subst_instruction
                        .chars()
                        .nth(i % instruction.len())
                        .unwrap(),
                    _ => c,
                })
                .collect();

            if subst_instruction == subst_remainder {
                return instruction.len();
            }
        }

        self.contents.len()
    }
}

fn main() {
    let problem = fs::read_to_string("input/day4.txt")
        .expect("Failed to read input")
        .parse::<Problem>()
        .unwrap();

    println!("Part 1: {}", problem.part_1()); // Attempts: 8725, 8041
    println!("Part 2: {}", problem.part_2()); // Attempts: 1601
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const SAMPLE1: &str = r#"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;

    const SAMPLE2: &str = r#"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"#;

    #[test]
    fn test_sample_part_1() {
        assert_eq!(Barcode::new("rgbrgbrgbr").instructions(), 3);
        assert_eq!(Barcode::new("?rv").instructions(), 2);
        assert_eq!(Barcode::new("o??v???y").instructions(), 5);
        assert_eq!(Barcode::new("??bg?v??").instructions(), 4);
        assert_eq!(Barcode::new("??b?????").instructions(), 1);
        assert_eq!(Barcode::new("???").instructions(), 1);

        assert_eq!(Problem::from_str(SAMPLE1).unwrap().part_1(), 16);

        assert_eq!(Barcode::new("b?").instructions(), 1);
        assert_eq!(Barcode::new("vr??????").instructions(), 2);
        assert_eq!(Barcode::new("?b?").instructions(), 1);
    }

    #[test]
    fn test_sample_part_2() {
        assert_eq!(Problem::from_str(SAMPLE2).unwrap().part_2(), 16);
    }
}
