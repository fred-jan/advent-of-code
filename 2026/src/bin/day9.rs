use std::{fmt::Debug, fs, str::FromStr};

use crate::Tile::Trace;

#[derive(Clone, PartialEq, Eq)]
struct Mainboard {
    grid: Vec<Tile>,
    width: usize,
    height: usize,
}

impl FromStr for Mainboard {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();

        Ok(Self {
            grid: trimmed
                .replace("\n", "")
                .chars()
                .map(|c| Tile::from_str(&c.to_string()))
                .collect::<Result<_, _>>()?,
            width: trimmed.lines().nth(0).unwrap().chars().count(),
            height: trimmed.lines().count(),
        })
    }
}

impl Debug for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, tile) in self.grid.iter().enumerate() {
            if i % self.width == 0 {
                writeln!(f)?;
            }
            write!(f, "{:?}", tile)?;
        }

        write!(f, "")
    }
}

impl Mainboard {
    fn tile_at(&self, x: usize, y: usize) -> &Tile {
        &self.grid[x + y * self.width]
    }

    fn resolve(&self, x: usize, y: usize, direction: Direction) -> &Tile {
        let (dx, dy) = direction.unit_vector();

        if x == 0 && dx < 0
            || x == self.width - 1 && dx > 0
            || y == 0 && dy < 0
            || y == self.height - 1 && dy > 0
        {
            // TODO: interpret out of bounds as an obstruction
            &Tile::Obstruction
        } else {
            self.tile_at((x as isize + dx) as usize, (y as isize + dy) as usize)
        }
    }

    fn deduce_tile(&self, x: usize, y: usize) -> Option<Tile> {
        let adjacent = [
            Direction::Left,
            Direction::Right,
            Direction::Up,
            Direction::Down,
        ]
        .map(|direction| (direction, self.resolve(x, y, direction)));

        let adjacent_connections = adjacent.map(|(direction, tile)| {
            (
                direction,
                tile,
                matches!(direction, Direction::Left) && tile.connects_to_right()
                    || matches!(direction, Direction::Right) && tile.connects_to_left()
                    || matches!(direction, Direction::Up) && tile.connects_to_bottom()
                    || matches!(direction, Direction::Down) && tile.connects_to_top(),
            )
        });

        // Deduce trace from surrounding trace shapes
        let from_adj_connection = match adjacent_connections.map(|(_, _, connects)| connects) {
            [true, false, false, true] => Some(Tile::Trace(TraceShape::DownToLeft)),
            [false, true, false, true] => Some(Tile::Trace(TraceShape::DownToRight)),
            [true, false, true, false] => Some(Tile::Trace(TraceShape::UpToLeft)),
            [false, true, true, false] => Some(Tile::Trace(TraceShape::UpToRight)),
            [false, false, true, true] => Some(Tile::Trace(TraceShape::Vertical)),
            [true, true, false, false] => Some(Tile::Trace(TraceShape::Horizontal)),
            _ => None,
        };

        if from_adj_connection.is_some() {
            return from_adj_connection;
        }

        // Deduce trace from surrounding obstruction
        match adjacent_connections.map(|(_, tile, connects)| {
            matches!(tile, Tile::Obstruction) || matches!(tile, Tile::Trace(_)) && !connects
        }) {
            [true, false, false, true] => Some(Tile::Trace(TraceShape::UpToRight)),
            [false, true, false, true] => Some(Tile::Trace(TraceShape::UpToLeft)),
            [true, false, true, false] => Some(Tile::Trace(TraceShape::DownToRight)),
            [false, true, true, false] => Some(Tile::Trace(TraceShape::DownToLeft)),
            [false, false, true, true] => Some(Tile::Trace(TraceShape::Horizontal)),
            [true, true, false, false] => Some(Tile::Trace(TraceShape::Vertical)),
            _ => None,
        }
    }

    fn deduce_traces(&self) -> Self {
        let mut new = self.clone();

        loop {
            let mut deduction_applied = false;

            for i in new
                .grid
                .iter_mut()
                .enumerate()
                .filter(|(_, tile)| matches!(tile, Tile::DamagedTrace))
                .map(|(i, _)| i)
                .collect::<Vec<usize>>()
            {
                if let Some(deduction) = new.deduce_tile(i % new.width, i / new.width) {
                    new.grid[i] = deduction;
                    deduction_applied = true;
                }
            }

            if !deduction_applied {
                break;
            }
        }

        new
    }

    fn print_time(&self) -> usize {
        self.grid
            .iter()
            .enumerate()
            .map(|(i, tile)| tile.print_time() * (1 + i / self.width + i % self.width * 1000))
            .sum()
    }
}

#[derive(Clone, PartialEq, Eq)]
enum Tile {
    Obstruction,
    DamagedTrace,
    Trace(TraceShape),
}

impl FromStr for Tile {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.chars().next().expect("Expected a tile character") {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::DamagedTrace),
            '|' => Ok(Self::Trace(TraceShape::Vertical)),
            '-' => Ok(Self::Trace(TraceShape::Horizontal)),
            'F' => Ok(Self::Trace(TraceShape::DownToRight)),
            '7' => Ok(Self::Trace(TraceShape::DownToLeft)),
            'L' => Ok(Self::Trace(TraceShape::UpToRight)),
            'J' => Ok(Self::Trace(TraceShape::UpToLeft)),
            _ => Err(format!("Unknown tile: {s}")),
        }
    }
}

impl Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Obstruction => '#',
                Self::DamagedTrace => '.',
                Self::Trace(TraceShape::Vertical) => '|',
                Self::Trace(TraceShape::Horizontal) => '-',
                Self::Trace(TraceShape::DownToRight) => 'F',
                Self::Trace(TraceShape::DownToLeft) => '7',
                Self::Trace(TraceShape::UpToRight) => 'L',
                Self::Trace(TraceShape::UpToLeft) => 'J',
            }
        )
    }
}

impl Tile {
    fn connects_to_right(&self) -> bool {
        match self {
            Self::Trace(direction) => direction.connects_right(),
            _ => false,
        }
    }

    fn connects_to_left(&self) -> bool {
        match self {
            Self::Trace(direction) => direction.connects_left(),
            _ => false,
        }
    }

    fn connects_to_bottom(&self) -> bool {
        match self {
            Self::Trace(direction) => direction.connects_bottom(),
            _ => false,
        }
    }

    fn connects_to_top(&self) -> bool {
        match self {
            Self::Trace(direction) => direction.connects_top(),
            _ => false,
        }
    }

    fn print_time(&self) -> usize {
        match self {
            Trace(TraceShape::Vertical) => 2,
            Trace(TraceShape::Horizontal) => 3,
            Trace(TraceShape::DownToRight) => 5,
            Trace(TraceShape::DownToLeft) => 7,
            Trace(TraceShape::UpToRight) => 11,
            Trace(TraceShape::UpToLeft) => 13,
            _ => 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum TraceShape {
    Vertical,
    Horizontal,
    DownToRight,
    DownToLeft,
    UpToRight,
    UpToLeft,
}

impl TraceShape {
    fn connects_right(&self) -> bool {
        match self {
            Self::Vertical => false,
            Self::Horizontal => true,
            Self::DownToRight => true,
            Self::DownToLeft => false,
            Self::UpToRight => true,
            Self::UpToLeft => false,
        }
    }

    fn connects_left(&self) -> bool {
        match self {
            Self::Vertical => false,
            Self::Horizontal => true,
            Self::DownToRight => false,
            Self::DownToLeft => true,
            Self::UpToRight => false,
            Self::UpToLeft => true,
        }
    }

    fn connects_bottom(&self) -> bool {
        match self {
            Self::Vertical => true,
            Self::Horizontal => false,
            Self::DownToRight => true,
            Self::DownToLeft => true,
            Self::UpToRight => false,
            Self::UpToLeft => false,
        }
    }

    fn connects_top(&self) -> bool {
        match self {
            Self::Vertical => true,
            Self::Horizontal => false,
            Self::DownToRight => false,
            Self::DownToLeft => false,
            Self::UpToRight => true,
            Self::UpToLeft => true,
        }
    }
}

#[derive(Clone, Copy)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn unit_vector(&self) -> (isize, isize) {
        match self {
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
            Self::Up => (0, -1),
            Self::Down => (0, 1),
        }
    }
}

fn main() {
    let mainboard = fs::read_to_string("input/day9.txt")
        .expect("Failed to read input")
        .parse::<Mainboard>()
        .unwrap();

    println!("Part 1: {}", mainboard.deduce_traces().print_time()); // Attempts: 7972978718
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const SAMPLE1: &str = r#"
F-7
|#|
L-J
"#;

    const SAMPLE2: &str = r#"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"#;

    const SAMPLE_DEDUCE_BEFORE: &str = r#"
F-7#..
......
F...F.
L..7..
......
...#..
"#;

    const SAMPLE_DEDUCE_AFTER: &str = r#"
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
"#;

    #[test]
    fn test_sample_part_1() {
        assert_eq!(Mainboard::from_str(SAMPLE1).unwrap().print_time(), 50104);
        assert_eq!(
            Mainboard::from_str(SAMPLE2)
                .unwrap()
                .deduce_traces()
                .print_time(),
            1853455
        );
    }

    #[test]
    fn test_tile_at() {
        assert_eq!(
            *Mainboard::from_str(SAMPLE1).unwrap().tile_at(0, 0),
            Tile::Trace(TraceShape::DownToRight)
        );
        assert_eq!(
            *Mainboard::from_str(SAMPLE1).unwrap().tile_at(2, 2),
            Tile::Trace(TraceShape::UpToLeft)
        );
    }

    #[test]
    fn test_deduce_traces() {
        assert_eq!(
            Mainboard::from_str(SAMPLE_DEDUCE_BEFORE)
                .unwrap()
                .deduce_traces(),
            Mainboard::from_str(SAMPLE_DEDUCE_AFTER).unwrap(),
        )
    }
}
