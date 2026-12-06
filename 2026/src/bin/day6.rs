use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    str::FromStr,
};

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
}

fn main() {
    let manual = fs::read_to_string("input/day6.txt")
        .expect("Failed to read input")
        .parse::<Manual>()
        .unwrap();

    println!("Part 1: {}", manual.center_light()); // Attempts: 229, 1049, 987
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
}
