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

    pub fn part_2(&self) -> usize {
        self.map.rotated_squares()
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

    pub fn rotated_squares(&self) -> usize {
        let mut count = 0;

        // Iterate over all points regardless of them having a tree
        for (i, _) in self.raster.iter().enumerate() {
            let x = i % self.width;
            let y = i / self.width;

            // Determine remaining points in x and y direction
            let rem_x = self.width - x;
            let rem_y = self.height - y;

            // Check for square with side length 1 up until the remaining space (least of x/y direction)
            for inc in 1..rem_x.min(rem_y) {
                // For each square also check each possible rotational variant. This is done by
                // clockwise incrementation of the corner positions along the edges. Thus the edge
                // length determines the number of iterations to check for.
                for inc_rot in 0..inc {
                    // left top corner moves right along the edge
                    let i_top_left = i + inc_rot;
                    // right top corner moves down along the edge
                    let i_top_right = y * self.width + x + inc + inc_rot * self.width;
                    // left bottom corner moves up along the edge
                    let i_bottom_left =
                        y * self.width + x + inc * self.width - inc_rot * self.width;
                    // right bottom corner moves left along the edge
                    let i_bottom_right = y * self.width + x + inc * self.width + inc - inc_rot;

                    // test if a tree is at all four corners
                    if self.raster[i_top_left]
                        && self.raster[i_top_right]
                        && self.raster[i_bottom_left]
                        && self.raster[i_bottom_right]
                    {
                        count += 1;
                    }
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
    println!("Part 2: {}", problem.part_2()); // Attempts: 1622
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const PART1_SAMPLE1: &str = r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#;

    const PART1_SAMPLE2: &str = r#"
#####
#####
#####
#####
#####
"#;

    const PART2_SAMPLE1: &str = r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#;

    const PART2_SAMPLE2: &str = r#"
#######
#######
#######
#######
#######
#######
#######
"#;

    #[test]
    fn test_sample_part_1() {
        assert_eq!(Problem::from_str(PART1_SAMPLE1).unwrap().part_1(), 5);
        assert_eq!(Problem::from_str(PART1_SAMPLE2).unwrap().part_1(), 30);
    }

    #[test]
    fn test_sample_part_2() {
        assert_eq!(Problem::from_str(PART2_SAMPLE1).unwrap().part_2(), 5);
        assert_eq!(Problem::from_str(PART2_SAMPLE2).unwrap().part_2(), 196);
    }
}
