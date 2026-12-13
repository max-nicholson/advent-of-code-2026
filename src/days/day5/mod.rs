use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
    string::ParseError,
};

use anyhow::{Context as _, bail};

#[derive(Debug, PartialEq, Eq, Hash)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "[oct]" {
            Ok(Button::Octal)
        } else if s == "[bksp]" {
            Ok(Button::Backspace)
        } else if s.starts_with("[/") {
            let divisor = s[2..s.len() - 1].parse::<u32>()?;

            Ok(Button::Divide(divisor))
        } else if s.starts_with("[*") {
            let exponent = s[2..s.len() - 1].parse::<u32>()?;

            Ok(Button::Multiply(exponent))
        } else if s.contains("->") {
            match s.split_once("->") {
                Some((left, right)) => Ok(Button::Replace(
                    left[1..].parse::<u32>()?,
                    right[..right.len() - 1].parse::<u32>()?,
                )),
                None => bail!("expected current and replacement either side of '->'"),
            }
        } else {
            Ok(Button::Append(s[1..s.len() - 1].parse::<u32>()?))
        }
    }
}

impl Button {
    fn press(&self, display: usize) -> usize {
        let next = match self {
            Button::Append(value) => {
                if display == 0 {
                    *value as usize
                } else {
                    display * 10 + *value as usize
                }
            }
            Button::Multiply(exponent) => display * *exponent as usize,
            Button::Divide(divisor) => {
                if *divisor == 0 {
                    0
                } else {
                    display.div_euclid(*divisor as usize)
                }
            }
            Button::Replace(from, to) => {
                let display = display.to_string();

                let display = display.replace(&from.to_string(), &to.to_string());

                display.parse().unwrap()
            }
            Button::Octal => format!("{:o}", display).parse().unwrap(),
            Button::Backspace => display.div_euclid(10),
        };

        if next <= 9999 { next } else { display }
    }
}

fn numbers_reachable_with_three_presses(buttons: &[Button]) -> HashSet<usize> {
    let mut numbers = HashSet::from([0]);

    for first in buttons.iter() {
        for second in buttons.iter() {
            for third in buttons.iter() {
                let number = [first, second, third]
                    .iter()
                    .fold(0usize, |acc, &curr| curr.press(acc));

                numbers.insert(number);
            }
        }
    }

    numbers
}

fn numbers_reachable_with_any_number_of_presses(buttons: &[Button]) -> HashSet<usize> {
    let mut reachable = HashSet::from([0usize]);
    let mut frontier = Vec::from([0usize]);

    // We don't care how many presses it took to get to X, just what we can make _from_ X
    // i.e. we have a ceiling of 9999 ways (+ 0 starting)
    while let Some(display) = frontier.pop() {
        for button in buttons {
            let next = button.press(display);

            if next == display {
                continue;
            }

            if reachable.insert(next) {
                frontier.push(next)
            }
        }
    }

    reachable
}

fn parse_buttons(input: &str) -> anyhow::Result<Vec<Button>> {
    input
        .trim()
        .split(" ")
        .map(|button| button.parse::<Button>())
        .collect::<anyhow::Result<Vec<Button>>>()
}

pub fn solve(input: String) -> anyhow::Result<()> {
    let buttons = parse_buttons(&input)?;

    println!(
        "part 1: {}",
        numbers_reachable_with_three_presses(&buttons)
            .iter()
            .sum::<usize>()
    );

    println!(
        "part 2: {}",
        numbers_reachable_with_any_number_of_presses(&buttons)
            .iter()
            .sum::<usize>()
    );

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_numbers_reachable_with_three_presses() {
        assert_eq!(
            numbers_reachable_with_three_presses(
                &parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap()
            ),
            HashSet::from([
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ])
        );
    }

    #[test]
    fn test_numbers_reachable_with_any_number_of_presses() {
        assert_eq!(
            numbers_reachable_with_any_number_of_presses(
                &parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap()
            )
            .iter()
            .sum::<usize>(),
            35332647
        );
    }
}
