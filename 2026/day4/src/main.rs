use std::{
    collections::HashMap,
    io::{self, Read, Write},
};

fn main() -> io::Result<()> {
    let mut input = String::new();
    let _ = io::stdin().read_to_string(&mut input);

    writeln!(io::stdout(), "{}", part1(&input)?)?;
    writeln!(io::stdout(), "{}", part2(&input)?)?;

    Ok(())
}

/// Finds the shortest instruction sequence that can print `line`.
///
/// If the printer has `k` instructions, it repeats them in positions
/// `0..k`, so barcode positions with the same remainder when divided by `k`
/// must have the same color. For example, with `k == 3`, positions 0, 3, 6,
/// and so on all come from the first instruction.
///
/// For `rgbrgbrgbr` and `k == 3`, the barcode can be arranged as repeated
/// executions of the instructions:
///
/// ```text
/// r g b
/// r g b
/// r g b
/// r
/// ```
///
/// Every row is the same because the printer repeats the same instructions.
/// Consequently, every column must also contain the same color. The first
/// column is always produced by the first instruction, the second column by
/// the second instruction, and so on. The final row may be shorter because the
/// printer stops once the desired barcode length has been reached.
///
/// Missing characters do not provide a color to compare. For example, with
/// `??bg?v??` and `k == 2`, the rows would be:
///
/// ```text
/// ? ?
/// b g
/// ? v
/// ? ?
/// ```
///
/// The second column contains both `g` and `v`, so the second instruction
/// would need to produce two different colors. Therefore, two instructions
/// cannot work. With `k == 4`, the rows are:
///
/// ```text
/// ? ? b g
/// ? v ? ?
/// ```
///
/// No column contains conflicting known colors, so four instructions are
/// sufficient.
///
/// The function tests candidate lengths from 1 upwards. For each candidate,
/// `colors` records the known color for each repeated position. A `?` gives no
/// information and is skipped. If a position has two different known colors,
/// that candidate cannot work, so the next candidate is tested. The first
/// candidate without a conflict is the shortest possible instruction length.
fn min_subsequence(line: &str) -> u32 {
    let mut k: u32 = 1;

    'candidate: loop {
        let mut colors = HashMap::new();

        for (idx, c) in line.chars().enumerate() {
            if c == '?' {
                continue;
            }

            let column = idx % k as usize;
            let color = colors.entry(column).or_insert(c);
            if *color != c {
                k += 1;
                continue 'candidate;
            }
        }

        return k;
    }
}

fn part1(input: &str) -> io::Result<u32> {
    Ok(input.lines().map(|l| min_subsequence(l)).sum())
}

fn part2(input: &str) -> io::Result<u32> {
    let barcode = input.replace("\n", "");
    // problem tells you that the min is 16 so you can technically improve
    // min_subsequence to take a number from which k should start

    Ok(min_subsequence(&barcode))
}

#[cfg(test)]
mod test {
    use crate::min_subsequence;

    #[test]
    fn single_barcodes() {
        assert_eq!(min_subsequence("a"), 1);
        assert_eq!(min_subsequence("ab??"), 2);
        assert_eq!(min_subsequence("rrrrr"), 1);
        assert_eq!(min_subsequence("??b?????"), 1);
        assert_eq!(min_subsequence("rgbrgbrgbr"), 3);
        assert_eq!(min_subsequence("rgrb"), 4);
        assert_eq!(min_subsequence("?rv"), 2);
        assert_eq!(min_subsequence("??bg?v??"), 4);
        assert_eq!(min_subsequence("o??v???y"), 5);
        assert_eq!(min_subsequence("??"), 1);
    }
}
