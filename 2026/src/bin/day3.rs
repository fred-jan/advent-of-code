use std::{fs, str::FromStr};

struct Problem {
    map: Map,
}

impl FromStr for Problem {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            map: s.trim().parse::<Map>()?,
        })
    }
}

impl Problem {
    pub fn part_1(&self) -> usize {
        self.map.squares()
    }
}

struct Map {
    raster: Vec<bool>,
    width: usize,
    height: usize,
}

impl FromStr for Map {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            raster: s
                .replace("\n", "")
                .chars()
                .map(|c| matches!(c, '#'))
                .collect(),
            width: s.lines().nth(0).unwrap().len(),
            height: s.lines().count(),
        })
    }
}

impl Map {
    pub fn squares(&self) -> usize {
        let mut count = 0;

        // Iterate over points having a tree and take this to be the left top corner of a square
        for (i_top_left, _) in self
            .raster
            .iter()
            .enumerate()
            .filter(|(_, is_tree)| **is_tree)
        {
            let x = i_top_left % self.width;
            let y = i_top_left / self.width;

            let rem_x = self.width - x;
            let rem_y = self.height - y;

            for inc in 1..rem_x.min(rem_y) {
                let i_top_right = y * self.width + x + inc;
                let i_bottom_left = y * self.width + x + inc * self.width;
                let i_bottom_right = y * self.width + x + inc * self.width + inc;

                // test if a tree is at the other 3 corners
                if self.raster[i_top_right]
                    && self.raster[i_bottom_left]
                    && self.raster[i_bottom_right]
                {
                    count += 1;
                }
            }
        }

        count
    }
}

fn main() {
    let problem = fs::read_to_string("input/day3.txt")
        .expect("Failed to read input")
        .parse::<Problem>()
        .unwrap();

    println!("Part 1: {}", problem.part_1()); // Attempts: 329
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const SAMPLE1: &str = r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#;

    const SAMPLE2: &str = r#"
#####
#####
#####
#####
#####
"#;

    #[test]
    fn test_sample_part_1() {
        assert_eq!(Problem::from_str(SAMPLE1).unwrap().part_1(), 5);
        assert_eq!(Problem::from_str(SAMPLE2).unwrap().part_1(), 30);
    }
}
