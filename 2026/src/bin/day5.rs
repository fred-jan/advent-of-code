use std::{fs, str::FromStr};

struct Problem {
    microwave: Microwave,
}

impl FromStr for Problem {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            microwave: Microwave::from_str(s)?,
        })
    }
}

impl Problem {
    pub fn part_1(&self) -> usize {
        self.microwave.max_sum(3)
    }

    pub fn part_2(&self) -> usize {
        self.microwave.max_sum(100)
    }
}

struct Microwave {
    buttons: Vec<Button>,
}

impl FromStr for Microwave {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            buttons: s
                .split_whitespace()
                .map(|entry| Button::from_str(&entry[1..entry.len() - 1]))
                .collect::<Result<Vec<Button>, _>>()?,
        })
    }
}

impl Microwave {
    // Presses each button once with the given input as starting display value
    fn press_buttons(&self, input: usize) -> Vec<usize> {
        self.buttons
            .iter()
            .map(|button| button.press(input))
            .filter(|output| *output < 10000)
            .collect()
    }

    fn press_buttons_recursive(
        &self,
        inputs: Vec<usize>,
        max_iterations: usize,
        iteration: usize,
    ) -> Vec<usize> {
        let mut outputs: Vec<usize> = inputs
            .iter()
            .flat_map(|input| self.press_buttons(*input))
            .collect();

        outputs.sort_unstable();
        outputs.dedup();

        if inputs == outputs {
            // println!("Inputs same as outputs");
            return outputs;
        }

        if iteration >= max_iterations {
            // println!("Max iterations reached: {max_iterations}");
            return outputs;
        }

        self.press_buttons_recursive(outputs, max_iterations, iteration + 1)
    }

    fn max_sum(&self, max_iterations: usize) -> usize {
        self.press_buttons_recursive(vec![0], max_iterations, 1)
            .iter()
            .sum()
    }
}

#[derive(Debug)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    ChangeDigit(u8, u8),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            _ => {
                if let Some((from, to)) = s.split_once("->") {
                    Self::ChangeDigit(
                        from.parse::<u8>()
                            .map_err(|e| format!("Invalid from digit {from}: {e}"))?,
                        to.parse::<u8>()
                            .map_err(|e| format!("Invalid to digit {from}: {e}"))?,
                    )
                } else if let Some((_, divisor)) = s.split_once("/") {
                    Self::Divide(
                        divisor
                            .parse::<u8>()
                            .map_err(|e| format!("Invalid divisor {divisor}: {e}"))?,
                    )
                } else if let Some((_, factor)) = s.split_once("*") {
                    Self::Multiply(
                        factor
                            .parse::<u8>()
                            .map_err(|e| format!("Invalid multiplier {factor}: {e}"))?,
                    )
                } else {
                    Self::Append(
                        s.parse::<u8>()
                            .map_err(|e| format!("Invalid append value {s}: {e}"))?,
                    )
                }
            }
        })
    }
}

impl Button {
    fn press(&self, input: usize) -> usize {
        match self {
            Button::Append(val) => {
                if input == 0 {
                    *val as usize
                } else {
                    input * 10 + *val as usize
                }
            }
            Button::Multiply(product) => input * *product as usize,
            Button::Divide(divisor) => input / *divisor as usize,
            Button::ChangeDigit(from, to) => input
                .to_string()
                .replace(from.to_string().as_str(), to.to_string().as_str())
                .parse()
                .unwrap(),
            Button::Octal => format!("{:o}", input).parse().unwrap(),
            Button::Backspace => input / 10,
        }
    }
}

fn main() {
    let problem = fs::read_to_string("input/day5.txt")
        .expect("Failed to read input")
        .parse::<Problem>()
        .unwrap();

    println!("Part 1: {}", problem.part_1()); // Attempts: 18827
    println!("Part 2: {}", problem.part_2()); // Attempts: 40752998
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[9] [*9] [/2] [1->9] [oct] [bksp]
"#;

    #[test]
    fn test_button_presses() {
        assert_eq!(Button::Append(3).press(0), 3);
        assert_eq!(Button::Append(3).press(3), 33);
        assert_eq!(Button::Multiply(11).press(0), 0);
        assert_eq!(Button::Multiply(11).press(123), 1353);
        assert_eq!(Button::Divide(7).press(0), 0);
        assert_eq!(Button::Divide(7).press(118), 16);
        assert_eq!(Button::ChangeDigit(1, 8).press(0), 0);
        assert_eq!(Button::ChangeDigit(1, 8).press(101), 808);
        assert_eq!(Button::Octal.press(0), 0);
        assert_eq!(Button::Octal.press(123), 173);
        assert_eq!(Button::Backspace.press(0), 0);
        assert_eq!(Button::Backspace.press(9), 0);
        assert_eq!(Button::Backspace.press(26), 2);
    }

    #[test]
    fn test_sample_part_1() {
        assert_eq!(Problem::from_str(SAMPLE).unwrap().part_1(), 4268);
    }

    #[test]
    fn test_sample_part_2() {
        assert_eq!(Problem::from_str(SAMPLE).unwrap().part_2(), 35332647);
    }
}
