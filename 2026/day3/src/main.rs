use std::{
    collections::HashSet,
    io::{self, Read, Write},
};

fn main() -> io::Result<()> {
    let mut input = String::new();
    let _ = io::stdin().read_to_string(&mut input);

    writeln!(io::stdout(), "{}", part1(&input)?)?;
    writeln!(io::stdout(), "{}", part2(&input)?)?;

    Ok(())
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Coord {
    x: usize,
    y: usize,
}

fn part1(input: &str) -> io::Result<u32> {
    let mut valid = 0;
    let mut all_coords: HashSet<Coord> = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        let hash_positions: Vec<Coord> = line
            .bytes()
            .enumerate()
            .filter_map(|(x, byte)| (byte == b'#').then_some(Coord { x, y }))
            .collect();

        // combination of positions
        let mut edges: Vec<(Coord, Coord)> = Vec::new();
        for i in 0..hash_positions.len() {
            for j in (i + 1)..hash_positions.len() {
                edges.push((hash_positions[i], hash_positions[j]))
            }
        }

        // check valid squares
        for edge in edges {
            // imagine this is the BOTTOM edge
            let (Coord { x: x1, y: y1 }, Coord { x: x2, y: _ }) = edge;
            let p = x1.abs_diff(x2);

            if y1 < p {
                continue;
            }

            // check if UPPER edge is present
            if all_coords.contains(&Coord { x: x1, y: y1 - p })
                && all_coords.contains(&Coord { x: x2, y: y1 - p })
            {
                valid += 1;
            }
        }

        // store in visited coords
        for pos in hash_positions {
            all_coords.insert(pos);
        }
    }

    Ok(valid)
}

fn part2(input: &str) -> io::Result<u32> {
    let mut valid = 0;

    let all_coords: HashSet<Coord> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.bytes()
                .enumerate()
                .filter_map(move |(x, byte)| (byte == b'#').then_some(Coord { x, y }))
        })
        .collect();

    // pair each coordinate with the ones that come after it, so we see every
    // edge once without pairing a coordinate with itself or checking the same
    // edge twice
    let coords: Vec<Coord> = all_coords.iter().copied().collect();
    for i in 0..coords.len() {
        for j in (i + 1)..coords.len() {
            let a = coords[i];
            let b = coords[j];

            // rotating the edge vector by 90 degrees gives the two possible
            // positions for the other two corners of a square
            let dx = b.x as isize - a.x as isize;
            let dy = b.y as isize - a.y as isize;

            let perpendicular = [
                (
                    (a.x as isize - dy, a.y as isize + dx),
                    (b.x as isize - dy, b.y as isize + dx),
                ),
                (
                    (a.x as isize + dy, a.y as isize - dx),
                    (b.x as isize + dy, b.y as isize - dx),
                ),
            ];

            for ((cx, cy), (ex, ey)) in perpendicular {
                if cx < 0 || cy < 0 || ex < 0 || ey < 0 {
                    continue;
                }

                let c = Coord {
                    x: cx as usize,
                    y: cy as usize,
                };
                let d = Coord {
                    x: ex as usize,
                    y: ey as usize,
                };

                if all_coords.contains(&c) && all_coords.contains(&d) {
                    valid += 1;
                }
            }
        }
    }

    // every square is found once for each of its four sides
    Ok(valid / 4)
}
