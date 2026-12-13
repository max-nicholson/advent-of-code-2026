use std::{str::FromStr, string::ParseError};

struct Barcode {
    inner: Vec<char>,
}

impl FromStr for Barcode {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Barcode {
            inner: s.chars().collect(),
        })
    }
}

impl Barcode {
    fn instructions_to_reprint(&self) -> usize {
        for subsequence_length in 1..self.inner.len() {
            let mut valid = true;
            let mut instructions: Vec<char> = self
                .inner
                .iter()
                .take(subsequence_length)
                .cloned()
                .collect();

            for (index, &color) in self.inner.iter().enumerate().skip(subsequence_length) {
                let instruction_index = index % instructions.len();

                let instruction = instructions[instruction_index];

                if color == '?' || instruction == color {
                    continue;
                } else if instruction == '?' {
                    // "crystallized" a '?' - assuming this subsequence is valid
                    instructions[instruction_index] = color
                } else {
                    valid = false;
                    break;
                }
            }

            if valid {
                return instructions.len();
            }
        }

        // no repeating subsequence
        self.inner.len()
    }
}

fn parse_barcodes(input: String) -> anyhow::Result<Vec<Barcode>> {
    Ok(input
        .lines()
        .map(|line| line.parse::<Barcode>())
        .collect::<Result<Vec<Barcode>, ParseError>>()?)
}

pub fn solve(input: String) -> anyhow::Result<()> {
    let barcodes = parse_barcodes(input)?;

    println!(
        "part 1: {}",
        barcodes
            .iter()
            .map(|b| b.instructions_to_reprint())
            .sum::<usize>()
    );

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_cost_to_reprint() {
        assert_eq!(
            parse_barcodes(
                "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
                .to_string()
            )
            .unwrap()
            .iter()
            .map(|b| b.instructions_to_reprint())
            .collect::<Vec<usize>>(),
            [3, 2, 5, 4, 1, 1]
        )
    }
}
