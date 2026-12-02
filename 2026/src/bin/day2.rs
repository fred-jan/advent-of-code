use std::{fs, str::FromStr, vec};

struct Problem {
    robot: Robot,
    program: WaypointSequence,
}

impl FromStr for Problem {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            robot: Robot::new(WaypointSequence::from_str("roygbv")?),
            program: WaypointSequence::from_str(s.trim())?,
        })
    }
}

impl Problem {
    pub fn part_1(&self) -> usize {
        self.robot.distance(&self.program)
    }

    pub fn part_2(&self) -> usize {
        self.robot.max_distance(&self.program)
    }
}

struct Robot {
    pattern: WaypointSequence,
}

impl Robot {
    pub fn new(pattern: WaypointSequence) -> Self {
        Self { pattern }
    }

    pub fn distance(&self, program: &WaypointSequence) -> usize {
        let mut waypoints = self
            .pattern
            .waypoints
            .iter()
            .cloned()
            .cycle()
            .skip(1) // Already at red, so put cursor on next waypoint
            .enumerate(); // Add increment index to each waypoint

        for wp_next in &program.waypoints {
            // Advance the cursor until the next waypoint
            waypoints
                .find(|(_, wp)| *wp == *wp_next)
                .expect("Next waypoint should always exist");
        }

        // Read the cursor index
        waypoints.next().unwrap().0
    }

    pub fn max_distance(&self, program: &WaypointSequence) -> usize {
        let mut program_waypoints = vec![];

        for wp_pattern in self
            .pattern
            .waypoints
            .iter()
            .cloned()
            .skip(1)
            .chain(std::iter::once(self.pattern.waypoints[0]))
            .rev()
        {
            program_waypoints.append(
                &mut program
                    .waypoints
                    .iter()
                    .filter(|wp_program| **wp_program == wp_pattern)
                    .copied()
                    .collect(),
            )
        }

        self.distance(&WaypointSequence {
            waypoints: program_waypoints,
        })
    }
}

struct WaypointSequence {
    waypoints: Vec<Waypoint>,
}

impl FromStr for WaypointSequence {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            waypoints: s
                .chars()
                .map(Waypoint::try_from)
                .collect::<Result<Vec<Waypoint>, _>>()?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(format!("Unknown waypoint: {c}")),
        }
    }
}

fn main() {
    let problem = fs::read_to_string("input/day2.txt")
        .expect("Failed to read input")
        .parse::<Problem>()
        .unwrap();

    println!("Part 1: {}", problem.part_1()); // Attempts: 3660
    println!("Part 2: {}", problem.part_2()); // Attempts: 6067
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn test_sample_part_1() {
        let robot = Robot::new(WaypointSequence::from_str("roygbv").unwrap());

        assert_eq!(
            11,
            robot.distance(&"roygbv".parse::<WaypointSequence>().unwrap())
        );
        assert_eq!(
            30,
            robot.distance(&"vbgyor".parse::<WaypointSequence>().unwrap())
        );
        assert_eq!(
            35,
            robot.distance(&"vvvvvv".parse::<WaypointSequence>().unwrap())
        );
    }

    #[test]
    fn test_sample_part_2() {
        let robot = Robot::new(WaypointSequence::from_str("roygbv").unwrap());

        assert_eq!(
            33,
            robot.max_distance(&"vrvbvg".parse::<WaypointSequence>().unwrap())
        );
        assert_eq!(
            55,
            robot.max_distance(&"groovyyoyo".parse::<WaypointSequence>().unwrap())
        );
        assert_eq!(
            103,
            robot.max_distance(&"roygbvroygbvroygbv".parse::<WaypointSequence>().unwrap())
        );
    }
}
