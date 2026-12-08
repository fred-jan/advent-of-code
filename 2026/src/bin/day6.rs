use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    str::FromStr,
};

type Coordinates = (usize, usize);

#[derive(Debug)]
struct Manual {
    connections: HashMap<u32, HashSet<u32>>,
}

impl FromStr for Manual {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            connections: s
                .lines()
                .filter_map(|l| l.split_once('-'))
                .map(|(from, to)| {
                    (
                        from.parse::<u32>().unwrap(),
                        to.split(',')
                            .map(|light| light.parse::<u32>().unwrap())
                            .collect(),
                    )
                })
                .collect(),
        })
    }
}

impl Manual {
    fn bidirectional(&self) -> HashMap<u32, HashSet<u32>> {
        let mut connections = self.connections.clone();

        for (from, to) in self.connections.iter() {
            for to_light in to {
                connections.entry(*to_light).or_default().insert(*from);
            }
        }

        connections
    }

    fn center_light(&self) -> u32 {
        let bidirectional = self.bidirectional();

        // Determine corners by lights having only 2 connections
        let corners: Vec<u32> = bidirectional
            .iter()
            .filter(|(_, to)| to.len() == 2)
            .map(|(from, _)| *from)
            .collect();

        // Flood fill starting from all four corneres
        let mut frontier: VecDeque<(u32, usize)> =
            corners.iter().map(|light| (*light, 0)).collect();

        // Keep track of the Manhattan distance for each visited light
        let mut visited = HashMap::new();

        while let Some((current, dist)) = frontier.pop_front() {
            if visited.contains_key(&current) {
                continue;
            }

            visited.insert(current, dist);

            if let Some(connections) = bidirectional.get(&current) {
                frontier.extend(connections.iter().map(|light| (*light, dist + 1)));
            }
        }

        let dist_center = *visited.values().max().unwrap();

        *visited
            .iter()
            .find(|(_, dist)| **dist == dist_center)
            .unwrap()
            .0
    }

    fn coordinates(&self, constraints: [Coordinates; 3], light: u32) -> Coordinates {
        let bidirectional = self.bidirectional();

        let mut grid = LightsGrid::new(bidirectional.len());
        grid.assign(1, constraints[0]);
        grid.assign(2, constraints[1]);
        grid.assign(3, constraints[2]);

        // Flood fill from the target light and get a distance to ID 1, 2 and 3
        //
        // Say distance 100 to ID 1(47,30) -> x + x_step = 47, y + y_step = 30, x_step + y_step = 100
        // distance 50 to ID 2(29,59) -> x + x_step2 = 29, y + y_step2 = 59, x_step2 + y_step2 = 50
        // distance 40 to ID 3(56,35)

        todo!()
    }
}

struct LightsGrid {
    grid: Vec<u32>,
    stride: usize,
}

impl LightsGrid {
    fn new(size: usize) -> Self {
        Self {
            grid: vec![0; size],
            stride: (size as f32).sqrt() as usize,
        }
    }

    fn assign(&mut self, light: u32, point: Coordinates) {
        self.grid[point.0 + point.1 * self.stride] = light
    }

    fn flood_fill(&mut self) {
        // Start from any light that has a grid position
        // Keep track of Manhattan distance each step
        // When visiting a light that has a grid position, determine the relative x and y distance.
        // From A(47,30) to B(29,59) is x=-18 and y=+29. So we know that the manhatten distance
        // 47 can be split in those components. Any visited light in between lies within the
        // rectangular area enclosed
        //
        // So we know that X decreases and Y increases.
        // And the direction we visit B from is the decreasing X or increasing Y step
    }
}

fn main() {
    let manual = fs::read_to_string("input/day6.txt")
        .expect("Failed to read input")
        .parse::<Manual>()
        .unwrap();

    println!("Part 1: {}", manual.center_light()); // Attempts: 229, 1049, 987
    println!(
        "Part 2: {:?}",
        manual.coordinates([(47, 30), (29, 59), (56, 35)], 2026)
    ); // Attempts: 
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const SAMPLE: &str = r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#;
    #[test]
    fn test_sample_part_1() {
        assert_eq!(Manual::from_str(SAMPLE).unwrap().center_light(), 6);
    }

    #[test]
    fn test_sample_part_2() {
        assert_eq!(
            Manual::from_str(SAMPLE)
                .unwrap()
                .coordinates([(11, 20), (10, 22), (12, 20)], 7),
            (12, 22)
        );
    }
}
