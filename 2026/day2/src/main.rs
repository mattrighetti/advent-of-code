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

// easier to lookup
fn cyclic_distances(seq: &str) -> HashMap<(char, char), u32> {
    let chars: Vec<char> = seq.chars().collect();
    let len = chars.len();
    let mut distances = HashMap::with_capacity(len * len);

    for (i, &from) in chars.iter().enumerate() {
        for (j, &to) in chars.iter().enumerate() {
            // Distance in range 1..=len, same-character wraps around
            let dist = if j > i { j - i } else { len - i + j };
            distances.insert((from, to), u32::try_from(dist).unwrap());
        }
    }

    distances
}

fn part1(input: &str) -> io::Result<u32> {
    let mut curr_position = 'r';
    let distance: HashMap<(char, char), u32> = cyclic_distances("roygbv");

    let mut steps = 0;
    for c in input.chars().filter(|c| c.is_alphabetic()) {
        if let Some(value) = distance.get(&(curr_position, c)) {
            steps += value;
        } else {
            panic!("cannot get value {:?}", &(curr_position, c));
        }

        curr_position = c;
    }

    Ok(steps)
}

fn part2(input: &str) -> io::Result<u32> {
    let distance: HashMap<(char, char), u32> = cyclic_distances("roygbv");

    let mut counts: HashMap<char, u32> = HashMap::with_capacity(input.len());
    for c in input.chars().filter(|x| x.is_alphabetic()) {
        *counts.entry(c).or_insert(0) += 1;
    }

    // order to maximise moves
    let order = vec!['r', 'v', 'b', 'g', 'y', 'o'];

    // moves are going to be
    // number of each (letter - 1) * 6
    // 1 is reserved for transition between letters (calculated in the lower loop)
    let mut moves = 0;
    for c in order.iter() {
        if let Some(available) = counts.get(&c)
            && *available > 0
        {
            moves += (available - 1) * 6;
        }
    }

    // we have to count the transition steps
    // we always start from r
    let mut curr = 'r';
    for c in order.iter() {
        if counts.contains_key(c) {
            let steps = distance.get(&(curr, *c)).unwrap();
            moves += steps;
            curr = *c;
        }
    }

    Ok(moves)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple() {
        let distance: HashMap<(char, char), u32> = cyclic_distances("roygbv");

        assert_eq!(
            part2("royvg").unwrap(),
            *distance.get(&('r', 'r')).unwrap()
                + *distance.get(&('r', 'v')).unwrap()
                + *distance.get(&('v', 'g')).unwrap()
                + *distance.get(&('g', 'y')).unwrap()
                + *distance.get(&('y', 'o')).unwrap()
        );
    }

    #[test]
    fn tests() {
        assert_eq!(part2("rybryb").unwrap(), 32);
        assert_eq!(part2("vrvbvg").unwrap(), 33);
        assert_eq!(part2("groovyyoyo").unwrap(), 55);
        assert_eq!(part2("roygbvroygbvroygbv").unwrap(), 103);
    }
}
