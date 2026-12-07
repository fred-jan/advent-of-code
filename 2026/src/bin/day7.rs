use std::{fs, ops::Sub, str::FromStr, vec};

#[derive(Debug)]
struct Problem {
    instructions: Vec<Instruction>,
}

impl FromStr for Problem {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            instructions: s
                .trim()
                .lines()
                .map(|l| l.parse::<Instruction>())
                .collect::<Result<Vec<Instruction>, _>>()?,
        })
    }
}

impl Problem {
    fn direction_for(&self, location: &String) -> Option<&Direction> {
        self.instructions
            .iter()
            .find(|instruction| instruction.location == *location)
            .map(|instruction| &instruction.direction)
    }

    fn with_inverse_instructions(&self) -> Self {
        Self {
            instructions: self
                .instructions
                .iter()
                .cloned()
                .chain(
                    self.instructions
                        .iter()
                        .flat_map(|instruction| instruction.invert()),
                )
                .collect(),
        }
    }

    fn coordinates_of(&self, location: &str) -> Result<(u32, u32), String> {
        // TODO: do not process rules that are in progress
        // Adjust direction_for so that the inverse of the active rule is never selected?

        println!("Looking up {location}");
        match self.direction_for(&location.to_string()) {
            Some(Direction::At(x, y)) => {
                println!("{location}: at ({x},{y})");

                Ok((*x, *y))
            }
            Some(Direction::Offset(ref_location, dx, dy)) => {
                let (x, y) = self.coordinates_of(ref_location)?;

                println!("{location}: offset ({dx},{dy}) from {ref_location}");

                Ok(((x as i32 + dx) as u32, (y as i32 + dy) as u32))
            }
            Some(Direction::Between(left, right)) => {
                let (lx, ly) = self.coordinates_of(left)?;
                let (rx, ry) = self.coordinates_of(right)?;

                let new_x = lx.min(rx) + lx.abs_diff(rx) / 2;
                let new_y = ly.min(ry) + ly.abs_diff(ry) / 2;

                println!("{location}: Between ({lx},{ly}) and ({rx},{ry}) is ({new_x},{new_y}))");

                Ok((new_x, new_y))
            }
            Some(Direction::InvertedBetween(from, ref_location)) => {
                println!("{location}: Add {from}->{ref_location} to {from}");

                let (x, y) = self.coordinates_of(from)?;
                let (rx, ry) = self.coordinates_of(ref_location)?;

                let new_x = (x as i32 + (rx as i32 - x as i32)) as u32;
                let new_y = (y as i32 + (ry as i32 - y as i32)) as u32;

                Ok((new_x, new_y))
            }
            _ => Err(format!("No direction for {location}")),
        }
    }
}

#[derive(Debug, Clone)]
struct Instruction {
    location: String,
    direction: Direction,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((location, direction)) = s.split_once(" is ") {
            return Ok(Self {
                location: location.to_string(),
                direction: direction.parse()?,
            });
        }
        Err(format!("Ivalid instruction: {s}"))
    }
}

impl Instruction {
    fn invert(&self) -> Vec<Self> {
        match &self.direction {
            Direction::Offset(other_location, dx, dy) => vec![Self {
                location: other_location.clone(),
                direction: Direction::Offset(self.location.clone(), -dx, -dy),
            }],
            Direction::Between(left, right) => vec![
                Self {
                    location: left.clone(),
                    direction: Direction::InvertedBetween(self.location.clone(), right.clone()),
                },
                Self {
                    location: right.clone(),
                    direction: Direction::InvertedBetween(self.location.clone(), left.clone()),
                },
            ],
            _ => vec![],
        }
    }
}

#[derive(Debug, Clone)]
enum Direction {
    At(u32, u32),
    Offset(String, i32, i32),
    Between(String, String),
    InvertedBetween(String, String),
}

impl FromStr for Direction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((_, coordinates)) = s.split_once("at ")
            && let Some((x, y)) = coordinates.split_once(',')
        {
            Ok(Self::At(
                x.parse()
                    .map_err(|e| format!("Invalid X coordinate {x}: {e}"))?,
                y.parse()
                    .map_err(|e| format!("Invalid Y coordinate {y}: {e}"))?,
            ))
        } else if let Some((offset, reference)) = s.split_once(" from ")
            && let Some((dx, dy)) = offset.split_once(',')
        {
            Ok(Self::Offset(
                reference.to_string(),
                dx.parse()
                    .map_err(|e| format!("Invalid X-offset {dx}: {e}"))?,
                dy.parse()
                    .map_err(|e| format!("Invalid Y offset {dy}: {e}"))?,
            ))
        } else if let Some((_, rem)) = s.split_once("between ")
            && let Some((first, second)) = rem.split_once(" and ")
        {
            Ok(Self::Between(first.to_string(), second.to_string()))
        } else {
            Err(format!("Invalid direction: {s}"))
        }
    }
}

fn main() {
    let problem = fs::read_to_string("input/day7.txt")
        .expect("Failed to read input")
        .parse::<Problem>()
        .unwrap();

    // println!("Part 1: {:?}", problem.coordinates_of("SHOVEL").ok()); // Attempts: (13156,13841)
    println!(
        "Part 2: {:?}",
        problem
            .with_inverse_instructions()
            .coordinates_of("X")
            .unwrap()
    ); // Attempts: ()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const SAMPLE: &str = r#"
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#;
    #[test]
    fn test_sample_part_1() {
        assert_eq!(
            Problem::from_str(SAMPLE)
                .unwrap()
                .coordinates_of("SHOVEL")
                .ok(),
            Some((10185, 13797))
        );
    }
}
