use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    io::{self, Read, Write},
};

fn main() -> io::Result<()> {
    let mut input = String::new();
    let _ = io::stdin().read_to_string(&mut input);

    writeln!(io::stdout(), "{}", part1(&input)?)?;
    writeln!(io::stdout(), "{}", part2(&input)?)?;

    Ok(())
}

// classic top k problem
// we have to count items and then get the top 3 and multiply their value
fn part1(input: &str) -> io::Result<u32> {
    // count
    let mut items: HashMap<&str, usize> = HashMap::new();
    for line in input.lines() {
        *items.entry(line).or_insert(0) += 1;
    }

    // prepare top k with max heap
    let mut heap = BinaryHeap::with_capacity(3 + 1);
    for (item, count) in items {
        // using Reverse will make .pop() remove
        // the smallest element, leaving largest elements in the heap
        heap.push(Reverse((count, item)));
        if heap.len() > 3 {
            heap.pop();
        }
    }

    // get top k elements (and parse into u32)
    let top_3: Vec<u32> = heap
        .into_iter()
        .map(|Reverse((_count, item))| item)
        .filter_map(|item| item.parse::<u32>().ok())
        .collect();

    Ok(top_3.iter().product())
}

fn part2(input: &str) -> io::Result<u32> {
    // similar to part1, we now have to get
    // least 3 elements and multiply their value

    // count
    let mut items: HashMap<&str, usize> = HashMap::new();
    for line in input.lines() {
        *items.entry(line).or_insert(0) += 1;
    }

    // prepare least k with max heap
    let mut heap = BinaryHeap::with_capacity(3 + 1);
    for (item, count) in items {
        // notice we're not using Reverse here
        // and .pop() will always remove the largest element
        heap.push((count, item));
        if heap.len() > 3 {
            heap.pop();
        }
    }

    // get top k elements (and parse into u32)
    let top_3: Vec<u32> = heap
        .into_iter()
        .map(|(_count, item)| item)
        .filter_map(|item| item.parse::<u32>().ok())
        .collect();

    Ok(top_3.iter().product())
}
